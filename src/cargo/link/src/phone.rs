//! One phone behind the encryption: a data channel of WebRTC, and nothing else of it. No socket in here.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use sctp_proto::{
    Association, AssociationHandle, DatagramEvent, Endpoint, EndpointConfig, Event, Payload,
    PayloadProtocolIdentifier as Kind, ServerConfig, StreamEvent, TransportConfig,
};

use crate::stun;

/// Both sides have agreed on this number, so nobody has to announce the channel.
const CHANNEL: u16 = 0;
/// What waits to be sent at most. More would only take memory.
const ON_THE_WAY: usize = 32 * 1024;
/// A lost packet is sent again after this, in milliseconds. The phone is near, so the answer should have come.
const PATIENCE: u64 = 150;

/// The phone is gone.
#[derive(Debug)]
pub struct Gone;

pub type Out<'a> = &'a mut dyn FnMut(&[u8]);

/// DTLS, of which Picco is the server. The device brings its own.
pub trait Tunnel {
    /// Takes a packet, or only looks at the time. `hear` gets what was in it.
    fn take(&mut self, packet: Option<&[u8]>, now: Instant, send: Out, hear: Out) -> Result<(), Gone>;
    fn write(&mut self, data: &[u8], send: Out) -> Result<(), Gone>;
}

pub enum Message {
    Text(String),
    Bytes(Vec<u8>),
}

pub struct Phone {
    pub at: SocketAddr,
    tunnel: Box<dyn Tunnel>,
    endpoint: Endpoint,
    association: Option<(AssociationHandle, Association)>,
}

impl Phone {
    pub fn new(at: SocketAddr, tunnel: Box<dyn Tunnel>) -> Self {
        let transport = TransportConfig::default()
            .with_rto_initial_ms(2 * PATIENCE)
            .with_rto_min_ms(PATIENCE)
            .with_rto_max_ms(10 * PATIENCE);
        let mut server = ServerConfig::default();
        server.transport = Arc::new(transport);
        let endpoint = Endpoint::new(Arc::new(EndpointConfig::default()), Some(Arc::new(server)));
        Self { at, tunnel, endpoint, association: None }
    }

    pub fn take(&mut self, packet: &[u8], now: Instant, send: Out) -> Result<(), Gone> {
        if stun::is_question(packet) {
            if let Some(answer) = stun::answer(packet, self.at) {
                send(&answer);
            }
            return Ok(());
        }
        let Self { at, tunnel, endpoint, association } = self;
        tunnel.take(Some(packet), now, send, &mut |data| match endpoint.handle(
            now,
            *at,
            None,
            None,
            data.to_vec().into(),
        ) {
            Some((handle, DatagramEvent::NewAssociation(new))) if association.is_none() => {
                *association = Some((handle, new));
            }
            Some((_, DatagramEvent::AssociationEvent(event))) => {
                if let Some((_, association)) = association {
                    association.handle_event(event);
                }
            }
            _ => {}
        })
    }

    /// Sends what waits, and says when to call again at the latest if nothing comes.
    pub fn turn(&mut self, now: Instant, send: Out, hear: &mut dyn FnMut(Message)) -> Result<Option<Instant>, Gone> {
        self.tunnel.take(None, now, send, &mut |_| {})?;
        while let Some(out) = self.endpoint.poll_transmit() {
            encrypt(&mut *self.tunnel, out.payload, send)?;
        }
        let Some((handle, association)) = &mut self.association else { return Ok(None) };
        association.handle_timeout(now);
        while let Some(event) = association.poll_endpoint_event() {
            if let Some(event) = self.endpoint.handle_event(*handle, event) {
                association.handle_event(event);
            }
        }
        while let Some(event) = association.poll() {
            match event {
                Event::Connected => drop(association.open_stream(CHANNEL, Kind::Binary)),
                Event::AssociationLost { .. } => return Err(Gone),
                Event::Stream(StreamEvent::Readable { id: CHANNEL }) => {
                    while let Ok(Some(chunks)) = association.stream(CHANNEL).and_then(|mut stream| stream.read_sctp()) {
                        let mut bytes = vec![0; chunks.len()];
                        chunks.read(&mut bytes).map_err(|_| Gone)?;
                        hear(match chunks.ppi {
                            Kind::String => Message::Text(String::from_utf8_lossy(&bytes).into_owned()),
                            _ => Message::Bytes(bytes),
                        });
                    }
                }
                _ => {}
            }
        }
        while let Some(out) = association.poll_transmit(now) {
            encrypt(&mut *self.tunnel, out.payload, send)?;
        }
        Ok(association.poll_timeout())
    }

    /// Whether there is room for more.
    pub fn is_ready(&mut self) -> bool {
        let stream = self.association.as_mut().and_then(|(_, association)| association.stream(CHANNEL).ok());
        stream.is_some_and(|stream| stream.buffered_amount().is_ok_and(|waiting| waiting < ON_THE_WAY))
    }

    /// It goes out with the next `turn`.
    pub fn say(&mut self, message: &[u8], is_text: bool) -> bool {
        let kind = if is_text { Kind::String } else { Kind::Binary };
        let stream = self.association.as_mut().and_then(|(_, association)| association.stream(CHANNEL).ok());
        stream.is_some_and(|mut stream| stream.write_with_ppi(message, kind).is_ok())
    }
}

fn encrypt(tunnel: &mut dyn Tunnel, payload: Payload, send: Out) -> Result<(), Gone> {
    let Payload::RawEncode(parts) = payload else { return Ok(()) };
    parts.iter().try_for_each(|part| tunnel.write(part, send))
}
