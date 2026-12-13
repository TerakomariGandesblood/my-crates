use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use blog_server::Config;
use init_tracing_rs::LogOptions;
use mimalloc::MiMalloc;
use tokio::fs;
use tokio_util::sync::CancellationToken;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load_config("config.toml")?;

    let options = LogOptions::builder()
        .rust_log(config.server.rust_log.clone())
        .file_layer(true)
        .max_log_files(7)
        .log_directory(PathBuf::from("logs"));

    let options = if let Some(trace_endpoint) = &config.server.trace_endpoint {
        options.trace_endpoint(trace_endpoint.clone()).build()
    } else {
        options.build()
    };

    let _guard = init_tracing_rs::init_log(options)?;

    blog_server::check_cmd()?;

    init_website(&config).await?;

    let router = blog_server::router(config.build_dst()?, &config.server.url)?;
    let addr = SocketAddr::new(IpAddr::V4(config.server.host), config.server.port);
    let https_config =
        RustlsConfig::from_pem_file(&config.https.cert_path, &config.https.key_path).await?;

    let server_handle = Handle::new();
    tokio::spawn(blog_server::shutdown_signal(server_handle.clone()));

    tracing::info!(
        "Web Server is available at https://localhost:{}/ (bind address {})",
        config.server.port,
        config.server.host
    );

    let token = CancellationToken::new();
    let cloned_token = token.clone();
    let handle = tokio::spawn(async move {
        cloned_token
            .run_until_cancelled(async move {
                loop {
                    tokio::time::sleep(Duration::from_secs(60)).await;

                    if let Err(error) = try_update_website(&config).await {
                        tracing::error!("try update website failed: {error}");
                    }
                }
            })
            .await
    });

    axum_server::bind_rustls(addr, https_config)
        .handle(server_handle)
        .serve(router.into_make_service_with_connect_info::<SocketAddr>())
        .await?;

    token.cancel();
    handle.await?;

    Ok(())
}

async fn init_website(config: &Config) -> Result<()> {
    if config.repo_dst()?.is_dir() {
        tracing::warn!(
            "This repository directory exists and will be deleted: `{}`",
            config.repo_dst()?.display()
        );
        fs::remove_dir_all(config.repo_dst()?).await?;
    }

    tracing::info!("Repo clone into `{}`", config.repo_dst()?.display());
    blog_server::clone(config).await?;

    tracing::info!("Hugo build into `{}`", config.build_dst()?.display());
    blog_server::hugo_build(config).await?;

    if config.algolia_records_file()?.is_file() {
        tracing::info!(
            "Begin uploading Algolia records: `{}`",
            config.algolia_records_file()?.display()
        );
        blog_server::upload_algolia_records(config).await?;
    } else {
        tracing::warn!(
            "Cannot find Algolia records file: `{}`",
            config.algolia_records_file()?.display()
        );
    }

    Ok(())
}

async fn try_update_website(config: &Config) -> Result<()> {
    if blog_server::has_remote_update(config).await? {
        tracing::info!("The website has been updated and will be rebuilt");

        blog_server::pull(config).await?;
        blog_server::hugo_build(config).await?;
        if config.algolia_records_file()?.is_file() {
            blog_server::upload_algolia_records(config).await?;
        }

        tracing::info!("Website update completed");
    }

    Ok(())
}
