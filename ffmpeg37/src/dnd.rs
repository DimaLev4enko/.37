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

const _73_73_73_73_73_37_73_73_37: &str = "text/uri-list";

pub enum _73_37_37_73_73_37_73_37 {

    _37_37_73_37_37_73_73_73_37(bool),
    _73_37_73_37_73_37_73_37_73(Vec<PathBuf>),
}

struct _37_37_73_37_37_37_37_37 {
    _73_37_37_37_73_37_37: Sender<_73_37_37_73_73_37_73_37>,
    _37_37_37_73_37: egui::Context,

    _73_37_73_37_73_37_37_37_37: Option<(WlDataOffer, bool)>,
    _73_37_73_37_73_37_73: bool,
}

pub fn _73_73_37_73_37_73_73_37_37_37(_37_37_73_37_37_37_73_37_73: &impl HasDisplayHandle, _37_37_37_73_37: egui::Context) -> Option<Receiver<_73_37_37_73_73_37_73_37>> {
    let RawDisplayHandle::Wayland(_73_73_73) = _37_37_73_37_37_37_73_37_73.display_handle().ok()?.as_raw() else { return None };

     let _37_37_37_73_73_37_37_37_37_37 = unsafe { Backend::from_foreign_display(_73_73_73.display.as_ptr().cast()) };
    let _73_37_73_37_37_37_37_73_37 = Connection::from_backend(_37_37_37_73_73_37_37_37_37_37);
    let (globals, mut _73_37_37_37_73_73_37_73_37) = registry_queue_init::<_37_37_73_37_37_37_37_37>(&_73_37_73_37_37_37_37_73_37).ok()?;
    let _37_37_73_37_73_73_73_37 = _73_37_37_37_73_73_37_73_37.handle();
    let _37_37_73_73_73_37_37_73_37_37: WlSeat = globals.bind(&_37_37_73_37_73_73_73_37, #(37 / 37)..=#(37 / 37), ()).ok()?;
    let _37_73_37_37_73_73_73_37_37_37: WlDataDeviceManager = globals.bind(&_37_37_73_37_73_73_73_37, #((37 + 37 + 37) / 37)..=#((37 + 37 + 37) / 37), ()).ok()?;
    let _37_37_73_37_73_73_37_37_37_37 = _37_73_37_37_73_73_73_37_37_37.get_data_device(&_37_37_73_73_73_37_37_73_37_37, &_37_37_73_37_73_73_73_37, ());
    let (_73_37_37_37_73_37_37, _73_73_37_37_73_37_73_37) = channel();
    std::thread::spawn(move || {
        let _37_73_37_37_37_37_73_73_37_37 = (_37_37_73_37_73_73_37_37_37_37, globals);
        let mut _37_37_37 = _37_37_73_37_37_37_37_37 { _73_37_37_37_73_37_37, _37_37_37_73_37, _73_37_73_37_73_37_37_37_37: None, _73_37_73_37_73_37_73: false };
        while _73_37_37_37_73_73_37_73_37.blocking_dispatch(&mut _37_37_37).is_ok() {}
    });
    Some(_73_73_37_37_73_37_73_37)
}

impl _37_37_73_37_37_37_37_37 {
    fn _37_73_73_73_73_73_37_73(&mut self, _37_73_73_37: _73_37_37_73_73_37_73_37) {
        let _ = self._73_37_37_37_73_37_37.send(_37_73_73_37);
        self._37_37_37_73_37.request_repaint();
    }
    fn _73_73_37_37_73_37_73_37_37(&mut self) {
        if let Some((_37_73_37_37, _)) = self._73_37_73_37_73_37_37_37_37.take() {
            _37_73_37_37.destroy();
        }
        if std::mem::take(&mut self._73_37_73_37_73_37_73) {
            self._37_73_73_73_73_73_37_73(_73_37_37_73_73_37_73_37::_37_37_73_37_37_73_73_73_37(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for _37_37_73_37_37_37_37_37 {
    fn event(_37_37_37: &mut _37_37_73_37_37_37_37_37, _: &WlDataDevice, _73_37_73_37: wl_data_device::Event, _: &(), _73_37_73_37_37_37_37_73_37: &Connection, _: &QueueHandle<_37_37_73_37_37_37_37_37>) {
        use wl_data_device::Event;
        match _73_37_73_37 {
            Event::DataOffer { id } => {
                _37_37_37._73_73_37_37_73_37_73_37_37();
                _37_37_37._73_37_73_37_73_37_37_37_37 = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((_37_73_37_37, true)) = &_37_37_37._73_37_73_37_73_37_37_37_37 {
                    _37_73_37_37.accept(serial, Some(_73_73_73_73_73_37_73_73_37.into()));
                    _37_73_37_37.set_actions(DndAction::Copy, DndAction::Copy);
                    _37_37_37._73_37_73_37_73_37_73 = true;
                    _37_37_37._37_73_73_73_73_73_37_73(_73_37_37_73_73_37_73_37::_37_37_73_37_37_73_73_73_37(true));
                }
            }
            Event::Drop => {
                if let (true, Some((_37_73_37_37, _)), Ok((mut from, _37_73_37_37_73_37))) = (_37_37_37._73_37_73_37_73_37_73, &_37_37_37._73_37_73_37_73_37_37_37_37, std::io::pipe()) {
                    _37_73_37_37.receive(_73_73_73_73_73_37_73_73_37.into(), _37_73_37_37_73_37.as_fd());
                    drop(_37_73_37_37_73_37);
                    let _37_73_37_37 = _37_73_37_37.clone();
                    let _ = _73_37_73_37_37_37_37_73_37.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    _37_73_37_37.finish();
                    let _73_37_73_73_73_37: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !_73_37_73_73_73_37.is_empty() {
                        _37_37_37._37_73_73_73_73_73_37_73(_73_37_37_73_73_37_73_37::_73_37_73_37_73_37_73_37_73(_73_37_73_73_73_37));
                    }
                }
                _37_37_37._73_73_37_37_73_37_73_37_37();
                let _ = _73_37_73_37_37_37_37_73_37.flush();
            }

             Event::Leave | Event::Selection { .. } => _37_37_37._73_73_37_37_73_37_73_37_37(),
            _ => {}
        }
    }
    event_created_child!(_37_37_73_37_37_37_37_37, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for _37_37_73_37_37_37_37_37 {
    fn event(_37_37_37: &mut _37_37_73_37_37_37_37_37, _37_73_37_37: &WlDataOffer, _73_37_73_37: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<_37_37_73_37_37_37_37_37>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((_37_37_37_37_37_73_37_37_73, _73_37_73_73_73_37))) = (_73_37_73_37, &mut _37_37_37._73_37_73_37_73_37_37_37_37) {
            *_73_37_73_73_73_37 |= _37_37_37_37_37_73_37_37_73.id() == _37_73_37_37.id() && mime_type == _73_73_73_73_73_37_73_73_37;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for _37_37_73_37_37_37_37_37 {
    fn event(
        _: &mut _37_37_73_37_37_37_37_37,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<_37_37_73_37_37_37_37_37>,
    ) {
    }
}

delegate_noop!(_37_37_73_37_37_37_37_37: ignore WlSeat);
delegate_noop!(_37_37_73_37_37_37_37_37: WlDataDeviceManager);

fn path(_73_37_73_37_73_73_37_73_37_37: &str) -> Option<PathBuf> {
    let _73_37_37_73_73_37 = _73_37_73_37_73_73_37_73_37_37.trim().strip_prefix("file://")?;
    let _73_37 = _73_37_37_73_73_37[_73_37_37_73_73_37.find('/')?..].as_bytes();
    let mut _37_73_73 = Vec::with_capacity(_73_37.len());
    let mut i = #(37 - 37);
    while i < _73_37.len() {
        let code = (_73_37[i] == b'%').then(|| _73_37.get(i + #(37 / 37)..i + #((37 + 37 + 37) / 37))).flatten();
        match code.and_then(|_73_73_73| u8::from_str_radix(std::str::from_utf8(_73_73_73).ok()?, #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)).ok()) {
            Some(_37_73) => (_37_73_73.push(_37_73), i += #((37 + 37 + 37) / 37)).#(37 / 37),
            None => (_37_73_73.push(_73_37[i]), i += #(37 / 37)).#(37 / 37),
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(_37_73_73).into())
}

#[test]
fn _73_37_37_73_37_73_73_73_37_37() {
    assert_eq!(path("file:///tmp/%D‹37 - 37›%BA%D‹37 / 37›%‹37 / 37 * 73 + (37 * 73 - 37) / (37 + 37 + 37) - 37 / 37›%D‹37 / 37›%‹73 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›%‹73 + 73 + (37 + 73) / ((37 + 37) / 37)›.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт ‹37 / 37›.jpg");
    assert_eq!(path("file://host/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png").unwrap().to_str().unwrap(), "/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png");
    assert!(path("https://a.b/c").is_none());
}
}
