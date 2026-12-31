use std::ffi::c_void;

use paperside_webserver::{Document, Entry, Host, Server};

use super::{Out, out, string, text};

type Each = extern "C" fn(context: *mut c_void, name: *const u8, length: usize, size: u64, folder: bool) -> bool;

unsafe extern "C" {
    fn ps_tick() -> bool;
    fn ps_hotspot_address(out: Out, context: *mut c_void) -> bool;
    fn ps_read_document(document: u8, out: Out, context: *mut c_void) -> bool;
    fn ps_change_document(
        document: u8,
        delete: bool,
        json: *const u8,
        length: usize,
        error: Out,
        context: *mut c_void,
    ) -> bool;
    fn ps_is_protected(path: *const u8, length: usize) -> bool;
    fn ps_find(path: *const u8, length: usize, each: Each, context: *mut c_void) -> bool;
    fn ps_list(path: *const u8, length: usize, each: Each, context: *mut c_void) -> bool;
    fn ps_create_folder(path: *const u8, length: usize) -> bool;
    fn ps_rename(from: *const u8, from_length: usize, to: *const u8, to_length: usize) -> bool;
    fn ps_remove(path: *const u8, length: usize) -> bool;
    fn ps_open(path: *const u8, length: usize, create: bool) -> bool;
    fn ps_read(buffer: *mut u8, length: usize) -> i32;
    fn ps_write(bytes: *const u8, length: usize) -> bool;
    fn ps_close() -> bool;
    fn ps_finish_upload(part: *const u8, part_length: usize, path: *const u8, length: usize) -> bool;
}

extern "C" fn each(context: *mut c_void, name: *const u8, length: usize, size: u64, folder: bool) -> bool {
    // SAFETY: the context is the closure passed with this function, and the name lives for this call.
    unsafe {
        let name = string(name, length);
        (*context.cast::<&mut dyn FnMut(Entry) -> bool>())(Entry { name, size, folder })
    }
}

struct Device;

// SAFETY of every call below: pointers come from live slices and are used only during the call.
impl Device {
    fn change(&mut self, document: Document, delete: bool, json: &[u8]) -> Result<(), String> {
        let (ok, error) = text(|out, context| unsafe {
            ps_change_document(document as u8, delete, json.as_ptr(), json.len(), out, context)
        });
        if ok { Ok(()) } else { Err(error) }
    }
}

impl Host for Device {
    fn tick(&mut self) -> bool {
        unsafe { ps_tick() }
    }
    fn hotspot_address(&self) -> Option<String> {
        let (active, address) = text(|out, context| unsafe { ps_hotspot_address(out, context) });
        active.then_some(address)
    }
    fn read_document(&mut self, document: Document, mut write: &mut dyn FnMut(&[u8]) -> bool) -> bool {
        unsafe { ps_read_document(document as u8, out, (&raw mut write).cast()) }
    }
    fn update_document(&mut self, document: Document, json: &[u8]) -> Result<(), String> {
        self.change(document, false, json)
    }
    fn delete_from_document(&mut self, document: Document, json: &[u8]) -> Result<(), String> {
        self.change(document, true, json)
    }
    fn is_protected(&mut self, path: &str) -> bool {
        unsafe { ps_is_protected(path.as_ptr(), path.len()) }
    }
    fn find(&mut self, path: &str) -> Option<Entry> {
        let mut found = None;
        let mut keep: &mut dyn FnMut(Entry) -> bool = &mut |entry| {
            found = Some(entry);
            true
        };
        unsafe { ps_find(path.as_ptr(), path.len(), each, (&raw mut keep).cast()) };
        found
    }
    fn list(&mut self, folder: &str, mut visit: &mut dyn FnMut(Entry) -> bool) -> bool {
        unsafe { ps_list(folder.as_ptr(), folder.len(), each, (&raw mut visit).cast()) }
    }
    fn create_folder(&mut self, path: &str) -> bool {
        unsafe { ps_create_folder(path.as_ptr(), path.len()) }
    }
    fn rename(&mut self, from: &str, to: &str) -> bool {
        unsafe { ps_rename(from.as_ptr(), from.len(), to.as_ptr(), to.len()) }
    }
    fn remove(&mut self, path: &str) -> bool {
        unsafe { ps_remove(path.as_ptr(), path.len()) }
    }
    fn open(&mut self, path: &str) -> bool {
        unsafe { ps_open(path.as_ptr(), path.len(), false) }
    }
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize> {
        usize::try_from(unsafe { ps_read(buffer.as_mut_ptr(), buffer.len()) }).ok()
    }
    fn create(&mut self, path: &str) -> bool {
        unsafe { ps_open(path.as_ptr(), path.len(), true) }
    }
    fn write(&mut self, bytes: &[u8]) -> bool {
        unsafe { ps_write(bytes.as_ptr(), bytes.len()) }
    }
    fn close(&mut self) -> bool {
        unsafe { ps_close() }
    }
    fn finish_upload(&mut self, part: &str, path: &str) -> bool {
        unsafe { ps_finish_upload(part.as_ptr(), part.len(), path.as_ptr(), path.len()) }
    }
}

/// Starts the server on port 80. Null if the port is not free.
#[unsafe(no_mangle)]
pub extern "C" fn ps_server_start() -> *mut Server {
    Server::bind("0.0.0.0:80").map_or(std::ptr::null_mut(), |server| Box::into_raw(Box::new(server)))
}

/// # Safety
/// `server` comes from [`ps_server_start`] and is not stopped yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_server_poll(server: *mut Server) -> bool {
    unsafe { &mut *server }.poll(&mut Device)
}

/// # Safety
/// As for [`ps_server_poll`]. The server must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_server_stop(server: *mut Server) {
    drop(unsafe { Box::from_raw(server) });
}
