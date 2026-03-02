use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use qdrant_client::qdrant::{Distance, FieldType};

/// All available distance metrics for vector similarity search in Qdrant.
#[derive(Deserialize, JsonSchema, Clone, Copy, Debug)]
pub enum VectorDistance {
    /// Cosine similarity: (A·B) / (||A||*||B||)
    Cosine,
    /// Dot product: A·B
    Dot,
    /// Euclidean distance: ||A-B||
    Euclid,
    /// Manhattan distance: Σ|Ai-Bi|
    Manhattan,
}

impl From<VectorDistance> for Distance {
    fn from(d: VectorDistance) -> Self {
        match d {
            VectorDistance::Cosine => Distance::Cosine,
            VectorDistance::Dot => Distance::Dot,
            VectorDistance::Euclid => Distance::Euclid,
            VectorDistance::Manhattan => Distance::Manhattan,
        }
    }
}

#[derive(Deserialize, JsonSchema, Clone, Copy, Debug)]
#[serde(rename_all = "lowercase")]
pub enum PayloadSchemaType {
    Keyword,
    Integer,
    Float,
    Geo,
    Text,
    Bool,
    Datetime,
    Uuid,
}

impl From<PayloadSchemaType> for FieldType {
    fn from(t: PayloadSchemaType) -> Self {
        match t {
            PayloadSchemaType::Keyword => FieldType::Keyword,
            PayloadSchemaType::Integer => FieldType::Integer,
            PayloadSchemaType::Float => FieldType::Float,
            PayloadSchemaType::Geo => FieldType::Geo,
            PayloadSchemaType::Text => FieldType::Text,
            PayloadSchemaType::Bool => FieldType::Bool,
            PayloadSchemaType::Datetime => FieldType::Datetime,
            PayloadSchemaType::Uuid => FieldType::Uuid,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct ListCollectionsArgs {}

#[derive(Deserialize, JsonSchema)]
pub struct CreateCollectionArgs {
    /// The unique name of the collection to create.
    pub name: String,
    /// The number of dimensions in the input vectors.
    pub vector_size: u64,
    /// The distance metric used for comparing vectors.
    pub distance: VectorDistance,
}

#[derive(Deserialize, JsonSchema)]
pub struct DeleteCollectionArgs {
    /// Name of the collection to delete
    pub name: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetCollectionArgs {
    /// Name of the collection to get info for
    pub name: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct SearchPointsArgs {
    /// Name of the collection search in
    pub collection_name: String,
    /// Vector to search for
    pub vector: Vec<f32>,
    /// Limit the number of results
    pub limit: Option<u64>,
}

#[derive(Deserialize, JsonSchema, Serialize)]
pub struct PointItem {
    /// Point ID (integer or UUID string)
    pub id: String,
    /// Vector data
    pub vector: Vec<f32>,
    /// Optional metadata payload (JSON object)
    pub payload: Option<serde_json::Value>,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpsertPointsArgs {
    /// Name of the collection to upsert into
    pub collection_name: String,
    /// Points to upsert
    pub points: Vec<PointItem>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ScrollPointsArgs {
    /// Name of the collection to scroll
    pub collection_name: String,
    /// Limit the number of results
    pub limit: Option<u32>,
    /// Offset to start from
    pub offset: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreatePayloadIndexArgs {
    /// Name of the collection
    pub collection_name: String,
    /// Field name to index
    pub field_name: String,
    /// Schema type
    pub schema_type: PayloadSchemaType,
}
