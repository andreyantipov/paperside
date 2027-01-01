//! What an iPhone installs once: the certificate of this reader and, if the phone may know it, its network. iOS joins a
//! network from a profile by itself whenever it is there, so nobody has to scan a code again.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// The network that the reader opens itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnNetwork {
    pub name: String,
    pub password: String,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The same for the same certificate, so a newer profile takes the place of the old one.
fn id(certificate: &[u8], part: u8) -> String {
    let mut bytes = [0; 16];
    // Its end is the signature, which no other certificate has.
    for (byte, of) in bytes.iter_mut().rev().zip(certificate.iter().rev()) {
        *byte = *of;
    }
    bytes[0] ^= part;
    // As the identifiers that are made by a rule of one's own.
    bytes[6] = bytes[6] & 0x0F | 0x80;
    bytes[8] = bytes[8] & 0x3F | 0x80;
    let hex = bytes.map(|byte| format!("{byte:02X}")).concat();
    [&hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]].join("-")
}

/// The lines that every part has.
fn head(kind: &str, name: &str, id: &str) -> String {
    format!(
        "<key>PayloadType</key><string>{kind}</string>\n\
         <key>PayloadVersion</key><integer>1</integer>\n\
         <key>PayloadIdentifier</key><string>local.paperside.{id}</string>\n\
         <key>PayloadUUID</key><string>{id}</string>\n\
         <key>PayloadDisplayName</key><string>{}</string>\n",
        escape(name)
    )
}

pub fn profile(certificate: &[u8], network: Option<&OwnNetwork>) -> String {
    let mut parts = format!(
        "<dict>\n{}<key>PayloadContent</key><data>{}</data>\n</dict>\n",
        head("com.apple.security.root", "Certificate of Picco", &id(certificate, 1)),
        STANDARD.encode(certificate)
    );
    if let Some(OwnNetwork { name, password }) = network {
        // It has no internet, and iOS need not ask for it.
        parts += &format!(
            "<dict>\n{}<key>SSID_STR</key><string>{}</string>\n\
             <key>HIDDEN_NETWORK</key><false/>\n\
             <key>AutoJoin</key><true/>\n\
             <key>CaptiveBypass</key><true/>\n\
             <key>EncryptionType</key><string>WPA2</string>\n\
             <key>Password</key><string>{}</string>\n</dict>\n",
            head("com.apple.wifi.managed", "Network of Picco", &id(certificate, 2)),
            escape(name),
            escape(password)
        );
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n{}<key>PayloadDescription</key>\
         <string>Lets this iPhone find your Picco and talk to it in private.</string>\n\
         <key>PayloadContent</key>\n<array>\n{parts}</array>\n</dict>\n</plist>\n",
        head("Configuration", "Paperside", &id(certificate, 0))
    )
}
