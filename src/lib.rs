pub mod handlers;
pub mod models;

#[cfg(test)]
mod tests;

use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::Layer;

// Initializes the tracing library for structured JSON logging.
pub fn init_tracing() {
    let filter = Targets::new()
        .with_target("axum", Level::INFO)
        .with_target("restaurant_app", Level::DEBUG) 
        .with_default(Level::INFO);
        
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_line_number(true)
                .with_file(true)
                .with_thread_ids(true)
                .json()
                .flatten_event(true)
                .with_filter(filter),
        )
        .init();
}