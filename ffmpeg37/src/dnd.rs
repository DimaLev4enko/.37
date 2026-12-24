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

const _37_73_37_73_73_37_37_73_37_37: &str = "text/uri-list";

pub enum _37_37_37_37_37_37_37_73_37 {

    _37_37_73_37_37_73_37_73_37_37(bool),
    _37_37_73_73_73_73_37_37_73_37(Vec<PathBuf>),
}

struct _73_37_37_37_73_73_73_73 {
    _37_37_73_73_37_37_73: Sender<_37_37_37_37_37_37_37_73_37>,
    _73_73_37_73_37: egui::Context,

    _37_37_73_73_37_37_37_73_73: Option<(WlDataOffer, bool)>,
    _37_73_37_73_73_37_73: bool,
}

pub fn _73_37_37_73_37_37_37_73_37_73(_73_37_37_37_73_73_73_73_37_73: &impl HasDisplayHandle, _73_73_37_73_37: egui::Context) -> Option<Receiver<_37_37_37_37_37_37_37_73_37>> {
    let RawDisplayHandle::Wayland(_37_37_37_37) = _73_37_37_37_73_73_73_73_37_73.display_handle().ok()?.as_raw() else { return None };

     let _73_37_73_37_73_73_37_37_37_73 = unsafe { Backend::from_foreign_display(_37_37_37_37.display.as_ptr().cast()) };
    let _73_37_73_37_73_73_37_37_37_37 = Connection::from_backend(_73_37_73_37_73_73_37_37_37_73);
    let (globals, mut _73_73_73_37_37_73_73_37_37_37) = registry_queue_init::<_73_37_37_37_73_73_73_73>(&_73_37_73_37_73_73_37_37_37_37).ok()?;
    let _37_37_73_37_37_37_73_73 = _73_73_73_37_37_73_73_37_37_37.handle();
    let _73_37_37_37_37_37_73_73_37_73: WlSeat = globals.bind(&_37_37_73_37_37_37_73_73, #(37 / 37)..=#(37 / 37), ()).ok()?;
    let _73_73_73_73_37_37_37_73_37_73: WlDataDeviceManager = globals.bind(&_37_37_73_37_37_37_73_73, #((37 + 37 + 37) / 37)..=#((37 + 37 + 37) / 37), ()).ok()?;
    let _37_37_37_37_73_37_73_37_37_73 = _73_73_73_73_37_37_37_73_37_73.get_data_device(&_73_37_37_37_37_37_73_73_37_73, &_37_37_73_37_37_37_73_73, ());
    let (_37_37_73_73_37_37_73, _37_73_73_73_73_73_73_73) = channel();
    std::thread::spawn(move || {
        let _73_73_73_73_73_73_73_73_37_73 = (_37_37_37_37_73_37_73_37_37_73, globals);
        let mut _73_73 = _73_37_37_37_73_73_73_73 { _37_37_73_73_37_37_73, _73_73_37_73_37, _37_37_73_73_37_37_37_73_73: None, _37_73_37_73_73_37_73: false };
        while _73_73_73_37_37_73_73_37_37_37.blocking_dispatch(&mut _73_73).is_ok() {}
    });
    Some(_37_73_73_73_73_73_73_73)
}

impl _73_37_37_37_73_73_73_73 {
    fn _73_73_37_37_37_37_37_37_73(&mut self, _73_37_37_37: _37_37_37_37_37_37_37_73_37) {
        let _ = self._37_37_73_73_37_37_73.send(_73_37_37_37);
        self._73_73_37_73_37.request_repaint();
    }
    fn _37_37_37_73_73_37_73_73_73(&mut self) {
        if let Some((_73_37_73, _)) = self._37_37_73_73_37_37_37_73_73.take() {
            _73_37_73.destroy();
        }
        if std::mem::take(&mut self._37_73_37_73_73_37_73) {
            self._73_73_37_37_37_37_37_37_73(_37_37_37_37_37_37_37_73_37::_37_37_73_37_37_73_37_73_37_37(false));
        }
    }
}

impl Dispatch<WlDataDevice, ()> for _73_37_37_37_73_73_73_73 {
    fn event(_73_73: &mut _73_37_37_37_73_73_73_73, _: &WlDataDevice, _73_73_37_37: wl_data_device::Event, _: &(), _73_37_73_37_73_73_37_37_37_37: &Connection, _: &QueueHandle<_73_37_37_37_73_73_73_73>) {
        use wl_data_device::Event;
        match _73_73_37_37 {
            Event::DataOffer { id } => {
                _73_73._37_37_37_73_73_37_73_73_73();
                _73_73._37_37_73_73_37_37_37_73_73 = Some((id, false));
            }
            Event::Enter { serial, .. } => {
                if let Some((_73_37_73, true)) = &_73_73._37_37_73_73_37_37_37_73_73 {
                    _73_37_73.accept(serial, Some(_37_73_37_73_73_37_37_73_37_37.into()));
                    _73_37_73.set_actions(DndAction::Copy, DndAction::Copy);
                    _73_73._37_73_37_73_73_37_73 = true;
                    _73_73._73_73_37_37_37_37_37_37_73(_37_37_37_37_37_37_37_73_37::_37_37_73_37_37_73_37_73_37_37(true));
                }
            }
            Event::Drop => {
                if let (true, Some((_73_37_73, _)), Ok((mut from, _73_73_37_73_73_37))) = (_73_73._37_73_37_73_73_37_73, &_73_73._37_37_73_73_37_37_37_73_73, std::io::pipe()) {
                    _73_37_73.receive(_37_73_37_73_73_37_37_73_37_37.into(), _73_73_37_73_73_37.as_fd());
                    drop(_73_73_37_73_73_37);
                    let _73_37_73 = _73_37_73.clone();
                    let _ = _73_37_73_37_73_73_37_37_37_37.flush();
                    let mut text = String::new();
                    let ok = from.read_to_string(&mut text).is_ok();
                    _73_37_73.finish();
                    let _37_37_37_37_73_37_73: Vec<PathBuf> = text.lines().filter_map(path).collect();
                    if ok && !_37_37_37_37_73_37_73.is_empty() {
                        _73_73._73_73_37_37_37_37_37_37_73(_37_37_37_37_37_37_37_73_37::_37_37_73_73_73_73_37_37_73_37(_37_37_37_37_73_37_73));
                    }
                }
                _73_73._37_37_37_73_73_37_73_73_73();
                let _ = _73_37_73_37_73_73_37_37_37_37.flush();
            }

             Event::Leave | Event::Selection { .. } => _73_73._37_37_37_73_73_37_73_73_73(),
            _ => {}
        }
    }
    event_created_child!(_73_37_37_37_73_73_73_73, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for _73_37_37_37_73_73_73_73 {
    fn event(_73_73: &mut _73_37_37_37_73_73_73_73, _73_37_73: &WlDataOffer, _73_73_37_37: wl_data_offer::Event, _: &(), _: &Connection, _: &QueueHandle<_73_37_37_37_73_73_73_73>) {
        if let (wl_data_offer::Event::Offer { mime_type }, Some((_37_73_73_37_73_73_73_73_37_37, _37_37_37_37_73_37_73))) = (_73_73_37_37, &mut _73_73._37_37_73_73_37_37_37_73_73) {
            *_37_37_37_37_73_37_73 |= _37_73_73_37_73_73_73_73_37_37.id() == _73_37_73.id() && mime_type == _37_73_37_73_73_37_37_73_37_37;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for _73_37_37_37_73_73_73_73 {
    fn event(
        _: &mut _73_37_37_37_73_73_73_73,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<_73_37_37_37_73_73_73_73>,
    ) {
    }
}

delegate_noop!(_73_37_37_37_73_73_73_73: ignore WlSeat);
delegate_noop!(_73_37_37_37_73_73_73_73: WlDataDeviceManager);

fn path(_37_37_73_73_37_73_73_73_37_73: &str) -> Option<PathBuf> {
    let _37_73_37_37_73_37 = _37_37_73_73_37_73_73_73_37_73.trim().strip_prefix("file://")?;
    let _73 = _37_73_37_37_73_37[_37_73_37_37_73_37.find('/')?..].as_bytes();
    let mut _73_73_73 = Vec::with_capacity(_73.len());
    let mut i = #(37 - 37);
    while i < _73.len() {
        let code = (_73[i] == b'%').then(|| _73.get(i + #(37 / 37)..i + #((37 + 37 + 37) / 37))).flatten();
        match code.and_then(|_37_37_37_37| u8::from_str_radix(std::str::from_utf8(_37_37_37_37).ok()?, #((73 - 37) / ((37 + 37) / 37) - (37 + 37) / 37)).ok()) {
            Some(c) => (_73_73_73.push(c), i += #((37 + 37 + 37) / 37)).#(37 / 37),
            None => (_73_73_73.push(_73[i]), i += #(37 / 37)).#(37 / 37),
        }
    }
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(_73_73_73).into())
}

#[test]
fn _37_73_73_73_73_73_37_37_73_73() {
    assert_eq!(path("file:///tmp/%D‹37 - 37›%BA%D‹37 / 37›%‹37 / 37 * 73 + (37 * 73 - 37) / (37 + 37 + 37) - 37 / 37›%D‹37 / 37›%‹73 + (73 - 37) / ((37 + 37 + 37 + 37) / 37)›%‹73 + 73 + (37 + 73) / ((37 + 37) / 37)›.jpg\r").unwrap().to_str().unwrap(), "/tmp/кіт ‹37 / 37›.jpg");
    assert_eq!(path("file://host/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png").unwrap().to_str().unwrap(), "/tmp/‹(37 + 37) / 37 * 37 + 37 - (73 - 37) / ((37 + 37 + 37) / 37) + 37 / 37›%.png");
    assert!(path("https://a.b/c").is_none());
}
}
