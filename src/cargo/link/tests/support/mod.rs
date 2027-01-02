//! What Picco has in its firmware, made for a computer.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use std::{fs, io};

use dimpl::certificate::generate_self_signed_certificate;
use dimpl::{Config, Dtls, DtlsCertificate, Output};
use paperside_link::{Gone, Out, Porter, Store, Tunnel};

/// What it must not forget is in the files of a folder.
pub struct Computer {
    folder: PathBuf,
}

impl Computer {
    pub fn new(folder: &Path) -> io::Result<Self> {
        let computer = Self { folder: folder.into() };
        if !folder.join("certificate").exists() {
            fs::create_dir_all(folder)?;
            let made = generate_self_signed_certificate().map_err(io::Error::other)?;
            fs::write(folder.join("key"), made.private_key)?;
            fs::write(folder.join("certificate"), made.certificate)?;
        }
        Ok(computer)
    }
}

impl Store for Computer {
    fn certificate(&mut self) -> Option<Vec<u8>> {
        fs::read(self.folder.join("certificate")).ok()
    }
    fn read(&mut self, name: &str) -> Vec<u8> {
        fs::read(self.folder.join(name)).unwrap_or_default()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        fs::write(self.folder.join(name), bytes).is_ok()
    }
    fn random(&mut self, bytes: &mut [u8]) {
        let made = generate_self_signed_certificate().unwrap().private_key;
        // The secret number of a key is random, and lies after the 36 bytes that all of them begin with.
        bytes.copy_from_slice(&made[36..36 + bytes.len()]);
    }
}

impl Porter for Computer {
    fn tunnel(&mut self) -> Option<Box<dyn Tunnel>> {
        let (certificate, private_key) = (self.certificate()?, self.read("key"));
        Some(Box::new(Encryption::new(DtlsCertificate { certificate, private_key }, false)))
    }
}

pub struct Encryption {
    dtls: Dtls,
    until: Option<Instant>,
}

impl Encryption {
    /// With `active` it is the side of the phone.
    pub fn new(certificate: DtlsCertificate, active: bool) -> Self {
        let config = Config::builder().use_server_cookie(false).build().unwrap();
        let mut dtls = Dtls::new_12(Arc::new(config), certificate, Instant::now());
        dtls.set_active(active);
        Self { dtls, until: None }
    }

    fn pass(&mut self, send: Out, hear: Out) -> Result<(), Gone> {
        let mut buffer = [0; 2048];
        loop {
            match self.dtls.poll_output(&mut buffer) {
                Output::Packet(packet) => send(packet),
                Output::ApplicationData(data) => hear(data),
                Output::Timeout(at) => {
                    self.until = Some(at);
                    return Ok(());
                }
                Output::CloseNotify | Output::BufferTooSmall { .. } => return Err(Gone),
                _ => {}
            }
        }
    }
}

impl Tunnel for Encryption {
    fn take(&mut self, packet: Option<&[u8]>, now: Instant, send: Out, hear: Out) -> Result<(), Gone> {
        if self.until.is_none_or(|until| until <= now) {
            self.dtls.handle_timeout(now).map_err(|_| Gone)?;
        } else if packet.is_none() {
            return Ok(());
        }
        if let Some(packet) = packet {
            self.dtls.handle_packet(packet).map_err(|_| Gone)?;
        }
        self.pass(send, hear)
    }
    fn write(&mut self, data: &[u8], send: Out) -> Result<(), Gone> {
        self.dtls.send_application_data(data).map_err(|_| Gone)?;
        self.pass(send, &mut |_| {})
    }
}
