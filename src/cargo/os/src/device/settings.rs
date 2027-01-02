use std::ffi::c_void;

use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;
use settings_app::choices::{Long, Place, Setting};
use settings_app::screen::{self, Screen};

use super::{Device, Out, add, apps, input};

unsafe extern "C" {
    /// As CrossPoint keeps it. Negative if Picco does without it.
    fn ps_setting(setting: u8) -> i32;
    fn ps_keep_setting(setting: u8, kept: u8);
    fn ps_long_list(list: u8, out: Out, context: *mut c_void);
    fn ps_chosen(list: u8) -> usize;
    fn ps_choose(list: u8, at: usize);
    fn ps_has_place(place: u8) -> bool;
    fn ps_open_place(host: *mut c_void, place: u8);
    fn ps_battery() -> u8;
    fn ps_go_home();
}

/// What CrossPoint keeps for each of the choices, in their order.
const fn kept(setting: Setting) -> &'static [u8] {
    match setting {
        Setting::Sleep => &[0, 1, 3],
        // In minutes, and 31 is never.
        Setting::AutoSleep => &[5, 10, 15, 30, 31],
        Setting::Refresh => &[0, 1, 2, 3, 4, 5],
        Setting::Alignment => &[0, 1, 4],
        Setting::PageKeys | Setting::SlideSwitch | Setting::Summer => &[0, 1, 2],
        Setting::PowerKey => &[0, 1, 2, 3],
        Setting::Hours => &[1, 0],
        // Hidden is 2.
        Setting::Pictures => &[2, 0],
        Setting::LightOnWake | Setting::Hyphens | Setting::BookStyle | Setting::InBar => &[0, 1],
    }
}

// SAFETY of every call below: the host lives longer than what is drawn for it.
impl screen::Device for Device {
    fn value(&mut self, setting: Setting) -> Option<usize> {
        let now = u8::try_from(unsafe { ps_setting(setting as u8) }).ok()?;
        // It can have been set to something that is no choice here: what is closest then counts.
        let choices = kept(setting).iter().enumerate();
        choices.min_by_key(|(_, choice)| choice.abs_diff(now)).map(|(at, _)| at)
    }
    fn set(&mut self, setting: Setting, choice: usize) {
        if let Some(kept) = kept(setting).get(choice) {
            unsafe { ps_keep_setting(setting as u8, *kept) }
        }
    }
    fn list(&mut self, long: Long) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        unsafe { ps_long_list(long as u8, add, (&raw mut names).cast()) }
        names
    }
    fn chosen(&mut self, long: Long) -> usize {
        unsafe { ps_chosen(long as u8) }
    }
    fn choose(&mut self, long: Long, at: usize) {
        unsafe { ps_choose(long as u8, at) }
    }
    fn has(&mut self, place: Place) -> bool {
        unsafe { ps_has_place(place as u8) }
    }
    fn open(&mut self, place: Place) {
        unsafe { ps_open_place(self.0, place as u8) }
    }
    fn about(&mut self) -> Vec<(&'static str, String)> {
        let battery = format!("{}%", unsafe { ps_battery() });
        vec![("Version", env!("CARGO_PKG_VERSION").into()), ("Battery", battery)]
    }
    fn close(&mut self) {
        unsafe { ps_go_home() }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_settings_new(host: *mut c_void) -> *mut Screen {
    Box::into_raw(Box::new(Screen::new(&mut Device(host))))
}

/// # Safety
/// `screen` comes from [`ps_settings_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_settings_free(screen: *mut Screen) {
    drop(unsafe { Box::from_raw(screen) });
}

/// # Safety
/// `screen` comes from [`ps_settings_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_settings_input(screen: *const Screen, host: *mut c_void, kind: u8, value: usize) -> bool {
    input(kind, value).is_some_and(|input| unsafe { &*screen }.input(input, &mut Device(host)))
}

/// # Safety
/// As for [`ps_settings_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_settings_draw(screen: *const Screen, host: *mut c_void, area: *const Rect) {
    let mut device = Device(host);
    device.name(apps::name_of(apps::SETTINGS));
    unsafe { show(&*screen, &mut device, *area) }
}
