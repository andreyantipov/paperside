//! HTTPS for `localhost`, with a new certificate each time.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use paperside_webserver::{Session, State};
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::PrivateKeyDer;
use rustls::{ServerConfig, ServerConnection};

/// The other one takes a minute to compile, for ciphers that Picco does not have either.
#[expect(deprecated)]
pub fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

pub struct Encryption {
    pub certificate: Vec<u8>,
    config: Arc<ServerConfig>,
}

impl Encryption {
    pub fn new() -> Self {
        let mut authority = CertificateParams::default();
        authority.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        authority.distinguished_name.push(DnType::CommonName, "Paperside on this computer");
        let key = KeyPair::generate().unwrap();
        let certificate = authority.self_signed(&key).unwrap().der().to_vec();
        let issuer = Issuer::new(authority, key);
        let key = KeyPair::generate().unwrap();
        let own = CertificateParams::new(["localhost".into()]).unwrap().signed_by(&key, &issuer).unwrap();
        let key = PrivateKeyDer::Pkcs8(key.serialize_der().into());
        let config = ServerConfig::builder_with_provider(provider());
        let config = config.with_safe_default_protocol_versions().unwrap().with_no_client_auth();
        let config = config.with_single_cert(vec![own.der().clone()], key);
        Self { certificate, config: Arc::new(config.unwrap()) }
    }

    pub fn open(&self, socket: TcpStream) -> Option<Box<dyn Session>> {
        Some(Box::new(Encrypted { tls: ServerConnection::new(self.config.clone()).ok()?, socket }))
    }
}

struct Encrypted {
    tls: ServerConnection,
    socket: TcpStream,
}

impl Encrypted {
    fn flush_tls(&mut self) -> io::Result<()> {
        while self.tls.wants_write() {
            self.tls.write_tls(&mut self.socket)?;
        }
        Ok(())
    }

    fn receive(&mut self) -> io::Result<usize> {
        let count = self.tls.read_tls(&mut self.socket)?;
        self.tls.process_new_packets().map_err(io::Error::other)?;
        self.flush_tls()?;
        Ok(count)
    }
}

impl Read for Encrypted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            match self.tls.reader().read(buffer) {
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => self.receive()?,
                result => return result,
            };
        }
    }
}

impl Write for Encrypted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.flush_tls()?;
        self.tls.writer().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flush_tls()
    }
}

impl Session for Encrypted {
    fn socket(&self) -> &TcpStream {
        &self.socket
    }
    fn state(&mut self) -> io::Result<State> {
        loop {
            let waiting = self.tls.process_new_packets().map_err(io::Error::other)?.plaintext_bytes_to_read();
            if waiting > 0 {
                return Ok(State::Talking);
            }
            match self.receive() {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(if self.tls.is_handshaking() { State::Greeting } else { State::Silent });
                }
                Err(error) => return Err(error),
            }
        }
    }
    fn is_encrypted(&self) -> bool {
        true
    }
    fn end(&mut self) {
        self.tls.send_close_notify();
        while self.tls.wants_write() && self.tls.write_tls(&mut self.socket).is_ok() {}
        let _ = self.socket.shutdown(std::net::Shutdown::Write);
    }
}
