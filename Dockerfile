# Build stage
FROM rust:1.91 as builder
WORKDIR /app
COPY . .
# We only compile the server binary for the Docker image
RUN cargo build --release --bin server

# Runtime stage
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/server /usr/local/bin/server
EXPOSE 8000
CMD ["server"]