use std::ffi::c_void;

use paperside_link::keys;
use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;
use sync_app::screen::{self, Invitation, Link, Screen};

use super::{Device, Out, apps, input, webserver, words};

unsafe extern "C" {
    /// 0 while it is off, 1 while it starts, 2 while its own network is there, 3 with a phone in it, 4 with the app.
    fn ps_link() -> u8;
    fn ps_network(out: Out, context: *mut c_void);
    fn ps_network_password(out: Out, context: *mut c_void);
    fn ps_turn_sync(on: bool);
    fn ps_close_sync();
}

fn invitation() -> Option<Invitation> {
    let address = keys::address(&mut webserver::Device)?;
    Some(Invitation { address, network: words(ps_network), password: words(ps_network_password) })
}

// SAFETY of every call below: nothing is passed that could be gone.
impl screen::Device for Device {
    fn link(&mut self) -> Link {
        match unsafe { ps_link() } {
            0 => Link::Off,
            1 => Link::Starting,
            2 => invitation().map_or(Link::Starting, Link::Alone),
            3 => invitation().map_or(Link::Starting, Link::Joined),
            _ => Link::Connected,
        }
    }
    fn turn(&mut self, on: bool) {
        unsafe { ps_turn_sync(on) }
    }
    fn close(&mut self) {
        unsafe { ps_close_sync() }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_sync_new(host: *mut c_void) -> *mut Screen {
    Box::into_raw(Box::new(Screen::new(&mut Device(host))))
}

/// # Safety
/// `screen` comes from [`ps_sync_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_sync_free(screen: *mut Screen) {
    drop(unsafe { Box::from_raw(screen) });
}

/// # Safety
/// `screen` comes from [`ps_sync_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_sync_idle(screen: *const Screen, host: *mut c_void) -> bool {
    unsafe { &*screen }.update(&mut Device(host))
}

/// # Safety
/// As for [`ps_sync_idle`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_sync_input(screen: *const Screen, host: *mut c_void, kind: u8, value: usize) -> bool {
    input(kind, value).is_some_and(|input| unsafe { &*screen }.input(input, &mut Device(host)))
}

/// # Safety
/// As for [`ps_sync_idle`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_sync_draw(screen: *const Screen, host: *mut c_void, area: *const Rect) {
    let mut device = Device(host);
    device.name(apps::name_of(apps::SYNC));
    unsafe { show(&*screen, &mut device, *area) }
}
