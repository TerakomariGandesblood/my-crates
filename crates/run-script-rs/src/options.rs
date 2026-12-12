use std::path::PathBuf;
use std::time::Duration;

use bon::Builder;

/// Configuration for [`crate::run_script`].
#[derive(Debug, Builder)]
pub struct RunScriptOptions {
    /// Maximum time to wait for the script to finish.
    pub timeout: Duration,

    /// Directory in which the script is run, or the process's default
    /// directory when `None`.
    pub working_directory: Option<PathBuf>,
}
