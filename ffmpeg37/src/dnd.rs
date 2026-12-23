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

const _73_73_73_37_73_37_73_73_73: &str = "text/uri-list";

pub enum _73_73_37_37_37_37_37_37_37 {

    _37_37_37_37_37_73_73_73_73(bool),
    _73_73_37_37_37_73_73_37_37_37(Vec<PathBuf>),
}

struct _37_73_73_37_37_37_37_73 {
    _73_37_37_73_37_73_37: Sender<_73_73_37_37_37_37_37_37_37>,
    _37_37_73_73_37: egui::Context,

    _37_37_73_73_37_73_73_73_37: Option<(WlDataOffer, bool)>,
    _73_73_37_73_73_37_73: bool,
}

pub fn _37_37_73_73_73_73_73_37_73_37(_37_37_37_37_73_37_73_73_73_37: &impl HasDisplayHandle, _37_37_73_73_37: egui::Context) -> Option<Receiver<_73_73_37_37_37_37_37_37_37>> {
    let RawDisplayHandle::Wayland(_37_73_37_37) = _37_37_37_37_73_37_73_73_73_37.display_handle().ok()?.as_raw() else { return None };

     let _37_73_73_73_37_73_37_37_73_37 = unsafe { Backend::from_foreign_display(_37_73_37_37.display.as_ptr().cast()) };
    let _37_73_37_37_37_37_37_73_73 = Connection::from_backend(_37_73_73_73_37_73_37_37_73_37);
    let (globals, mut _73_73_73_37_37_73_37_73_73) = registry_queue_init::<_37_73_73_37_37_37_37_73>(&_37_73_37_37_37_37_37_73_73).ok()?;
    let _73_37_73_73_73_37_73_37 = _73_73_73_37_37_73_37_73_73.handle();
    let _37_73_73_37_37_73_37_73_73_37: WlSeat = globals.bind(&_73_37_73_73_73_37_73_37, #(37 / 37)..=#(37 / 37), ()).ok()?;
    let _73_37_37_37_37_37_37_73_73_37: WlDataDeviceManager = globals.bind(&_73_37_73_73_73_37_73_37, #((37 + 37 + 37) / 37)..=#((37 + 37 + 37) / 37), ()).ok()?;
    let _73_73_73_37_37_37_73_37_73_37 = _73_37_37_37_37_37_37_73_73_37.get_data_device(&_37_73_73_37_37_73_37_73_73_37, &_73_37_73_73_73_37_73_37, ());
    let (_73_37_37_73_37_73_37, _37_73_37_73_73_73_73_73) = channel();
    std::thread::spawn(move || {
        let _37_73_37_73_73_37_73_73_73_37 = (_73_73_73_37_37_37_73_37_73_37, globals);
        let mut _37_37_37 = _37_73_73_37_37_37_37_73 { _73_37_37_73_37_73_37, _37_37_73_73_37, _37_37_73_73_37_73_73_73_37: None, _73_73_37_73_73_37_73: false };
        while _73_73_73_37_37_73_37_73_73.blocking_dispatch(&mut _37_37_37).is_ok() {}
    });
    Some(_37_73_37_73_73_73_73_73)
}

impl _37_73_73_37_37_37_37_73 {
    fn _73_37_73_37_73_73_73_37_37(&mut self, _73_37_73_37: _73_73_37_37_37_37_37_37_37) {
        let _ = self._73_37_37_73_37_73_37.send(_73_37_73_37);
        self._37_37_73_73_37.request_repaint();
    }
    fn _37_73_73_73_37_73_37_37_73(&mut self) {
        if let Some((_73_37_37_37, _)) = self._37_37_73_73_37_73_73_73_37.take() {
            _73_37_37_37.destroy();
        }
        if std::mem::take(&mut self._73_73_37_73_73_37_73) {
            self._73_37_73_37_73_73_73_37_37(_73_73_37_37_37_37_37_37_37::_37_37_37_37_37_73_73_73_73(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for _37_73_73_37_37_37_37_73 {
    fn event(_37_37_37: &mut _37_73_73_37_37_37_37_73, _: &WlDataDevice, _73_73_37_37: wl_data_device::Event, _: &(), _37_73_37_37_37_37_37_73_73: &Connection, _: &QueueHandle<_37_73_73_37_37_37_37_73>) {
        use wl_data_device::Event;
        match _73_73_37_37 {
            Event::DataOffer { id } => {
                _37_37_37._37_73_73_73_37_73_37_37_73();
                _37_37_37._37_37_73_73_37_73_73_73_37 = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((_73_37_37_37, true)) = &_37_37_37._37_37_73_73_37_73_73_73_37 {
                    _73_37_37_37.accept(serial, Some(_73_73_73_37_73_37_73_73_73.into()));
                    _73_37_37_37.set_actions(DndAction::Copy, DndAction::Copy);
                    _37_37_37._73_73_37_73_73_37_73 = true;
                    _37_37_37._73_37_73_37_73_73_73_37_37(_73_73_37_37_37_37_37_37_37::_37_37_37_37_37_73_73_73_73(true));
                }
            }
            Event::Drop => {
                if let (true, Some((_73_37_37_37, _)), Ok((mut from, _37_73_73_37_37_73))) = (_37_37_37._73_73_37_73_73_37_73, &_37_37_37._37_37_73_73_37_73_73_73_37, std::io::pipe()) {
                    _73_37_37_37.receive(_73_73_73_37_73_37_73_73_73.into(), _37_73_73_37_37_73.as_fd());
                    drop(_37_73_73_37_37_73);
                    let _73_37_37_37 = _73_37_37_37.clone();
                    let _ = _37_73_37_37_37_37_37_73_73.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    _73_37_37_37.finish();
                    let _37_37_37_37_37_73_37: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !_37_37_37_37_37_73_37.is_empty() {
                        _37_37_37._73_37_73_37_73_73_73_37_37(_73_73_37_37_37_37_37_37_37::_73_73_37_37_37_73_73_37_37_37(_37_37_37_37_37_73_37));
                    }
                }
                _37_37_37._37_73_73_73_37_73_37_37_73();
                let _ = _37_73_37_37_37_37_37_73_73.flush();
            }

             Event::Leave | Event::Selection { .. } => _37_37_37._37_73_73_73_37_73_37_37_73(),
            _ => {}
        }
    }
    event_created_child!(_37_73_73_37_37_37_37_73, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for _37_73_73_37_37_37_37_73 {
    fn event(_37_37_37: &mut _37_73_73_37_37_37_37_73, _73_37_37_37: &WlDataOffer, _73_73_37_37: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<_37_73_73_37_37_37_37_73>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((_37_73_37_73_37_73_37_37_37_37, _37_37_37_37_37_73_37))) = (_73_73_37_37, &mut _37_37_37._37_37_73_73_37_73_73_73_37) {
            *_37_37_37_37_37_73_37 |= _37_73_37_73_37_73_37_37_37_37.id() == _73_37_37_37.id() && mime_type == _73_73_73_37_73_37_73_73_73;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for _37_73_73_37_37_37_37_73 {
    fn event(
        _: &mut _37_73_73_37_37_37_37_73,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<_37_73_73_37_37_37_37_73>,
    ) {
    }
}

delegate_noop!(_37_73_73_37_37_37_37_73: ignore WlSeat);
delegate_noop!(_37_73_73_37_37_37_37_73: WlDataDeviceManager);

fn path(_73_37_37_73_37_37_73_73_73_37: &str) -> Option<PathBuf> {
    let _73_37_73_37_37_37_37 = _73_37_37_73_37_37_73_73_73_37.trim().strip_prefix("file://")?;
    let _37 = _73_37_73_37_37_37_37[_73_37_73_37_37_37_37.find('/')?..].as_bytes();
    let mut _73_73_73 = Vec::with_capacity(_37.len());
    let mut i = #(37 - 37);
    while i < _37.len() {
        let code = (_37[i] == b'%').then(|| _37.get(i + #(37 / 37)..i + #((37 + 37 + 37) / 37))).flatten();
        match code.and_then(|_37_73_37_37| u8::from_str_radix(std::str::from_utf8(_37_73_37_37).ok()?, #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)).ok()) {
            Some(_73_37) => (_73_73_73.push(_73_37), i += #((37 + 37 + 37) / 37)).#(37 / 37),
            None => (_73_73_73.push(_37[i]), i += #(37 / 37)).#(37 / 37),
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(_73_73_73).into())
}

#[test]
fn _37_73_73_73_37_37_37_37_37_73() {
    assert_eq!(path("file:///tmp/%D‹37 - 37›%BA%D‹37 / 37›%‹37 / 37 * 73 + (37 * 73 - 37) / (37 + 37 + 37) - 37 / 37›%D‹37 / 37›%‹73 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›%‹73 + 73 + (37 + 73) / ((37 + 37) / 37)›.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт ‹37 / 37›.jpg");
    assert_eq!(path("file://host/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png").unwrap().to_str().unwrap(), "/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png");
    assert!(path("https://a.b/c").is_none());
}
}
