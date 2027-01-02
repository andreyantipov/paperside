//! The pages of the settings that have the radio for themselves.

use std::ffi::c_void;
use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;
use settings_app::choices::Place;
use settings_app::live::Live;
use settings_app::remote::{Event, Peer, Remote, Remotes, State};
use settings_app::update::{Answer, Update, Updater};
use settings_app::wifi::{Network, Radio, Wifi};

use super::program::{ps_ask_text, written};
use super::{Device, Out, add, apps, input, string, text};

type AddNetwork = extern "C" fn(context: *mut c_void, name: *const u8, length: usize, is_locked: bool);

unsafe extern "C" {
    fn ps_now() -> u32;
    fn ps_radio_joined(out: Out, context: *mut c_void) -> bool;
    fn ps_radio_look() -> bool;
    fn ps_radio_give_up();
    /// `false` while it still looks.
    fn ps_wifi_seen(out: AddNetwork, context: *mut c_void) -> bool;
    /// Without a password, which is a null pointer, it takes the one that it keeps.
    fn ps_wifi_join(name: *const u8, length: usize, password: *const u8, count: usize);
    fn ps_wifi_failed() -> bool;
    fn ps_wifi_knows(name: *const u8, length: usize) -> bool;
    fn ps_wifi_keep(name: *const u8, length: usize, password: *const u8, count: usize);
    fn ps_wifi_forget(name: *const u8, length: usize);
    fn ps_close_place(host: *mut c_void);
    fn ps_ask_newest(host: *mut c_void);
    fn ps_install_newest(host: *mut c_void);
    /// 0 is no answer yet, 1 is the newest, and 2 a newer one or 3 trouble with a text.
    fn ps_answer(host: *mut c_void, out: Out, context: *mut c_void) -> u8;
    /// One bit for each: it is on, it has failed, it is linking.
    fn ps_remote_state() -> u8;
    fn ps_remote_turn(on: bool);
    /// The address and the name of each, one after the other.
    fn ps_remote_own(out: Out, context: *mut c_void);
    fn ps_remote_near(out: Out, context: *mut c_void);
    fn ps_remote_linked(out: Out, context: *mut c_void) -> bool;
    fn ps_remote_link(address: *const u8, length: usize, name: *const u8, count: usize);
    fn ps_remote_forget(address: *const u8, length: usize);
    fn ps_remote_key(key: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_remote_clear(key: usize);
    fn ps_remote_teach(key: usize, code: u32, is_held: bool);
    fn ps_remote_event(event: *mut RawEvent) -> bool;
}

#[repr(C)]
#[derive(Default)]
struct RawEvent {
    code: u32,
    at: u32,
    is_down: bool,
    is_rest: bool,
}

extern "C" fn add_network(context: *mut c_void, name: *const u8, length: usize, is_locked: bool) {
    // SAFETY: the context is the list passed with this function, and the name lives for this call.
    unsafe { (*context.cast::<Vec<Network>>()).push(Network { name: string(name, length), is_locked }) }
}

fn peers(call: unsafe extern "C" fn(Out, *mut c_void)) -> Vec<Peer> {
    let mut words: Vec<String> = Vec::new();
    // SAFETY: the list lives longer than the call.
    unsafe { call(add, (&raw mut words).cast()) }
    let peer = |pair: &[String]| Peer { address: pair[0].clone(), name: pair[1].clone() };
    words.chunks_exact(2).map(peer).collect()
}

// SAFETY of every call below: pointers come from live values and are used only during the call, and the host lives
// longer than its page.
impl Radio for Device {
    fn now(&self) -> u32 {
        unsafe { ps_now() }
    }
    fn look(&mut self) -> bool {
        unsafe { ps_radio_look() }
    }
    fn seen(&mut self) -> Option<Vec<Network>> {
        let mut networks: Vec<Network> = Vec::new();
        unsafe { ps_wifi_seen(add_network, (&raw mut networks).cast()) }.then_some(networks)
    }
    fn joined(&self) -> Option<String> {
        let (is_joined, name) = text(|out, context| unsafe { ps_radio_joined(out, context) });
        is_joined.then_some(name)
    }
    fn join(&mut self, name: &str, password: Option<&str>) {
        let (bytes, count) = password.map_or((std::ptr::null(), 0), |password| (password.as_ptr(), password.len()));
        unsafe { ps_wifi_join(name.as_ptr(), name.len(), bytes, count) }
    }
    fn has_failed(&self) -> bool {
        unsafe { ps_wifi_failed() }
    }
    fn give_up(&mut self) {
        unsafe { ps_radio_give_up() }
    }
    fn knows(&self, name: &str) -> bool {
        unsafe { ps_wifi_knows(name.as_ptr(), name.len()) }
    }
    fn keep(&mut self, name: &str, password: &str) {
        unsafe { ps_wifi_keep(name.as_ptr(), name.len(), password.as_ptr(), password.len()) }
    }
    fn forget(&mut self, name: &str) {
        unsafe { ps_wifi_forget(name.as_ptr(), name.len()) }
    }
    fn ask(&mut self, title: &str) {
        unsafe { ps_ask_text(title.as_ptr(), title.len(), std::ptr::null(), 0) }
    }
    fn typed(&mut self) -> Option<String> {
        written().take()
    }
    fn close(&mut self) {
        unsafe { ps_close_place(self.0) }
    }
}

impl Updater for Device {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }
    fn ask_newest(&mut self) {
        unsafe { ps_ask_newest(self.0) }
    }
    fn install(&mut self) {
        unsafe { ps_install_newest(self.0) }
    }
    fn answer(&mut self) -> Option<Answer> {
        let mut kind = 0;
        let words = text(|out, context| {
            kind = unsafe { ps_answer(self.0, out, context) };
            true
        })
        .1;
        match kind {
            0 => None,
            1 => Some(Answer::Newest),
            2 => Some(Answer::Newer(words)),
            _ => Some(Answer::Trouble(words)),
        }
    }
}

impl Remotes for Device {
    fn state(&mut self) -> State {
        let bits = unsafe { ps_remote_state() };
        let (is_linked, address) = text(|out, context| unsafe { ps_remote_linked(out, context) });
        State {
            on: bits & 1 != 0,
            has_failed: bits & 2 != 0,
            linked: is_linked.then_some(address),
            is_linking: bits & 4 != 0,
            own: peers(ps_remote_own),
            near: peers(ps_remote_near),
        }
    }
    fn turn(&mut self, on: bool) {
        unsafe { ps_remote_turn(on) }
    }
    fn link(&mut self, Peer { address, name }: &Peer) {
        unsafe { ps_remote_link(address.as_ptr(), address.len(), name.as_ptr(), name.len()) }
    }
    fn forget(&mut self, address: &str) {
        unsafe { ps_remote_forget(address.as_ptr(), address.len()) }
    }
    fn key(&mut self, key: usize) -> Option<String> {
        let (is_set, name) = text(|out, context| unsafe { ps_remote_key(key, out, context) });
        is_set.then_some(name)
    }
    fn clear(&mut self, key: usize) {
        unsafe { ps_remote_clear(key) }
    }
    fn teach(&mut self, key: usize, code: u32, is_held: bool) {
        unsafe { ps_remote_teach(key, code, is_held) }
    }
    fn event(&mut self) -> Option<Event> {
        let mut event = RawEvent::default();
        let RawEvent { code, at, is_down, is_rest } = unsafe { ps_remote_event(&raw mut event) }.then_some(event)?;
        Some(Event { code, is_down, at, is_rest })
    }
    fn now(&self) -> u32 {
        unsafe { ps_now() }
    }
    fn close(&mut self) {
        unsafe { ps_close_place(self.0) }
    }
}

/// Input and drawing come from different tasks.
pub struct Shown(Mutex<Box<dyn Live>>);

impl Shown {
    fn page(&self) -> MutexGuard<'_, Box<dyn Live>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `place` is a [`Place`]. The radio is on by now.
#[unsafe(no_mangle)]
pub extern "C" fn ps_place_new(host: *mut c_void, place: u8) -> *mut Shown {
    let device = Device(host);
    let page: Box<dyn Live> = match place {
        place if place == Place::Wifi as u8 => Box::new(Wifi::new(device)),
        place if place == Place::Remote as u8 => Box::new(Remote::new(device)),
        _ => Box::new(Update::new(device)),
    };
    Box::into_raw(Box::new(Shown(Mutex::new(page))))
}

/// # Safety
/// `page` comes from [`ps_place_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_place_free(page: *mut Shown) {
    drop(unsafe { Box::from_raw(page) });
}

/// # Safety
/// `page` comes from [`ps_place_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_place_input(page: *const Shown, kind: u8, value: usize) -> bool {
    input(kind, value).is_some_and(|input| unsafe { &*page }.page().input(input))
}

/// What was written on the keyboard that the page has asked for.
///
/// # Safety
/// As for [`ps_place_input`]; the text is valid for reads of that many bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_place_typed(page: *const Shown, text: *const u8, length: usize) -> bool {
    *written() = Some(unsafe { string(text, length) });
    unsafe { &*page }.page().input(Input::Typed)
}

/// # Safety
/// As for [`ps_place_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_place_poll(page: *const Shown) -> bool {
    unsafe { &*page }.page().poll()
}

/// # Safety
/// As for [`ps_place_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_place_draw(page: *const Shown, host: *mut c_void, area: *const Rect) {
    let mut device = Device(host);
    device.name(apps::name_of(apps::SETTINGS));
    unsafe { show(&**(*page).page(), &mut device, *area) }
}
