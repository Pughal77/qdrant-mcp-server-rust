# Qdrant MCP Server (Rust)

A high-performance Model Context Protocol (MCP) server for [Qdrant](https://qdrant.tech/), the vector database for the next generation of AI applications. This server allows AI models (like Claude) to interact directly with your Qdrant collections for vector search, point management, and collection administration.

## 🚀 Features

### Managed MCP Tools
- **`list_collections`**: Summarize all existing vector collections.
- **`create_collection`**: Initialize a new collection with specific vector dimensions and distance metrics (Cosine, Dot, Euclid, Manhattan).
- **`delete_collection`**: Permanently remove a collection and its data.
- **`get_collection`**: Retrieve detailed configuration and status information for a specific collection.
- **`search_points`**: Perform high-speed vector similarity searches with optional limits.
- **`upsert_points`**: Add or update vectors and their associated metadata (payloads).
- **`scroll_points`**: Paginate through points in a collection for bulk data retrieval.
- **`create_payload_index`**: Optimize filtering by creating indexes on specific payload fields.

### Architecture Highlights
- **Dual Transport Support**: Run via standard I/O (`stdio`) or as a lightweight `HTTP` service.
- **Typesafe Design**: Built with Rust for maximum reliability and performance.
- **Dockerized**: Easy deployment using Docker and Docker Compose.
- **Extensive Test Coverage**: Comprehensive suite of 9+ unit tests with mocked client support.

---

## 🛠 Installation & Setup

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Docker](https://docs.docker.com/get-docker/) & [Docker Compose](https://docs.docker.com/compose/install/)

### Quick Start with Docker
The easiest way to get both Qdrant and the MCP server running is via Docker Compose:

```bash
docker compose up -d
```

This starts:
- **Qdrant**: Available on `localhost:6333` (HTTP) and `6334` (gRPC).
- **MCP Server**: Available on `localhost:3001` (HTTP).

---

## 🚦 Running the Server

You can configure the server's behavior using environment variables.

### Transport Modes

#### 1. HTTP Transport (Default in Docker)
Ideal for network-based tool execution.
```bash
# Environment Variables
# MCP_TRANSPORT=http
# PORT=3000
# QDRANT_URL=http://localhost:6334

cargo run
```

#### 2. stdio Transport
Ideal for direct integration with MCP clients like Claude Desktop.
```bash
export MCP_TRANSPORT=stdio
cargo run
```

---

## 🧪 Test Examples

### `create_collection`
Initialize a collection for city data.
```json
{
  "name": "cities_index",
  "vector_size": 3,
  "distance": "Cosine"
}
```

### `upsert_points`
Add entries with metadata.
```json
{
  "collection_name": "cities_index",
  "points": [
    {
      "id": "1",
      "vector": [0.1, 0.2, 0.3],
      "payload": {
        "city": "Berlin",
        "tags": ["europe", "capital"]
      }
    }
  ]
}
```

### `search_points`
Find similar vectors.
```json
{
  "collection_name": "cities_index",
  "vector": [0.11, 0.21, 0.31],
  "limit": 5
}
```

---

## 🧪 Development & Testing

Run the test suite to ensure everything is working correctly:

```bash
cargo test
```

The codebase uses a trait-based abstraction for the Qdrant client, allowing for fast, offline unit testing using `mockall`.
