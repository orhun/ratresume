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
pub const TOKEN_ENV: &str = "OSC7577_TOKEN";

/// Remove the OSC 7577 token from a child process's environment.
///
/// Programs that report a resume command should prevent children from
/// inheriting the token, so a child cannot replace the parent's record. This
/// only changes the supplied command; it does not mutate this process's global
/// environment.
pub fn remove_token_from_child(command: &mut std::process::Command) -> &mut std::process::Command {
    command.env_remove(TOKEN_ENV)
}
