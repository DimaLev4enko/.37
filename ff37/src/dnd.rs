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

const _73_73_73_73_37_37_73_73_37_37: &str = "text/uri-list";

pub enum _37_37_37_73_73_37_37_73_37 {

    _73_37_37_73_73_37_73_73_37_37(bool),
    _73_73_73_37_73_73_73_37_73_37(Vec<PathBuf>),
}

struct _73_73_73_37_37_37_37_37_37 {
    _73_73_37_37_37_37_73: Sender<_37_37_37_73_73_37_37_73_37>,
    ctx: egui::Context,

    _73_73_73_37_73_73_37_73_73: Option<(WlDataOffer, bool)>,
    _37_37_37_37_37_73_73: bool,
}

pub fn _37_73_73_37_73_37_73_73_37_73(_37_73_73_73_37_37_73_73_73: &impl HasDisplayHandle, ctx: egui::Context) -> Option<Receiver<_37_37_37_73_73_37_37_73_37>> {
    let RawDisplayHandle::Wayland(_73_73_73) = _37_73_73_73_37_37_73_73_73.display_handle().ok()?.as_raw() else { return None };

     let _73_37_37_37_37_37_37_73_37_73 = unsafe { Backend::from_foreign_display(_73_73_73.display.as_ptr().cast()) };
    let _73_37_73_37_37_73_73_37_37_37 = Connection::from_backend(_73_37_37_37_37_37_37_73_37_73);
    let (globals, mut queue) = registry_queue_init::<_73_73_73_37_37_37_37_37_37>(&_73_37_73_37_37_73_73_37_37_37).ok()?;
    let _73_37_73_37_73_37_73_73 = queue.handle();
    let _73_37_37_37_73_37_37_37_73_73: WlSeat = globals.bind(&_73_37_73_37_73_37_73_73, #(37 / 37)..=#(37 / 37), ()).ok()?;
    let _73_37_73_73_73_37_73_73_37_73: WlDataDeviceManager = globals.bind(&_73_37_73_37_73_37_73_73, #((37 + 37 + 37) / 37)..=#((37 + 37 + 37) / 37), ()).ok()?;
    let device = _73_37_73_73_73_37_73_73_37_73.get_data_device(&_73_37_37_37_73_37_37_37_73_73, &_73_37_73_37_73_37_73_73, ());
    let (_73_73_37_37_37_37_73, _37_73_73_37_73_37_73_73) = channel();
    std::thread::spawn(move || {
        let _37_37_37_37_73_37_73_37_73_73 = (device, globals);
        let mut _73_37_37 = _73_73_73_37_37_37_37_37_37 { _73_73_37_37_37_37_73, ctx, _73_73_73_37_73_73_37_73_73: None, _37_37_37_37_37_73_73: false };
        while queue.blocking_dispatch(&mut _73_37_37).is_ok() {}
    });
    Some(_37_73_73_37_73_37_73_73)
}

impl _73_73_73_37_37_37_37_37_37 {
    fn _37_73_37_37_37_73_37_37_73(&mut self, _73_37_73: _37_37_37_73_73_37_37_73_37) {
        let _ = self._73_73_37_37_37_37_73.send(_73_37_73);
        self.ctx.request_repaint();
    }
    fn _73_73_73_37_37_37_37_37_37_37(&mut self) {
        if let Some((_37_73_73, _)) = self._73_73_73_37_73_73_37_73_73.take() {
            _37_73_73.destroy();
        }
        if std::mem::take(&mut self._37_37_37_37_37_73_73) {
            self._37_73_37_37_37_73_37_37_73(_37_37_37_73_73_37_37_73_37::_73_37_37_73_73_37_73_73_37_37(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for _73_73_73_37_37_37_37_37_37 {
    fn event(_73_37_37: &mut _73_73_73_37_37_37_37_37_37, _: &WlDataDevice, _37_73_37_37: wl_data_device::Event, _: &(), _73_37_73_37_37_73_73_37_37_37: &Connection, _: &QueueHandle<_73_73_73_37_37_37_37_37_37>) {
        use wl_data_device::Event;
        match _37_73_37_37 {
            Event::DataOffer { id } => {
                _73_37_37._73_73_73_37_37_37_37_37_37_37();
                _73_37_37._73_73_73_37_73_73_37_73_73 = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((_37_73_73, true)) = &_73_37_37._73_73_73_37_73_73_37_73_73 {
                    _37_73_73.accept(serial, Some(_73_73_73_73_37_37_73_73_37_37.into()));
                    _37_73_73.set_actions(DndAction::Copy, DndAction::Copy);
                    _73_37_37._37_37_37_37_37_73_73 = true;
                    _73_37_37._37_73_37_37_37_73_37_37_73(_37_37_37_73_73_37_37_73_37::_73_37_37_73_73_37_73_73_37_37(true));
                }
            }
            Event::Drop => {
                if let (true, Some((_37_73_73, _)), Ok((mut from, _73_37_73_37_73))) = (_73_37_37._37_37_37_37_37_73_73, &_73_37_37._73_73_73_37_73_73_37_73_73, std::io::pipe()) {
                    _37_73_73.receive(_73_73_73_73_37_37_73_73_37_37.into(), _73_37_73_37_73.as_fd());
                    drop(_73_37_73_37_73);
                    let _37_73_73 = _37_73_73.clone();
                    let _ = _73_37_73_37_37_73_73_37_37_37.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    _37_73_73.finish();
                    let _73_37_37_73_73_73_37: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !_73_37_37_73_73_73_37.is_empty() {
                        _73_37_37._37_73_37_37_37_73_37_37_73(_37_37_37_73_73_37_37_73_37::_73_73_73_37_73_73_73_37_73_37(_73_37_37_73_73_73_37));
                    }
                }
                _73_37_37._73_73_73_37_37_37_37_37_37_37();
                let _ = _73_37_73_37_37_73_73_37_37_37.flush();
            }

             Event::Leave | Event::Selection { .. } => _73_37_37._73_73_73_37_37_37_37_37_37_37(),
            _ => {}
        }
    }
    event_created_child!(_73_73_73_37_37_37_37_37_37, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for _73_73_73_37_37_37_37_37_37 {
    fn event(_73_37_37: &mut _73_73_73_37_37_37_37_37_37, _37_73_73: &WlDataOffer, _37_73_37_37: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<_73_73_73_37_37_37_37_37_37>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((_73_37_37_37_73_73_37_37_73_37, _73_37_37_73_73_73_37))) = (_37_73_37_37, &mut _73_37_37._73_73_73_37_73_73_37_73_73) {
            *_73_37_37_73_73_73_37 |= _73_37_37_37_73_73_37_37_73_37.id() == _37_73_73.id() && mime_type == _73_73_73_73_37_37_73_73_37_37;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for _73_73_73_37_37_37_37_37_37 {
    fn event(
        _: &mut _73_73_73_37_37_37_37_37_37,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<_73_73_73_37_37_37_37_37_37>,
    ) {
    }
}

delegate_noop!(_73_73_73_37_37_37_37_37_37: ignore WlSeat);
delegate_noop!(_73_73_73_37_37_37_37_37_37: WlDataDeviceManager);

fn path(_73_37_73_73_73_73_37_37_73_73: &str) -> Option<PathBuf> {
    let _73_37_37_37_73_37 = _73_37_73_73_73_73_37_37_73_73.trim().strip_prefix("file://")?;
    let _73 = _73_37_37_37_73_37[_73_37_37_37_73_37.find('/')?..].as_bytes();
    let mut _73_37_37_37 = Vec::with_capacity(_73.len());
    let mut i = #(37 - 37);
    while i < _73.len() {
        let code = (_73[i] == b'%').then(|| _73.get(i + #(37 / 37)..i + #((37 + 37 + 37) / 37))).flatten();
        match code.and_then(|_73_73_73| u8::from_str_radix(std::str::from_utf8(_73_73_73).ok()?, #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)).ok()) {
            Some(c) => (_73_37_37_37.push(c), i += #((37 + 37 + 37) / 37)).#(37 / 37),
            None => (_73_37_37_37.push(_73[i]), i += #(37 / 37)).#(37 / 37),
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(_73_37_37_37).into())
}

#[test]
fn _73_37_73_37_73_37_37_73_73_73() {
    assert_eq!(path("file:///tmp/%D‹37 - 37›%BA%D‹37 / 37›%‹37 / 37 * 73 + (37 * 73 - 37) / (37 + 37 + 37) - 37 / 37›%D‹37 / 37›%‹73 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›%‹73 + 73 + (37 + 73) / ((37 + 37) / 37)›.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт ‹37 / 37›.jpg");
    assert_eq!(path("file://host/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png").unwrap().to_str().unwrap(), "/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png");
    assert!(path("https://a.b/c").is_none());
}
}
