use std::borrow::Cow;

#[cfg(feature = "encoding_rs")]
use encoding_rs::Encoding;

use crate::error::Error;

/// Captured process output and exit status from a completed script.
#[derive(Debug)]
pub struct Output(std::process::Output);

impl Output {
    /// Wraps a standard-library process output value.
    pub fn new(output: std::process::Output) -> Self {
        Self(output)
    }

    /// Returns whether the process exited successfully.
    pub fn success(&self) -> bool {
        self.0.status.success()
    }

    /// Returns the process exit code, or `None` if it was terminated without
    /// an exit code.
    pub fn status_code(&self) -> Option<i32> {
        self.0.status.code()
    }

    /// Decodes stdout as UTF-8, replacing invalid sequences with the Unicode
    /// replacement character.
    ///
    /// Returns `None` when stdout is empty.
    pub fn stdout_utf8_lossy<'a>(&'a self) -> Option<Cow<'a, str>> {
        Output::from_utf8_lossy(&self.0.stdout)
    }

    /// Decodes stderr as UTF-8, replacing invalid sequences with the Unicode
    /// replacement character.
    ///
    /// Returns `None` when stderr is empty.
    pub fn stderr_utf8_lossy<'a>(&'a self) -> Option<Cow<'a, str>> {
        Output::from_utf8_lossy(&self.0.stderr)
    }

    #[cfg(feature = "encoding_rs")]
    /// Decodes stdout using the specified encoding.
    ///
    /// Returns `Ok(None)` when stdout is empty.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Decoding`] if the output contains invalid byte
    /// sequences for the specified encoding.
    pub fn stdout_with_encoding<'a>(
        &'a self,
        encoding: &'static Encoding,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        Output::from_encoding(&self.0.stdout, encoding)
    }

    #[cfg(feature = "encoding_rs")]
    /// Decodes stderr using the specified encoding.
    ///
    /// Returns `Ok(None)` when stderr is empty.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Decoding`] if the output contains invalid byte
    /// sequences for the specified encoding.
    pub fn stderr_with_encoding<'a>(
        &'a self,
        encoding: &'static Encoding,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        Output::from_encoding(&self.0.stderr, encoding)
    }

    fn from_utf8_lossy<'a>(v: &'a [u8]) -> Option<Cow<'a, str>> {
        let str = String::from_utf8_lossy(v);
        if str.is_empty() { None } else { Some(str) }
    }

    #[cfg(feature = "encoding_rs")]
    fn from_encoding<'a>(
        v: &'a [u8],
        encoding: &'static Encoding,
    ) -> Result<Option<Cow<'a, str>>, Error> {
        let (str, _, had_errors) = encoding.decode(v);

        if had_errors {
            return Err(Error::Decoding);
        }

        if str.is_empty() {
            Ok(None)
        } else {
            Ok(Some(str))
        }
    }
}
