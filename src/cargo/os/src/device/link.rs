use std::ffi::c_void;
use std::io;
use std::ptr::null;
use std::time::{Duration, Instant};

use paperside_link::{Gate, Gone, Link, Out as Give, PORT, Porter, Store, Tunnel, keys};
use paperside_webserver::answer;

use super::webserver::Device;
use super::{Out, collect};

/// Meanwhile the task looks after the network, too.
const TURN: Duration = Duration::from_millis(50);

unsafe extern "C" {
    fn ps_question(address: u32);
    fn ps_certificate(out: Out, context: *mut c_void) -> bool;
    fn ps_random(bytes: *mut u8, length: usize);
    fn ps_store_read(name: *const u8, length: usize, out: Out, context: *mut c_void);
    fn ps_store_write(name: *const u8, length: usize, bytes: *const u8, count: usize) -> bool;
    fn ps_tunnel_open() -> *mut c_void;
    fn ps_tunnel_take(
        tunnel: *mut c_void,
        packet: *const u8,
        length: usize,
        send: Out,
        hear: Out,
        context: *mut c_void,
    ) -> bool;
    fn ps_tunnel_write(tunnel: *mut c_void, bytes: *const u8, length: usize, send: Out, context: *mut c_void) -> bool;
    fn ps_tunnel_close(tunnel: *mut c_void);
}

// SAFETY of every call below: pointers come from live values and are used only during the call.
impl Store for Device {
    fn certificate(&mut self) -> Option<Vec<u8>> {
        let (made, certificate) = collect(|out, context| unsafe { ps_certificate(out, context) });
        made.then_some(certificate)
    }
    fn read(&mut self, name: &str) -> Vec<u8> {
        let read = |out, context| {
            unsafe { ps_store_read(name.as_ptr(), name.len(), out, context) };
            true
        };
        collect(read).1
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        unsafe { ps_store_write(name.as_ptr(), name.len(), bytes.as_ptr(), bytes.len()) }
    }
    fn random(&mut self, bytes: &mut [u8]) {
        unsafe { ps_random(bytes.as_mut_ptr(), bytes.len()) }
    }
}

impl Porter for Device {
    fn tunnel(&mut self) -> Option<Box<dyn Tunnel>> {
        let tunnel = unsafe { ps_tunnel_open() };
        (!tunnel.is_null()).then(|| Box::new(Encryption(tunnel)) as Box<dyn Tunnel>)
    }
}

/// DTLS of the firmware. Never null, and closed only by `drop`.
struct Encryption(*mut c_void);

/// Where packets go, and what was in one.
type Ways<'a> = (Give<'a>, Give<'a>);

extern "C" fn send(context: *mut c_void, bytes: *const u8, length: usize) -> bool {
    // SAFETY: the context is the pair passed with this function.
    unsafe { ((*context.cast::<Ways>()).0)(super::bytes(bytes, length)) }
    true
}

extern "C" fn hear(context: *mut c_void, bytes: *const u8, length: usize) -> bool {
    // SAFETY: as above.
    unsafe { ((*context.cast::<Ways>()).1)(super::bytes(bytes, length)) }
    true
}

impl Tunnel for Encryption {
    fn take(&mut self, packet: Option<&[u8]>, _: Instant, give: Give, heard: Give) -> Result<(), Gone> {
        let (bytes, length) = packet.map_or((null(), 0), |packet| (packet.as_ptr(), packet.len()));
        let mut ways: Ways = (give, heard);
        let here = unsafe { ps_tunnel_take(self.0, bytes, length, send, hear, (&raw mut ways).cast()) };
        here.then_some(()).ok_or(Gone)
    }
    fn write(&mut self, data: &[u8], give: Give) -> Result<(), Gone> {
        let mut ways: Ways = (give, &mut |_| {});
        let sent = unsafe { ps_tunnel_write(self.0, data.as_ptr(), data.len(), send, (&raw mut ways).cast()) };
        sent.then_some(()).ok_or(Gone)
    }
}

impl Drop for Encryption {
    fn drop(&mut self) {
        unsafe { ps_tunnel_close(self.0) }
    }
}

/// Everything that a phone reaches.
pub struct Server {
    link: Link,
    gate: Gate,
}

/// Null if a port is not free.
#[unsafe(no_mangle)]
pub extern "C" fn ps_server_start() -> *mut Server {
    let start = || io::Result::Ok(Server { link: Link::bind(("0.0.0.0", PORT))?, gate: Gate::bind("0.0.0.0:80")? });
    start().map_or(std::ptr::null_mut(), |server| Box::into_raw(Box::new(server)))
}

/// Answers at most one question, and waits a little for it.
///
/// # Safety
/// `server` comes from [`ps_server_start`] and is not stopped yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_server_poll(server: *mut Server) {
    let Server { link, gate } = unsafe { &mut *server };
    gate.poll();
    if let Some(mut talk) = link.listen(TURN, &mut Device) {
        unsafe { ps_question(u32::from_le_bytes(talk.peer().octets())) }
        // A phone that is gone ends only its own question.
        if answer(&mut talk, &mut Device).is_ok() {
            talk.end();
        }
    }
}

/// # Safety
/// As for [`ps_server_poll`]. The server must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_server_stop(server: *mut Server) {
    drop(unsafe { Box::from_raw(server) });
}

/// Tells under which name the app looks for this Picco in a network.
#[unsafe(no_mangle)]
pub extern "C" fn ps_link_name(out: Out, context: *mut c_void) -> bool {
    keys::name(&mut Device).is_some_and(|name| out(context, name.as_ptr(), name.len()))
}
