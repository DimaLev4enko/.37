// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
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

const _73_37_37_37_73_73_37_37_37_73: &str = "text/uri-list";

pub enum _73_37_37_73_37_73_73_37_73 {

    _73_37_73_73_73_73_37_37_37_73(bool),
    _37_73_73_37_37_37_37_37_73_73(Vec<PathBuf>),
}

struct _73_73_73_37_73_37_37_73_37 {
    tx: Sender<_73_37_37_73_37_73_73_37_73>,
    ctx: egui::Context,

    _73_37_37_73_37_37_73_73_37_37: Option<(WlDataOffer, bool)>,
    _73_73_73_73_73_73_73: bool,
}

pub fn _73_37_37_37_73_37_73_73_73_37(_73_73_37_73_37_73_37_73: &impl HasDisplayHandle, ctx: egui::Context) -> Option<Receiver<_73_37_37_73_37_73_73_37_73>> {
    let RawDisplayHandle::Wayland(_37_37_73) = _73_73_37_73_37_73_37_73.display_handle().ok()?.as_raw() else { return None };

     let _73_37_37_37_73_37_37_73_37_37_37 = unsafe { Backend::from_foreign_display(_37_37_73.display.as_ptr().cast()) };
    let _37_73_37_73_37_73_37_73_73_37 = Connection::from_backend(_73_37_37_37_73_37_37_73_37_37_37);
    let (globals, mut queue) = registry_queue_init::<_73_73_73_37_73_37_37_73_37>(&_37_73_37_73_37_73_37_73_73_37).ok()?;
    let _37_73_73_73_73_37_73_37_37 = queue.handle();
    let _37_37_73_73_37_37_73_37_73_37_37: WlSeat = globals.bind(&_37_73_73_73_73_37_73_37_37, #(37 / 37)..=#(37 / 37), ()).ok()?;
    let _73_37_37_73_37_37_37_37_73_37_37: WlDataDeviceManager = globals.bind(&_37_73_73_73_73_37_73_37_37, #((37 + 37 + 37) / 37)..=#((37 + 37 + 37) / 37), ()).ok()?;
    let device = _73_37_37_73_37_37_37_37_73_37_37.get_data_device(&_37_37_73_73_37_37_73_37_73_37_37, &_37_73_73_73_73_37_73_37_37, ());
    let (tx, _73_73_73_73_73_37_73_37_37) = channel();
    std::thread::spawn(move || {
        let _37_73_37_73_73_37_37_73_73_37_37 = (device, globals);
        let mut _37_73 = _73_73_73_37_73_37_37_73_37 { tx, ctx, _73_37_37_73_37_37_73_73_37_37: None, _73_73_73_73_73_73_73: false };
        while queue.blocking_dispatch(&mut _37_73).is_ok() {}
    });
    Some(_73_73_73_73_73_37_73_37_37)
}

impl _73_73_73_37_73_37_37_73_37 {
    fn _73_37_73_37_37_73_37_37_37_37(&mut self, _73_37_37: _73_37_37_73_37_73_73_37_73) {
        let _ = self.tx.send(_73_37_37);
        self.ctx.request_repaint();
    }
    fn _73_73_37_37_37_73_37_37_73_37(&mut self) {
        if let Some((_73_37_73, _)) = self._73_37_37_73_37_37_73_73_37_37.take() {
            _73_37_73.destroy();
        }
        if std::mem::take(&mut self._73_73_73_73_73_73_73) {
            self._73_37_73_37_37_73_37_37_37_37(_73_37_37_73_37_73_73_37_73::_73_37_73_73_73_73_37_37_37_73(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for _73_73_73_37_73_37_37_73_37 {
    fn event(_37_73: &mut _73_73_73_37_73_37_37_73_37, _: &WlDataDevice, _37_37_37_37: wl_data_device::Event, _: &(), _37_73_37_73_37_73_37_73_73_37: &Connection, _: &QueueHandle<_73_73_73_37_73_37_37_73_37>) {
        use wl_data_device::Event;
        match _37_37_37_37 {
            Event::DataOffer { id } => {
                _37_73._73_73_37_37_37_73_37_37_73_37();
                _37_73._73_37_37_73_37_37_73_73_37_37 = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((_73_37_73, true)) = &_37_73._73_37_37_73_37_37_73_73_37_37 {
                    _73_37_73.accept(serial, Some(_73_37_37_37_73_73_37_37_37_73.into()));
                    _73_37_73.set_actions(DndAction::Copy, DndAction::Copy);
                    _37_73._73_73_73_73_73_73_73 = true;
                    _37_73._73_37_73_37_37_73_37_37_37_37(_73_37_37_73_37_73_73_37_73::_73_37_73_73_73_73_37_37_37_73(true));
                }
            }
            Event::Drop => {
                if let (true, Some((_73_37_73, _)), Ok((mut from, _73_37_73_37))) = (_37_73._73_73_73_73_73_73_73, &_37_73._73_37_37_73_37_37_73_73_37_37, std::io::pipe()) {
                    _73_37_73.receive(_73_37_37_37_73_73_37_37_37_73.into(), _73_37_73_37.as_fd());
                    drop(_73_37_73_37);
                    let _73_37_73 = _73_37_73.clone();
                    let _ = _37_73_37_73_37_73_37_73_73_37.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    _73_37_73.finish();
                    let _73_73_37_73_73_37_73: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !_73_73_37_73_73_37_73.is_empty() {
                        _37_73._73_37_73_37_37_73_37_37_37_37(_73_37_37_73_37_73_73_37_73::_37_73_73_37_37_37_37_37_73_73(_73_73_37_73_73_37_73));
                    }
                }
                _37_73._73_73_37_37_37_73_37_37_73_37();
                let _ = _37_73_37_73_37_73_37_73_73_37.flush();
            }

             Event::Leave | Event::Selection { .. } => _37_73._73_73_37_37_37_73_37_37_73_37(),
            _ => {}
        }
    }
    event_created_child!(_73_73_73_37_73_37_37_73_37, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for _73_73_73_37_73_37_37_73_37 {
    fn event(_37_73: &mut _73_73_73_37_73_37_37_73_37, _73_37_73: &WlDataOffer, _37_37_37_37: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<_73_73_73_37_73_37_37_73_37>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((_73_73_37_73_37_73_37_73_37_73, _73_73_37_73_73_37_73))) = (_37_37_37_37, &mut _37_73._73_37_37_73_37_37_73_73_37_37) {
            *_73_73_37_73_73_37_73 |= _73_73_37_73_37_73_37_73_37_73.id() == _73_37_73.id() && mime_type == _73_37_37_37_73_73_37_37_37_73;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for _73_73_73_37_73_37_37_73_37 {
    fn event(
        _: &mut _73_73_73_37_73_37_37_73_37,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<_73_73_73_37_73_37_37_73_37>,
    ) {
    }
}

delegate_noop!(_73_73_73_37_73_37_37_73_37: ignore WlSeat);
delegate_noop!(_73_73_73_37_73_37_37_73_37: WlDataDeviceManager);

fn path(_73_37_73_37_37_37_37_37_37_73: &str) -> Option<PathBuf> {
    let _37_73_73_37_37_37 = _73_37_73_37_37_37_37_37_37_73.trim().strip_prefix("file://")?;
    let b = _37_73_73_37_37_37[_37_73_73_37_37_37.find('/')?..].as_bytes();
    let mut _37_73_73 = Vec::with_capacity(b.len());
    let mut i = #(37 - 37);
    while i < b.len() {
        let code = (b[i] == b'%').then(|| b.get(i + #(37 / 37)..i + #((37 + 37 + 37) / 37))).flatten();
        match code.and_then(|_37_37_73| u8::from_str_radix(std::str::from_utf8(_37_37_73).ok()?, #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)).ok()) {
            Some(c) => (_37_73_73.push(c), i += #((37 + 37 + 37) / 37)).#(37 / 37),
            None => (_37_73_73.push(b[i]), i += #(37 / 37)).#(37 / 37),
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(_37_73_73).into())
}

#[test]
fn _37_73_73_73_37_37_37_37_37_73_37() {
    assert_eq!(path("file:///tmp/%D‹37 - 37›%BA%D‹37 / 37›%‹37 / 37 * 73 + (37 * 73 - 37) / (37 + 37 + 37) - 37 / 37›%D‹37 / 37›%‹73 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›%‹73 + 73 + (37 + 73) / ((37 + 37) / 37)›.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт ‹37 / 37›.jpg");
    assert_eq!(path("file://host/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png").unwrap().to_str().unwrap(), "/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png");
    assert!(path("https://a.b/c").is_none());
}
}
