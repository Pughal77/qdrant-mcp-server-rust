pub mod models;
pub mod client;

use anyhow::Result;
use qdrant_client::Qdrant;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, VectorParamsBuilder,
    PointId, PointStruct, UpsertPointsBuilder, SearchPointsBuilder,
    ScrollPointsBuilder, CreateFieldIndexCollectionBuilder
};
use qdrant_client::Payload;
use rmcp::{tool, tool_router, tool_handler};
use rmcp::model::{
    Implementation, ServerCapabilities, 
    InitializeResult, ProtocolVersion, Content,
    CallToolResult
};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::handler::server::ServerHandler;
use rmcp::ErrorData;
use std::env;

use crate::qdrant::models::*;
use crate::qdrant::client::QdrantClientTrait;

pub struct QdrantService {
    client: Box<dyn QdrantClientTrait>,
}

impl QdrantService {
    pub fn new(url: &str) -> Result<Self> {
        let client = Qdrant::from_url(url).build()?;
        Ok(Self { client: Box::new(client) })
    }

    #[cfg(test)]
    pub fn with_client(client: Box<dyn QdrantClientTrait>) -> Self {
        Self { client }
    }

    fn map_qdrant_error(e: impl std::fmt::Display, context: &str) -> ErrorData {
        ErrorData::internal_error(format!("{}: {}", context, e), None)
    }
}

#[tool_router]
impl QdrantService {
    #[tool]
    /// List all existing collections in Qdrant.
    async fn list_collections(&self, _args: Parameters<ListCollectionsArgs>) -> Result<CallToolResult, ErrorData> {
        let collections = self.client.list_collections().await
            .map_err(|e| Self::map_qdrant_error(e, "Failed to list collections"))?;
        
        let mut output = "Collections:\n".to_string();
        for collection in &collections.collections {
            output.push_str(&format!("- {}\n", collection.name));
        }

        if collections.collections.is_empty() {
            output = "No collections found.".to_string();
        }

        Ok(CallToolResult::success(vec![Content::text(output)]))
    }

    #[tool]
    /// Create a new vector collection.
    async fn create_collection(&self, Parameters(args): Parameters<CreateCollectionArgs>) -> Result<CallToolResult, ErrorData> {
        self.client.create_collection(
            CreateCollectionBuilder::new(&args.name)
                .vectors_config(VectorParamsBuilder::new(args.vector_size, args.distance.into()).build())
        ).await.map_err(|e| Self::map_qdrant_error(e, "Failed to create collection"))?;

        Ok(CallToolResult::success(vec![Content::text(format!("Collection '{}' created successfully.", args.name))]))
    }

    #[tool]
    /// Delete an existing collection.
    async fn delete_collection(&self, Parameters(args): Parameters<DeleteCollectionArgs>) -> Result<CallToolResult, ErrorData> {
        self.client.delete_collection(&args.name).await
            .map_err(|e| Self::map_qdrant_error(e, "Failed to delete collection"))?;
        
        Ok(CallToolResult::success(vec![Content::text(format!("Collection '{}' deleted successfully.", args.name))]))
    }

    #[tool]
    /// Get detailed information about a collection.
    async fn get_collection(&self, Parameters(args): Parameters<GetCollectionArgs>) -> Result<CallToolResult, ErrorData> {
        let info = self.client.collection_info(&args.name).await
            .map_err(|e| Self::map_qdrant_error(e, "Failed to get collection info"))?;
        
        let output = format!("Collection Info for '{}':\n{:#?}", args.name, info.result);
        Ok(CallToolResult::success(vec![Content::text(output)]))
    }

    #[tool]
    /// Perform vector similarity search.
    async fn search_points(&self, Parameters(args): Parameters<SearchPointsArgs>) -> Result<CallToolResult, ErrorData> {
        let response = self.client.search_points(
            SearchPointsBuilder::new(&args.collection_name, args.vector, args.limit.unwrap_or(10))
                .with_payload(true)
        ).await.map_err(|e| Self::map_qdrant_error(e, "Search failed"))?;

        let output = format!("Search results in '{}':\n{:#?}", args.collection_name, response.result);
        Ok(CallToolResult::success(vec![Content::text(output)]))
    }

    #[tool]
    /// Add or update vectors and payloads in a collection.
    async fn upsert_points(&self, Parameters(args): Parameters<UpsertPointsArgs>) -> Result<CallToolResult, ErrorData> {
        let mut points = Vec::new();
        for item in args.points {
            let id = if let Ok(u) = item.id.parse::<u64>() {
                PointId::from(u)
            } else {
                PointId::from(item.id)
            };

            let mut point = PointStruct::new(id, item.vector, Payload::default());
            if let Some(payload) = item.payload {
                if let serde_json::Value::Object(map) = payload {
                    for (k, v) in map {
                        point.payload.insert(k, v.into());
                    }
                }
            }
            points.push(point);
        }

        self.client.upsert_points(UpsertPointsBuilder::new(&args.collection_name, points))
            .await.map_err(|e| Self::map_qdrant_error(e, "Upsert failed"))?;

        Ok(CallToolResult::success(vec![Content::text("Points upserted successfully.")]))
    }

    #[tool]
    /// Retrieve points in a collection with pagination.
    async fn scroll_points(&self, Parameters(args): Parameters<ScrollPointsArgs>) -> Result<CallToolResult, ErrorData> {
        let mut builder = ScrollPointsBuilder::new(&args.collection_name);
        if let Some(limit) = args.limit {
            builder = builder.limit(limit);
        }
        if let Some(offset) = args.offset {
            let offset_id = if let Ok(u) = offset.parse::<u64>() {
                PointId::from(u)
            } else {
                PointId::from(offset)
            };
            builder = builder.offset(offset_id);
        }

        let response = self.client.scroll(builder.with_payload(true))
            .await.map_err(|e| Self::map_qdrant_error(e, "Scroll failed"))?;

        let output = format!("Scroll results in '{}':\n{:#?}", args.collection_name, response.result);
        Ok(CallToolResult::success(vec![Content::text(output)]))
    }

    #[tool]
    /// Create an index on a payload field for filtering.
    async fn create_payload_index(&self, Parameters(args): Parameters<CreatePayloadIndexArgs>) -> Result<CallToolResult, ErrorData> {
        self.client.create_field_index(
            CreateFieldIndexCollectionBuilder::new(&args.collection_name, &args.field_name, args.schema_type.into())
        ).await.map_err(|e| Self::map_qdrant_error(e, "Failed to create payload index"))?;

        Ok(CallToolResult::success(vec![Content::text("Payload index created successfully.")]))
    }
}

#[tool_handler(router = Self::tool_router())]
impl ServerHandler for QdrantService {
    fn get_info(&self) -> InitializeResult {
        InitializeResult {
            protocol_version: ProtocolVersion::default(),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            server_info: Implementation {
                name: "qdrant-mcp-server".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description: Some("Qdrant Vector DB MCP Server".into()),
                icons: None,
                title: Some("Qdrant MCP".into()),
                website_url: None,
            },
            instructions: None,
        }
    }
}

#[cfg(test)]
mod tests;
