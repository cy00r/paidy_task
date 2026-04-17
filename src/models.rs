use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

//single food item ordered by a table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub id: String,
    pub name: String,
    pub prep_time_minutes: u32,
}

// Incoming Payload from the client to add items.
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateOrdersRequest {
    pub items: Vec<String>,
}

// The core application state. Arc provides thread-safe reference counting.
// RwLock allows concurrent reads (queries) but exclusive writes (add/remove).
pub type AppState = Arc<RwLock<HashMap<u32, Vec<OrderItem>>>>;