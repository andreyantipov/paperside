use std::ffi::c_void;

use super::{Out, string, text};
use sync_app::networks::{Moment, Networks, Radio};

unsafe extern "C" {
    fn ps_now() -> u32;
    fn ps_radio_joined(out: Out, context: *mut c_void) -> bool;
    fn ps_radio_known() -> usize;
    fn ps_radio_look() -> bool;
    /// `false` while it still looks. Each name comes in a call of its own.
    fn ps_radio_found(out: Out, context: *mut c_void) -> bool;
    fn ps_radio_join(name: *const u8, length: usize);
    fn ps_radio_give_up();
    fn ps_radio_note_joined(name: *const u8, length: usize);
    fn ps_radio_open() -> bool;
    fn ps_radio_close();
    fn ps_radio_phones() -> usize;
    fn ps_meeting_place(out: Out, context: *mut c_void);
    fn ps_set_meeting_place(name: *const u8, length: usize);
}

struct Device;

extern "C" fn add(context: *mut c_void, name: *const u8, length: usize) -> bool {
    // SAFETY: the context is the list passed with this function, and the name lives for this call.
    unsafe { (*context.cast::<Vec<String>>()).push(string(name, length)) }
    true
}

// SAFETY of every call below: pointers come from live values and are used only during the call.
impl Radio for Device {
    fn now(&self) -> u32 {
        unsafe { ps_now() }
    }
    fn joined(&self) -> Option<String> {
        let (is_joined, name) = text(|out, context| unsafe { ps_radio_joined(out, context) });
        is_joined.then_some(name)
    }
    fn known(&self) -> usize {
        unsafe { ps_radio_known() }
    }
    fn look(&mut self) -> bool {
        unsafe { ps_radio_look() }
    }
    fn found(&mut self) -> Option<Vec<String>> {
        let mut names: Vec<String> = Vec::new();
        unsafe { ps_radio_found(add, (&raw mut names).cast()) }.then_some(names)
    }
    fn join(&mut self, name: &str) {
        unsafe { ps_radio_join(name.as_ptr(), name.len()) }
    }
    fn give_up(&mut self) {
        unsafe { ps_radio_give_up() }
    }
    fn note_joined(&mut self, name: &str) {
        unsafe { ps_radio_note_joined(name.as_ptr(), name.len()) }
    }
    fn open(&mut self) -> bool {
        unsafe { ps_radio_open() }
    }
    fn close(&mut self) {
        unsafe { ps_radio_close() }
    }
    fn phones(&self) -> usize {
        unsafe { ps_radio_phones() }
    }
    fn meeting_place(&self) -> String {
        let write = |out, context| {
            unsafe { ps_meeting_place(out, context) };
            true
        };
        text(write).1
    }
    fn set_meeting_place(&mut self, name: &str) {
        unsafe { ps_set_meeting_place(name.as_ptr(), name.len()) }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_networks_new() -> *mut Networks {
    Box::into_raw(Box::new(Networks::new(&Device)))
}

/// # Safety
/// `networks` comes from [`ps_networks_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_networks_free(networks: *mut Networks) {
    drop(unsafe { Box::from_raw(networks) });
}

/// Returns whether the network of Picco is open.
///
/// # Safety
/// `networks` comes from [`ps_networks_new`], and only one task uses it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_networks_update(networks: *mut Networks, inviting: bool, busy: bool) -> bool {
    let networks = unsafe { &mut *networks };
    networks.update(Moment { inviting, busy }, &mut Device);
    networks.is_open()
}

/// # Safety
/// As for [`ps_networks_update`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_networks_question(networks: *mut Networks, through_own: bool) {
    unsafe { &mut *networks }.question(through_own, &mut Device);
}
