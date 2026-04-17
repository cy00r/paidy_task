use axum::{
    routing::{get, post},
    Router,
};
use restaurant_app::{handlers, init_tracing, models::AppState};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

#[tokio::main]
async fn main() {
    //Initialzie Tracing
    init_tracing();

    let shared_state: AppState = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route(
            "/tables/:table_id/items",
            post(handlers::add_items).get(handlers::get_table_items),
        )
        .route(
            "/tables/:table_id/items/:item_id",
            get(handlers::get_specific_item).delete(handlers::remove_item),
        )
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    
    tracing::info!("Server running on http://0.0.0.0:8000");

    axum::serve(listener, app).await.unwrap();
}