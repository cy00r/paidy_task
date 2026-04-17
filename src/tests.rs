use axum::{
    body::Body,
    http::{self, Request, StatusCode},
    routing::{get, post},
    Router,
};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};
use tower::ServiceExt;

use crate::{
    handlers,
    models::{AppState, CreateOrdersRequest, OrderItem},
};

//spin up isolated app state for each test
fn app_for_test() -> (Router, AppState) {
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
        .with_state(shared_state.clone());
    (app, shared_state)
}

#[tokio::test]
async fn test_add_and_get_all_items() {
    let (app, _state) = app_for_test();

    // Post Request
    let payload = CreateOrdersRequest {
        items: vec!["Burger".to_string()],
    };
    let request = Request::builder()
        .method(http::Method::POST)
        .uri("/tables/1/items")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&payload).unwrap()))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    // Get AlL
    let request_get = Request::builder()
        .method(http::Method::GET)
        .uri("/tables/1/items")
        .body(Body::empty())
        .unwrap();

    let response_get = app.oneshot(request_get).await.unwrap();
    assert_eq!(response_get.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_specific_item() {
    let (app, state) = app_for_test();
    let item_id = "test-uuid-999".to_string();

    //Seeeding
    state.write().unwrap().insert(
        2,
        vec![OrderItem {
            id: item_id.clone(),
            name: "Pizza".to_string(),
            prep_time_minutes: 12,
        }],
    );

    let uri = format!("/tables/2/items/{}", item_id);
    let request = Request::builder()
        .method(http::Method::GET)
        .uri(&uri)
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_delete_item_and_not_found() {
    let (app, state) = app_for_test();
    let item_id = "test-uuid-123".to_string();

    // Seeding
    state.write().unwrap().insert(
        5,
        vec![OrderItem {
            id: item_id.clone(),
            name: "Pasta".to_string(),
            prep_time_minutes: 10,
        }],
    );

    let uri = format!("/tables/5/items/{}", item_id);
    
    //Successful delete
    let request1 = Request::builder()
        .method(http::Method::DELETE)
        .uri(&uri)
        .body(Body::empty())
        .unwrap();
    let response1 = app.clone().oneshot(request1).await.unwrap();
    assert_eq!(response1.status(), StatusCode::NO_CONTENT);

    // Verify Removed
    assert!(state.read().unwrap().get(&5).unwrap().is_empty());

    // Delete again should give 404 Error
    let request2 = Request::builder()
        .method(http::Method::DELETE)
        .uri(&uri)
        .body(Body::empty())
        .unwrap();
    let response2 = app.oneshot(request2).await.unwrap();
    assert_eq!(response2.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_concurrent_requests() {
    let (app, state) = app_for_test();
    let mut tasks = vec![];

    // Spawn 15 simultaneous requests (exceeding the requirement of 10)
    for i in 0..15 {
        let app_clone = app.clone();
        let task = tokio::spawn(async move {
            let payload = CreateOrdersRequest {
                items: vec![format!("Item {}", i)],
            };
            let request = Request::builder()
                .method(http::Method::POST)
                .uri("/tables/100/items")
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_string(&payload).unwrap()))
                .unwrap();

            let response = app_clone.oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::CREATED);
        });
        tasks.push(task);
    }

    // Wait for all 15 concurrent threads to finish
    futures::future::join_all(tasks).await;

    // Verify that the table state correctly holds exactly 15 items 
    // without any race conditions or dropped data.
    let store = state.read().unwrap();
    let items = store.get(&100).unwrap();
    assert_eq!(items.len(), 15);
}