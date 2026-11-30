#![doc = include_str!("../README.md")]
#![deny(clippy::unwrap_used)]
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod error;
mod protocol;
mod reporter;

pub use error::Error;
pub use reporter::Reporter;

/// Environment variable set by a terminal that supports OSC 7577.
///
/// See [the protocol](https://www.superlogical.com/rex/docs/build/program-resume).
pub const TOKEN_ENV: &str = "OSC7577_TOKEN";
