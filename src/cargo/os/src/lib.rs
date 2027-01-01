//! Connects the launcher, the apps and the web server to CrossPoint, through the C++ in `bridge`. They only know traits
//! and run on a computer as well; what implements these for the device is here.

#[cfg(target_os = "espidf")]
mod device;
