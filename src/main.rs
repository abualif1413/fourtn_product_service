pub mod handlers;
pub mod factories;
pub mod repositories;
pub mod models;
pub mod state;


use axum::{
    Router, routing::{delete, get, post, put},
};

use crate::{handlers::{goods_handlers::{add_goods, edit_goods, get_goods, remove_goods}, misc_handlers::health_check}, state::app_state};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    let app_state = match app_state().await {
        Ok(state) => state,
        Err(err) => panic!("Failed to intialize state: {err}"),
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/goods/{id}", get(get_goods))
        .route("/goods", post(add_goods))
        .route("/goods/{id}", put(edit_goods))
        .route("/goods/{id}", delete(remove_goods))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to open port 3000");

    println!("Server running on http://127.0.0.1:3000");
    match axum::serve(listener, app).await {
        Ok(()) => println!("Server berhenti dengan normal"),
        Err(err) => eprintln!("Server error: {err}"),
    }

    Ok(())
}
