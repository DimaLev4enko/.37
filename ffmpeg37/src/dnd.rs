//! Перетягування файлів у вікно на Wayland. winit цього не вміє, тож слухаємо самі:
//! те саме з'єднання, але своя черга подій у своєму потоці.

use eframe::egui;
use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use std::io::Read;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use wayland_backend::client::Backend;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_data_device::{self, WlDataDevice};
use wayland_client::protocol::wl_data_device_manager::{DndAction, WlDataDeviceManager};
use wayland_client::protocol::wl_data_offer::{self, WlDataOffer};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop, event_created_child};

const LIST: &str = "text/uri-list";

pub enum Drag {
    /// Файл над вікном / пішов геть.
    Over(bool),
    Files(Vec<PathBuf>),
}

struct State {
    tx: Sender<Drag>,
    ctx: egui::Context,
    /// Остання пропозиція і чи є в ній файли.
    offer: Option<(WlDataOffer, bool)>,
    over: bool,
}

/// None - це не Wayland.
pub fn listen(window: &impl HasDisplayHandle, ctx: egui::Context) -> Option<Receiver<Drag>> {
    let RawDisplayHandle::Wayland(h) = window.display_handle().ok()?.as_raw() else { return None };
    // SAFETY: з'єднання живе до кінця програми: `App::on_exit` завершує процес раніше, ніж його закриють.
    let backend = unsafe { Backend::from_foreign_display(h.display.as_ptr().cast()) };
    let conn = Connection::from_backend(backend);
    let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
    let qh = queue.handle();
    let seat: WlSeat = globals.bind(&qh, 1..=1, ()).ok()?;
    let manager: WlDataDeviceManager = globals.bind(&qh, 3..=3, ()).ok()?;
    let device = manager.get_data_device(&seat, &qh, ());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _keep = (device, globals);
        let mut s = State { tx, ctx, offer: None, over: false };
        while queue.blocking_dispatch(&mut s).is_ok() {}
    });
    Some(rx)
}

impl State {
    fn say(&mut self, d: Drag) {
        let _ = self.tx.send(d);
        self.ctx.request_repaint();
    }
    fn forget(&mut self) {
        if let Some((o, _)) = self.offer.take() {
            o.destroy();
        }
        if std::mem::take(&mut self.over) {
            self.say(Drag::Over(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for State {
    fn event(s: &mut State, _: &WlDataDevice, e: wl_data_device::Event, _: &(), conn: &Connection, _: &QueueHandle<State>) {
        use wl_data_device::Event;
        match e {
            Event::DataOffer { id } => {
                s.forget();
                s.offer = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((o, true)) = &s.offer {
                    o.accept(serial, Some(LIST.into()));
                    o.set_actions(DndAction::Copy, DndAction::Copy);
                    s.over = true;
                    s.say(Drag::Over(true));
                }
            }
            Event::Drop => {
                if let (true, Some((o, _)), Ok((mut from, to))) = (s.over, &s.offer, std::io::pipe()) {
                    o.receive(LIST.into(), to.as_fd());
                    drop(to);
                    let o = o.clone();
                    let _ = conn.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    o.finish();
                    let files: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !files.is_empty() {
                        s.say(Drag::Files(files));
                    }
                }
                s.forget();
                let _ = conn.flush();
            }
            // Буфер обміну приходить тим самим шляхом, він нам не потрібен.
            Event::Leave | Event::Selection { .. } => s.forget(),
            _ => {}
        }
    }
    event_created_child!(State, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for State {
    fn event(s: &mut State, o: &WlDataOffer, e: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<State>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((mine, files))) = (e, &mut s.offer) {
            *files |= mine.id() == o.id() && mime_type == LIST;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut State,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
    }
}

delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: WlDataDeviceManager);

/// `file:///home/%D0%BA%D1%96%D1%82.jpg` -> шлях.
fn path(uri: &str) -> Option<PathBuf> {
    let rest = uri.trim().strip_prefix("file://")?;
    let b = rest[rest.find('/')?..].as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let code = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten();
        match code.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) {
            Some(c) => (out.push(c), i += 3).1,
            None => (out.push(b[i]), i += 1).1,
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(out).into())
}

#[test]
fn uris() {
    assert_eq!(path("file:///tmp/%D0%BA%D1%96%D1%82%201.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт 1.jpg");
    assert_eq!(path("file://host/tmp/100%.png").unwrap().to_str().unwrap(), "/tmp/100%.png");
    assert!(path("https://a.b/c").is_none());
}
