# Restaurant APP

Here is my proposed solution for Paidy's Restaurant APP/API assignment. It includes a REST API server and a CLI client, both built in Rust using `axum` and `tokio`. 

## Cargo version

The Cargo version used while developing and testing this crate was `cargo 1.91.1`.

## Database & Architecture

The assignment guidelines mentioned that relying on third-party databases (like Postgres) or ORMs can hide the exact data manipulation skills you are looking to evaluate. To stick to the rules and show how I handle concurrency in Rust, I decided to build a thread-safe, in-memory data store from scratch instead of using a database.

The core state is built on this type: `Arc<RwLock<HashMap<u32, Vec<OrderItem>>>>`. Here is why I chose this setup:
* **`HashMap`**: It gives us quick, O(1) lookups for any specific table.
* **`RwLock` (Read-Write Lock)**: This is crucial for performance. It allows multiple staff members (clients) to query orders at the exact same time without blocking each other. It only locks the data exclusively when an order is actually being added or removed.
* **`Arc` (Atomic Reference Count)**: This safely shares the state across Tokio's asynchronous worker threads.

### Functional Programming Approach
To keep the code clean and align with the functional programming requirements, I avoided standard procedural `for` loops where possible. For example:
* **Creation:** I used `.into_iter().map(...).collect()` to cleanly transform the incoming strings into fully populated struct objects.
* **Querying:** I bypassed clunky `if/else` checks by chaining `.and_then()` and `.find()` closures to grab specific items.
* **Deletion:** I used `.retain(|i| i.id != item_id)` to filter out deleted items in-place.

## Tests

I included unit tests right in the source code. They verify the internal routing, data correctness, and API endpoints without actually needing to spin up a live network port. By using Axum's `tower::ServiceExt` to send mock HTTP requests, the tests run incredibly fast and are isolated from race conditions.

To run the tests successfully, simply execute:
```bash
cargo test
```

## Server

The server runs by default on port 8000. You can fire it up locally using Cargo:
```bash
cargo run --bin server
```

**Docker Setup:**
If you prefer to run the server in a containerized environment instead of locally, I've included a Docker setup. Just make sure port 8000 is free on your machine.
```bash
docker-compose up --build -d
```

## Client

To make testing easy, the client application is separated into its own binary using the `clap` crate for command-line arguments. You can run it by opening a second terminal and executing: 
```bash
cargo run --bin client <command> <flags>
```

### Client commands

The commands you can execute via the client are as follows:

Creating an order (one or multiple items):
```bash
cargo run --bin client create-order --table-id 50 -i "Steak" -i "Salad"
```
which returns a list of the items created along with their generated UUIDs and prep times, as follows:
```json
[{"id":"uuid-123","name":"Steak","prep_time_minutes":12},{"id":"uuid-456","name":"Salad","prep_time_minutes":5}]
```

Getting the orders in a table:
```bash
cargo run --bin client get-table-orders --table-id 50
```
which returns a list with the information of the orders in that table, as follows
```json
[
    {"id":"uuid-123","name":"Steak","prep_time_minutes":12},
    {"id":"uuid-456","name":"Salad","prep_time_minutes":5}
]
```

Getting the orders in a table, related to a certain item:
```bash
cargo run --bin client get-table-item --table-id 50 --item-id uuid-123
```
which returns the specific order information, as follows:
```json
{"id":"uuid-123","name":"Steak","prep_time_minutes":12}
```

Deleting an order:
```bash
cargo run --bin client delete-order --table-id 50 --item-id uuid-123
```
which does not return anything in the response body, but you can verify that it was indeed deleted by getting the orders of the table where it was and validating that it is no longer there.

## Testing the API Directly (cURL / Postman)

If you'd rather hit the raw REST endpoints directly instead of using the CLI client, here are the `cURL` commands you can run while the server is active:

**1. Add items to a table (POST)**
```bash
curl -X POST http://127.0.0.1:8000/tables/10/items\
     -H "Content-Type: application/json" \
     -d '{"items": ["Steak", "Salad", "Wine"]}'
```

**2. Get all items for a table (GET)**
```bash
curl http://127.0.0.1:8000/tables/10/items
```

**3. Get a specific item for a table (GET)**
*(Replace `<ITEM_ID>` with one of the UUIDs returned from the POST request)*
```bash
curl http://127.0.0.1:8000/tables/10/items/<ITEM_ID>
```

**4. Delete a specific item (DELETE)**
```bash
curl -X DELETE http://127.0.0.1:8000/tables/10/items/<ITEM_ID>
```

## Logging and Telemetry

Finally, instead of using standard `println!` macros, the server uses the `tracing` and `tracing-subscriber` crates. The application emits structured, JSON-formatted logs containing timestamps, thread IDs, and contextual metadata, which is much closer to what you'd expect to see in a real production environment.
