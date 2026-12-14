use thiserror::Error;

/// Errors that can occur while initializing tracing and log outputs.
#[derive(Debug, Error)]
pub enum Error {
    /// An operating-system I/O operation failed.
    #[error("IO error")]
    Io(#[from] std::io::Error),

    /// The OpenTelemetry exporter could not be built.
    #[cfg(feature = "opentelemetry")]
    #[error("error that can occur while building an exporter")]
    OpentelemetryExporterBuild(#[from] opentelemetry_otlp::ExporterBuildError),

    /// The daily-rotating tracing appender could not be initialized.
    #[error("tracing appender cannot be initialized")]
    TracingAppenderRollingInitError(#[from] tracing_appender::rolling::InitError),
}
