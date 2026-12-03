#![deny(missing_docs)]

//! Read a visitor from request headers.
//!
//! Country comes from Cloudflare's `CF-IPCountry` header. This crate does not
//! geocode an IP address and it does not open a socket.

mod error;
mod parse;

pub use error::Error;
pub use parse::{Browser, Client, Device, Headers, LanguageMap, Screen, Visitor, negotiate};

#[cfg(test)]
mod tests;
