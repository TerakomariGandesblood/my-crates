use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

use anyhow::Result;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use init_tracing_rs::LogOptions;
use mimalloc::MiMalloc;
use mini_file_server::Config;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load_config("config.toml")?;

    let options = LogOptions::builder()
        .rust_log(config.server.rust_log.clone())
        .file_layer(true)
        .max_log_files(180)
        .log_directory(PathBuf::from("logs"));

    let options = if let Some(trace_endpoint) = &config.server.trace_endpoint {
        options.trace_endpoint(trace_endpoint.clone()).build()
    } else {
        options.build()
    };

    let _guard = init_tracing_rs::init_log(options)?;

    let router = mini_file_server::router(&config)?;
    let addr = SocketAddr::new(IpAddr::V4(config.server.host), config.server.port);
    let https_config =
        RustlsConfig::from_pem_file(&config.https.cert_path, &config.https.key_path).await?;

    let server_handle = Handle::new();
    tokio::spawn(mini_file_server::shutdown_signal(server_handle.clone()));

    tracing::info!(
        "Web Server is available at https://localhost:{}/ (bind address {})",
        config.server.port,
        config.server.host
    );

    axum_server::bind_rustls(addr, https_config)
        .handle(server_handle)
        .serve(router.into_make_service_with_connect_info::<SocketAddr>())
        .await?;

    Ok(())
}
