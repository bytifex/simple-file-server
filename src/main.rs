use std::{
    net::ToSocketAddrs,
    path::{Path, PathBuf},
};

use axum::Router;
use axum_helpers::app::AxumApp;
use clap::Parser;
use tower_http::services::ServeDir;
use tracing_subscriber::{prelude::__tracing_subscriber_SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command()]
pub struct Cli {
    #[arg(
        short('l'),
        long("listener-address"),
        help("Address where the server accepts the connections (e.g., 127.0.0.1:8080)")
    )]
    listener_address: String,

    #[arg(
        short('f'),
        long("folder"),
        help("Path of the folder that has to be served")
    )]
    folder: PathBuf,
}

#[derive(Default, Clone)]
struct AppState;

fn routes(state: AppState, file_serve_dir: &Path) -> Router {
    Router::new()
        .fallback_service(ServeDir::new(file_serve_dir))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                "app_with_auth=debug,axum_helpers=debug,tower_http=debug".into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = Cli::parse();

    let mut app = AxumApp::new(routes(Default::default(), &cli.folder));
    for addr in cli.listener_address.to_socket_addrs().unwrap() {
        if let Err(e) = app.spawn_server(addr).await {
            log::error!("Could not start server, error = {e:?}");
        }
    }

    app.join().await;
}
