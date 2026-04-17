use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use rand::Rng;
use uuid::Uuid;

use crate::models::{AppState, CreateOrdersRequest, OrderItem};

// POST /tables/:table_id/items
pub async fn add_items(
    Path(table_id): Path<u32>,
    State(state): State<AppState>,
    Json(payload): Json<CreateOrdersRequest>,
) -> impl IntoResponse {
    tracing::info!(table_id = table_id, items_count = payload.items.len(), "Adding new items to table");

    let new_items: Vec<OrderItem> = payload
        .items
        .into_iter()
        .map(|name| OrderItem {
            id: Uuid::new_v4().to_string(),
            name,
            prep_time_minutes: rand::thread_rng().gen_range(5..=15),
        })
        .collect();

    //write lock
    let mut store = state.write().unwrap();

    //updating
    store
        .entry(table_id)
        .or_insert_with(Vec::new)
        .extend(new_items.clone());

    (StatusCode::CREATED, Json(new_items))
}

// GET /tables/:table_id/items
pub async fn get_table_items(
    Path(table_id): Path<u32>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    tracing::debug!(table_id = table_id, "Fetching all items for table");
    
    let store = state.read().unwrap();
    let items = store.get(&table_id).cloned().unwrap_or_default();
    
    (StatusCode::OK, Json(items))
}

// GET /tables/:table_id/items/:item_id
pub async fn get_specific_item(
    Path((table_id, item_id)): Path<(u32, String)>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    tracing::debug!(table_id = table_id, item_id = %item_id, "Fetching specific item for table");

    let store = state.read().unwrap();

    let item = store
        .get(&table_id)
        .and_then(|items| items.iter().find(|i| i.id == item_id))
        .cloned();

    match item {
        Some(found) => (StatusCode::OK, Json(found)).into_response(),
        None => {
            tracing::warn!(table_id = table_id, item_id = %item_id, "Item not found");
            StatusCode::NOT_FOUND.into_response()
        }
    }
}

//DELETE /tables/:table_id/items/:item_id
pub async fn remove_item(
    Path((table_id, item_id)): Path<(u32, String)>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    tracing::info!(table_id = table_id, item_id = %item_id, "Removing item");

    let mut store = state.write().unwrap();

    if let Some(items) = store.get_mut(&table_id) {
        let initial_len = items.len();
        //Filtering
        items.retain(|i| i.id != item_id);

        if items.len() < initial_len {
            return StatusCode::NO_CONTENT;
        }
    }

    tracing::warn!(table_id = table_id, item_id = %item_id, "Could not delete item (maybe not found)");
    StatusCode::NOT_FOUND
}