use std::path::PathBuf;

use bon::Builder;
pub use clap_verbosity_flag::Verbosity;
#[cfg(feature = "opentelemetry")]
use url::Url;

/// Configuration for [`crate::init_log`].
#[derive(Debug, Builder)]
pub struct LogOptions {
    /// Whether to write human-readable logs to stderr.
    #[builder(default = true)]
    pub stderr_layer: bool,

    /// Whether to write JSON logs to daily-rotated files.
    #[builder(default = false)]
    pub file_layer: bool,

    /// Fallback verbosity used when `RUST_LOG` and [`Self::rust_log`] are unset.
    #[builder(default = Verbosity::new(0, 0))]
    pub verbose: Verbosity,

    /// Directory in which log files are created.
    #[builder(default = PathBuf::from("."))]
    pub log_directory: PathBuf,

    /// Maximum number of rotated log files to retain.
    #[builder(default = 0)]
    pub max_log_files: usize,

    /// Whether to use zoned date-times instead of UTC timestamps in log output.
    #[builder(default = false)]
    pub zoned_date_time: bool,

    /// Optional fallback filter directive, for example `"my_crate=debug"`.
    ///
    /// The `RUST_LOG` environment variable takes precedence when present.
    pub rust_log: Option<String>,

    /// Optional OpenTelemetry collector endpoint.
    ///
    /// Used only when the `opentelemetry` feature is enabled.
    #[cfg(feature = "opentelemetry")]
    pub trace_endpoint: Option<Url>,
}
