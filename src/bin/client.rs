use clap::{Parser, Subcommand};
use restaurant_app::models::CreateOrdersRequest;

#[derive(Parser)]
#[command(name = "restaurant-client")]
#[command(about = "CLI client for the Restaurant API", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    // Create new order for Table
    CreateOrder {
        #[arg(short, long)]
        table_id: u32,
        #[arg(short, long)]
        items: Vec<String>,
    },
    // all orders for table
    GetTableOrders {
        #[arg(short, long)]
        table_id: u32,
    },
    // Get a specific orde for a table
    GetTableItem {
        #[arg(short, long)]
        table_id: u32,
        #[arg(short = 'o', long)]
        item_id: String,
    },
    // Delete a specific order
    DeleteOrder {
        #[arg(short, long)]
        table_id: u32,
        #[arg(short = 'o', long)]
        item_id: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let client = reqwest::Client::new();
    let base_url = "http://127.0.0.1:8000/tables";

    match &cli.command {
        Commands::CreateOrder { table_id, items } => {
            let payload = CreateOrdersRequest {
                items: items.clone(),
            };
            let res = client
                .post(&format!("{}/{}/items", base_url, table_id))
                .json(&payload)
                .send()
                .await
                .expect("Failed to connect to the server");

            println!("Response: {}", res.text().await.unwrap());
        }
        Commands::GetTableOrders { table_id } => {
            let res = client
                .get(&format!("{}/{}/items", base_url, table_id))
                .send()
                .await
                .expect("Failed to connect to the server.");

            println!("Orders: {}", res.text().await.unwrap());
        }
        Commands::GetTableItem { table_id, item_id } => {
            let res = client
                .get(&format!("{}/{}/items/{}", base_url, table_id, item_id))
                .send()
                .await
                .expect("Failed to connect to the server.");

            if res.status().is_success() {
                println!("Item Details: {}", res.text().await.unwrap());
            } else {
                println!("Item not found. Status: {}", res.status());
            }
        }
        Commands::DeleteOrder { table_id, item_id } => {
            let res = client
                .delete(&format!("{}/{}/items/{}", base_url, table_id, item_id))
                .send()
                .await
                .expect("Failed to connect to the server.");

            if res.status().is_success() {
                println!(
                    "Successfully deleted item {} from table {}",
                    item_id, table_id
                );
            } else {
                println!("Failed to delete item. Status: {}", res.status());
            }
        }
    }
}