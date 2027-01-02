use std::ffi::c_void;
use std::net::{Ipv4Addr, TcpStream};
use std::slice;

use paperside_runtime::manifest::Manifest;
use paperside_webserver::{
    APPS, Catalog, Entry, Hold, Host, Installed, Network, NewValue, OwnNetwork, Server, Session, Setting, Value,
};

use super::encryption::Encrypted;
use super::{Out, Text, apps, clock, collect, string, text, words};

type Each =
    extern "C" fn(context: *mut c_void, name: *const u8, length: usize, size: u64, folder: bool, hidden: bool) -> bool;
type EachSetting = extern "C" fn(context: *mut c_void, handle: *const c_void, setting: *const RawSetting);
type EachNetwork = extern "C" fn(context: *mut c_void, ssid: *const u8, length: usize, has_password: bool);
type EachCatalog = extern "C" fn(context: *mut c_void, catalog: *const RawCatalog);

/// `PsSetting` of the bridge.
#[repr(C)]
struct RawSetting {
    key: Text,
    name: Text,
    category: Text,
    text: Text,
    options: *const Text,
    option_count: usize,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
    most: i32,
    kind: u8,
    locked: bool,
}

/// `PsCatalog` of the bridge.
#[repr(C)]
struct RawCatalog {
    name: Text,
    url: Text,
    username: Text,
    password: Text,
}

unsafe extern "C" {
    fn ps_tick() -> bool;
    fn ps_question(address: u32);
    fn ps_hold(path: *const u8, length: usize) -> u8;
    fn ps_release();
    fn ps_secure_address(out: Out, context: *mut c_void) -> bool;
    fn ps_certificate(out: Out, context: *mut c_void) -> bool;
    fn ps_is_in_own_network(address: u32) -> bool;
    fn ps_version(out: Out, context: *mut c_void);
    fn ps_battery() -> u8;
    fn ps_network(out: Out, context: *mut c_void);
    fn ps_network_password(out: Out, context: *mut c_void);
    fn ps_receiving(comes: bool);
    fn ps_install(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_apps_changed();
    fn ps_texts_changed();
    fn ps_reading(out: Out, context: *mut c_void);
    fn ps_settings(each: EachSetting, context: *mut c_void);
    fn ps_set_setting(handle: *const c_void, number: i32, text: *const u8, length: usize);
    fn ps_save_settings();
    fn ps_networks(each: EachNetwork, context: *mut c_void);
    fn ps_add_network(ssid: *const u8, ssid_length: usize, password: *const u8, length: usize) -> bool;
    fn ps_remove_network(index: usize) -> bool;
    fn ps_catalogs(each: EachCatalog, context: *mut c_void);
    fn ps_add_catalog(catalog: *const RawCatalog) -> bool;
    fn ps_remove_catalog(index: usize) -> bool;
    fn ps_is_protected(path: *const u8, length: usize) -> bool;
    fn ps_find(path: *const u8, length: usize, each: Each, context: *mut c_void) -> bool;
    fn ps_list(path: *const u8, length: usize, each: Each, context: *mut c_void) -> bool;
    fn ps_create_folder(path: *const u8, length: usize) -> bool;
    fn ps_rename(from: *const u8, from_length: usize, to: *const u8, to_length: usize) -> bool;
    fn ps_remove_folder(path: *const u8, length: usize) -> bool;
    fn ps_replace_file(part: *const u8, part_length: usize, path: *const u8, length: usize) -> bool;
    /// `mode` is 0 to read, 1 to write at the end and 2 to write anew.
    fn ps_open(path: *const u8, length: usize, mode: u8) -> bool;
    fn ps_seek(to: u64) -> bool;
    fn ps_read(buffer: *mut u8, length: usize) -> i32;
    fn ps_write(bytes: *const u8, length: usize) -> bool;
    fn ps_close() -> bool;
}

extern "C" fn each(
    context: *mut c_void,
    name: *const u8,
    length: usize,
    size: u64,
    folder: bool,
    hidden: bool,
) -> bool {
    // SAFETY: the context is the closure passed with this function, and the name lives for this call.
    unsafe {
        let name = string(name, length);
        (*context.cast::<&mut dyn FnMut(Entry) -> bool>())(Entry { name, size, folder, hidden })
    }
}

extern "C" fn each_setting(context: *mut c_void, handle: *const c_void, setting: *const RawSetting) {
    // SAFETY: the context is the closure passed with this function; the setting and its handle live for this call.
    unsafe {
        let raw = &*setting;
        let options = if raw.option_count == 0 { &[] } else { slice::from_raw_parts(raw.options, raw.option_count) };
        let (value, min, max, step) = (raw.value, raw.min, raw.max, raw.step);
        let setting = Setting {
            key: raw.key.read(),
            name: raw.name.read(),
            category: raw.category.read(),
            locked: raw.locked,
            value: match raw.kind {
                0 => Value::Toggle(value),
                1 => Value::Choice { value, options: options.iter().map(|option| option.read()).collect() },
                2 => Value::Number { value, min, max, step },
                _ => Value::Text { value: raw.text.read(), most: usize::try_from(raw.most).ok() },
            },
        };
        match (*context.cast::<&mut dyn FnMut(Setting) -> Option<NewValue>>())(setting) {
            Some(NewValue::Number(number)) => ps_set_setting(handle, number, std::ptr::null(), 0),
            Some(NewValue::Text(text)) => ps_set_setting(handle, 0, text.as_ptr(), text.len()),
            None => {}
        }
    }
}

extern "C" fn each_network(context: *mut c_void, ssid: *const u8, length: usize, has_password: bool) {
    // SAFETY: the context is the list passed with this function, and the name lives for this call.
    unsafe { (*context.cast::<Vec<Network>>()).push(Network { ssid: string(ssid, length), has_password }) }
}

extern "C" fn each_catalog(context: *mut c_void, catalog: *const RawCatalog) {
    // SAFETY: the context is the list passed with this function, and the catalog lives for this call.
    unsafe {
        let RawCatalog { name, url, username, password } = &*catalog;
        (*context.cast::<Vec<Catalog>>()).push(Catalog {
            name: name.read(),
            url: url.read(),
            username: username.read(),
            password: password.read(),
        });
    }
}

pub(super) struct Device;

// SAFETY of every call below: pointers come from live slices and are used only during the call.
impl Host for Device {
    fn tick(&mut self) -> bool {
        unsafe { ps_tick() }
    }
    fn question(&mut self, from: Ipv4Addr) {
        unsafe { ps_question(u32::from_le_bytes(from.octets())) }
    }
    fn hold(&mut self, path: Option<&str>) -> Hold {
        let path = path.unwrap_or_default();
        match unsafe { ps_hold(path.as_ptr(), path.len()) } {
            0 => Hold::Held,
            1 => Hold::Open,
            _ => Hold::Busy,
        }
    }
    fn release(&mut self) {
        unsafe { ps_release() }
    }
    fn secure_address(&mut self) -> Option<String> {
        let (known, address) = text(|out, context| unsafe { ps_secure_address(out, context) });
        known.then_some(address)
    }
    fn certificate(&mut self) -> Option<Vec<u8>> {
        let (made, certificate) = collect(|out, context| unsafe { ps_certificate(out, context) });
        made.then_some(certificate)
    }
    fn own_network(&mut self, phone: Ipv4Addr) -> Option<OwnNetwork> {
        if !unsafe { ps_is_in_own_network(u32::from_le_bytes(phone.octets())) } {
            return None;
        }
        Some(OwnNetwork { name: words(ps_network), password: words(ps_network_password) })
    }
    fn encrypt(&mut self, stream: TcpStream) -> Option<Box<dyn Session>> {
        Encrypted::open(stream).map(|session| Box::new(session) as Box<dyn Session>)
    }
    fn version(&mut self) -> String {
        words(ps_version)
    }
    fn set_clock(&mut self, seconds: i64, offset: i32, later: i32) {
        clock::set(seconds, offset, later);
    }
    fn battery(&mut self) -> u8 {
        unsafe { ps_battery() }
    }
    fn network(&mut self) -> String {
        words(ps_network)
    }
    fn receiving(&mut self, comes: bool) {
        unsafe { ps_receiving(comes) }
    }
    fn install(&mut self, firmware: &str) -> Result<(), String> {
        let (path, length) = (firmware.as_ptr(), firmware.len());
        let (installed, problem) = text(|out, context| unsafe { ps_install(path, length, out, context) });
        if installed { Ok(()) } else { Err(problem) }
    }
    fn apps(&mut self) -> Vec<Installed> {
        let installed = |Manifest { id, name, version, icon, has_texts, .. }| Installed {
            id,
            name,
            version,
            icon: icon.rows(),
            has_texts,
        };
        apps::manifests().into_iter().map(installed).collect()
    }
    fn install_app(&mut self, file: &str) -> Result<(), String> {
        let id = apps::id_of(file).ok_or("This is no app for Picco")?;
        let done = self.replace_file(file, &format!("{APPS}/{id}.wasm"));
        if done { Ok(()) } else { Err("The app could not be saved".into()) }
    }
    fn apps_changed(&mut self) {
        apps::forget();
        unsafe { ps_apps_changed() }
    }
    fn text_changed(&mut self, app: &str, name: &str) {
        apps::note_new(app, name);
        unsafe { ps_texts_changed() }
    }
    fn reading(&mut self) -> String {
        let write = |out, context| {
            unsafe { ps_reading(out, context) };
            true
        };
        text(write).1
    }
    fn settings(&mut self, mut visit: &mut dyn FnMut(Setting) -> Option<NewValue>) {
        unsafe { ps_settings(each_setting, (&raw mut visit).cast()) }
    }
    fn save_settings(&mut self) {
        unsafe { ps_save_settings() }
    }
    fn networks(&mut self) -> Vec<Network> {
        let mut networks = Vec::new();
        unsafe { ps_networks(each_network, (&raw mut networks).cast()) };
        networks
    }
    fn add_network(&mut self, ssid: &str, password: &str) -> bool {
        unsafe { ps_add_network(ssid.as_ptr(), ssid.len(), password.as_ptr(), password.len()) }
    }
    fn remove_network(&mut self, index: usize) -> bool {
        unsafe { ps_remove_network(index) }
    }
    fn catalogs(&mut self) -> Vec<Catalog> {
        let mut catalogs = Vec::new();
        unsafe { ps_catalogs(each_catalog, (&raw mut catalogs).cast()) };
        catalogs
    }
    fn add_catalog(&mut self, Catalog { name, url, username, password }: &Catalog) -> bool {
        let [name, url, username, password] = [name, url, username, password].map(|text| text.as_str().into());
        unsafe { ps_add_catalog(&RawCatalog { name, url, username, password }) }
    }
    fn remove_catalog(&mut self, index: usize) -> bool {
        unsafe { ps_remove_catalog(index) }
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
    fn remove_folder(&mut self, path: &str) -> bool {
        unsafe { ps_remove_folder(path.as_ptr(), path.len()) }
    }
    fn replace_file(&mut self, part: &str, path: &str) -> bool {
        unsafe { ps_replace_file(part.as_ptr(), part.len(), path.as_ptr(), path.len()) }
    }
    fn open(&mut self, path: &str, from: u64) -> bool {
        unsafe { ps_open(path.as_ptr(), path.len(), 0) && (from == 0 || ps_seek(from)) }
    }
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize> {
        usize::try_from(unsafe { ps_read(buffer.as_mut_ptr(), buffer.len()) }).ok()
    }
    fn create(&mut self, path: &str, new: bool) -> bool {
        unsafe { ps_open(path.as_ptr(), path.len(), 1 + u8::from(new)) }
    }
    fn write(&mut self, bytes: &[u8]) -> bool {
        unsafe { ps_write(bytes.as_ptr(), bytes.len()) }
    }
    fn close(&mut self) -> bool {
        unsafe { ps_close() }
    }
}

/// Starts the server on the ports of HTTP and HTTPS. Null if one is not free.
#[unsafe(no_mangle)]
pub extern "C" fn ps_server_start() -> *mut Server {
    let start = || {
        let mut server = Server::bind("0.0.0.0:80")?;
        server.bind_secure("0.0.0.0:443")?;
        std::io::Result::Ok(server)
    };
    start().map_or(std::ptr::null_mut(), |server| Box::into_raw(Box::new(server)))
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
