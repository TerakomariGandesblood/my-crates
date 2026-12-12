use thiserror::Error;

/// Errors that can occur while launching or collecting the result of a script.
#[derive(Debug, Error)]
pub enum Error {
    /// The script did not finish before its configured timeout.
    #[error("script execution timed out")]
    Elapsed(#[from] tokio::time::error::Elapsed),
    /// An I/O error occurred while preparing or launching the script.
    #[error("IO error")]
    Io(#[from] std::io::Error),
    /// Decoding output with the requested character encoding failed.
    #[error("text decoding error")]
    Decoding,
    /// No supported shell executable is available on the system.
    #[error("shell not found")]
    ShellNotFound,
}
