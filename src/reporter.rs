use std::{env, io::Write, path::Path};

use crate::{Error, TOKEN_ENV, protocol};

/// Sends resume and clear reports to the terminal that launched this process.
///
/// A reporter captures the terminal token once, so applications can keep one
/// value and use it each time their restorable state changes.
pub struct Reporter {
    token: String,
}

impl Reporter {
    /// Create a reporter if the terminal provided [`TOKEN_ENV`].
    ///
    /// Returns `Ok(None)` when the variable is absent. A present but invalid
    /// token returns an error.
    pub fn from_env() -> Result<Option<Self>, Error> {
        let Some(token) = env::var_os(TOKEN_ENV) else {
            return Ok(None);
        };
        let token = token.to_str().ok_or(Error::InvalidToken)?;
        Self::new(token).map(Some)
    }

    /// Create a reporter with an explicit terminal token.
    pub fn new(token: impl Into<String>) -> Result<Self, Error> {
        let token = token.into();
        protocol::validate_token(&token)?;
        Ok(Self { token })
    }

    /// Report the command that can restore this program.
    ///
    /// `argv[0]` must be a bare executable name or an absolute path. Arguments
    /// are passed as individual values and are never interpreted by a shell.
    /// `cwd`, when supplied, must be an absolute UTF-8 path. On Unix the report
    /// is written to the controlling terminal; on Windows it is written to
    /// standard output.
    pub fn report(&self, argv: &[String], cwd: Option<&Path>) -> Result<(), Error> {
        let mut terminal = terminal_writer()?;
        self.report_to(&mut terminal, argv, cwd)
    }

    /// Clear this process's resume record.
    ///
    /// Call this when the user intentionally exits and no longer wants the
    /// program restored. Do not call it because the terminal is closing or has
    /// been lost.
    pub fn clear(&self) -> Result<(), Error> {
        let mut terminal = terminal_writer()?;
        self.clear_to(&mut terminal)
    }

    /// Write a resume report to a caller-provided writer.
    ///
    /// This is useful when the application manages terminal output itself and
    /// for testing the encoded protocol message.
    pub fn report_to<W: Write>(
        &self,
        writer: &mut W,
        argv: &[String],
        cwd: Option<&Path>,
    ) -> Result<(), Error> {
        protocol::write_report(writer, argv, cwd, &self.token)
    }

    /// Write a clear report to a caller-provided writer.
    pub fn clear_to<W: Write>(&self, writer: &mut W) -> Result<(), Error> {
        protocol::write_clear(writer, &self.token)
    }
}

#[cfg(unix)]
fn terminal_writer() -> Result<Box<dyn Write>, Error> {
    use std::fs::OpenOptions;
    Ok(Box::new(OpenOptions::new().write(true).open("/dev/tty")?))
}

#[cfg(windows)]
fn terminal_writer() -> Result<Box<dyn Write>, Error> {
    Ok(Box::new(std::io::stdout()))
}

#[cfg(not(any(unix, windows)))]
fn terminal_writer() -> Result<Box<dyn Write>, Error> {
    Err(Error::UnsupportedPlatform)
}
