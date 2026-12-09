use std::io;

use university_drones_shop_backend::{app, config::Config, state::AppState};

#[tokio::main]
async fn main() -> io::Result<()> {
    let config = Config::from_env();
    let state = AppState::new(config.clone());

    let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await?;
    let local_addr = listener.local_addr()?;
    println!("running derver on: http://{}", local_addr);

    axum::serve(listener, app(state)).await
}
