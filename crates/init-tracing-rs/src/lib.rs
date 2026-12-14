//! Initialize a process-wide [`tracing`] subscriber with configurable log
//! output and optional OpenTelemetry export.
//!
//! Configure the desired outputs with [`LogOptions`], then keep the returned
//! [`LogGuard`] alive for as long as the application needs to emit logs.

mod error;
mod options;

use std::{env, fs, io};

use jiff::{Timestamp, ZonedDateTime};
#[cfg(feature = "opentelemetry")]
use opentelemetry_sdk::Resource;
#[cfg(feature = "opentelemetry")]
use opentelemetry_sdk::trace::SdkTracerProvider;
use supports_color::Stream;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::time::FormatTime;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};
#[cfg(feature = "opentelemetry")]
pub use url::Url;

pub use crate::error::Error;
pub use crate::options::{LogOptions, Verbosity};

/// Installs the global tracing subscriber using the supplied options.
///
/// The log filter is read from the `RUST_LOG` environment variable when it is
/// set; otherwise, [`LogOptions::rust_log`] or [`LogOptions::verbose`] is used.
/// Depending on the options and enabled features, logs are written to stderr,
/// to daily-rotated JSON files, and/or exported to an OpenTelemetry collector.
///
/// Keep the returned guard alive so that buffered log output can be flushed
/// when the application shuts down.
///
/// # Errors
///
/// Returns an error if the log directory or file appender cannot be created,
/// or if OpenTelemetry initialization fails.
pub fn init_log(options: LogOptions) -> Result<LogGuard, Error> {
    let filter_layer = EnvFilter::try_from_default_env().unwrap_or(
        options
            .rust_log
            .unwrap_or(options.verbose.filter().to_string())
            .into(),
    );

    let (stderr_layer, stderr_guard) = if options.stderr_layer {
        let (stderr_writer, stderr_guard) = tracing_appender::non_blocking(io::stderr());
        let stderr_layer = fmt::Layer::new()
            .with_writer(stderr_writer)
            .with_timer(JiffTimer::new(options.zoned_date_time))
            .with_ansi(supports_color::on(Stream::Stderr).is_some());

        (Some(stderr_layer), Some(stderr_guard))
    } else {
        (None, None)
    };

    let (file_layer, file_guard) = if options.file_layer {
        if !options.log_directory.try_exists()? {
            fs::create_dir_all(&options.log_directory)?;
        }

        let file_appender = RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix(service_name()?)
            .filename_suffix("log")
            .max_log_files(options.max_log_files)
            .build(&options.log_directory)?;

        let (file_writer, file_guard) = tracing_appender::non_blocking(file_appender);
        let file_layer = fmt::Layer::new()
            .json()
            .with_writer(file_writer)
            .with_timer(JiffTimer::new(options.zoned_date_time))
            .with_ansi(false);

        (Some(file_layer), Some(file_guard))
    } else {
        (None, None)
    };

    #[cfg(feature = "opentelemetry")]
    {
        use opentelemetry::trace::TracerProvider;
        use tracing_opentelemetry::OpenTelemetryLayer;

        let (open_telemetry_layer, tracer_provider) =
            if let Some(trace_endpoint) = options.trace_endpoint {
                let tracer_provider = init_tracer_provider(&trace_endpoint)?;
                let open_telemetry_layer =
                    OpenTelemetryLayer::new(tracer_provider.tracer("tracing-otel-subscriber"));

                (Some(open_telemetry_layer), Some(tracer_provider))
            } else {
                (None, None)
            };

        tracing_subscriber::registry()
            .with(filter_layer)
            .with(stderr_layer)
            .with(file_layer)
            .with(open_telemetry_layer)
            .init();

        Ok(LogGuard {
            _stderr_guard: stderr_guard,
            _file_guard: file_guard,
            tracer_provider,
        })
    }

    #[cfg(not(feature = "opentelemetry"))]
    {
        tracing_subscriber::registry()
            .with(filter_layer)
            .with(stderr_layer)
            .with(file_layer)
            .init();

        Ok(LogGuard {
            _stderr_guard: stderr_guard,
            _file_guard: file_guard,
        })
    }
}

/// Keeps asynchronous log writers and the optional tracer provider alive.
///
/// Retain this value for the lifetime of the logging system. Dropping it
/// flushes the buffered log writers and shuts down the OpenTelemetry provider
/// when that feature is enabled.
#[must_use]
pub struct LogGuard {
    _stderr_guard: Option<WorkerGuard>,
    _file_guard: Option<WorkerGuard>,

    #[cfg(feature = "opentelemetry")]
    tracer_provider: Option<SdkTracerProvider>,
}

#[cfg(feature = "opentelemetry")]
impl Drop for LogGuard {
    fn drop(&mut self) {
        if let Some(tracer_provider) = self.tracer_provider.take()
            && let Err(err) = tracer_provider.shutdown()
        {
            tracing::error!(%err)
        }
    }
}

fn service_name() -> Result<String, Error> {
    let service_name = env::current_exe()?
        .file_stem()
        .unwrap()
        .to_str()
        .expect("the file name is not in valid UTF-8")
        .to_string();

    Ok(service_name)
}

struct JiffTimer {
    zoned_date_time: bool,
}

impl JiffTimer {
    fn new(zoned_date_time: bool) -> Self {
        Self { zoned_date_time }
    }
}

impl FormatTime for JiffTimer {
    fn format_time(&self, w: &mut Writer<'_>) -> std::fmt::Result {
        if self.zoned_date_time {
            write!(w, "{}", ZonedDateTime::now())
        } else {
            write!(w, "{}", Timestamp::now())
        }
    }
}

#[cfg(feature = "opentelemetry")]
fn init_tracer_provider(endpoint: &Url) -> Result<SdkTracerProvider, Error> {
    use opentelemetry_otlp::{
        OTEL_EXPORTER_OTLP_TIMEOUT_DEFAULT, Protocol, SpanExporter, WithExportConfig,
    };
    use opentelemetry_sdk::trace::{RandomIdGenerator, Sampler, SdkTracerProvider};

    let exporter = SpanExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint.to_string())
        .with_protocol(Protocol::Grpc)
        .with_timeout(OTEL_EXPORTER_OTLP_TIMEOUT_DEFAULT)
        .build()?;

    Ok(SdkTracerProvider::builder()
        .with_sampler(Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
            1.0,
        ))))
        .with_id_generator(RandomIdGenerator::default())
        .with_resource(resource()?)
        .with_batch_exporter(exporter)
        .build())
}

#[cfg(feature = "opentelemetry")]
fn resource() -> Result<Resource, Error> {
    use opentelemetry::KeyValue;
    use opentelemetry_sdk::Resource;
    use opentelemetry_semantic_conventions::SCHEMA_URL;
    use opentelemetry_semantic_conventions::attribute::SERVICE_VERSION;

    Ok(Resource::builder()
        .with_service_name(service_name()?)
        .with_schema_url(
            [KeyValue::new(SERVICE_VERSION, env!("CARGO_PKG_VERSION"))],
            SCHEMA_URL,
        )
        .build())
}
