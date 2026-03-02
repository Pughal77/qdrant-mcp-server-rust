use anyhow::Result;
use async_trait::async_trait;
use qdrant_client::Qdrant;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, SearchPointsBuilder,
    ScrollPointsBuilder, CreateFieldIndexCollectionBuilder,
    ListCollectionsResponse, CollectionOperationResponse, GetCollectionInfoResponse,
    SearchResponse, PointsOperationResponse, ScrollResponse
};

#[async_trait]
pub trait QdrantClientTrait: Send + Sync {
    async fn list_collections(&self) -> Result<ListCollectionsResponse>;
    async fn create_collection(&self, details: CreateCollectionBuilder) -> Result<CollectionOperationResponse>;
    async fn delete_collection(&self, collection_name: &str) -> Result<CollectionOperationResponse>;
    async fn collection_info(&self, collection_name: &str) -> Result<GetCollectionInfoResponse>;
    async fn search_points(&self, details: SearchPointsBuilder) -> Result<SearchResponse>;
    async fn upsert_points(&self, details: UpsertPointsBuilder) -> Result<PointsOperationResponse>;
    async fn scroll(&self, details: ScrollPointsBuilder) -> Result<ScrollResponse>;
    async fn create_field_index(&self, details: CreateFieldIndexCollectionBuilder) -> Result<PointsOperationResponse>;
}

use qdrant_client::qdrant::UpsertPointsBuilder;

#[async_trait]
impl QdrantClientTrait for Qdrant {
    async fn list_collections(&self) -> Result<ListCollectionsResponse> {
        Ok(self.list_collections().await?)
    }
    async fn create_collection(&self, details: CreateCollectionBuilder) -> Result<CollectionOperationResponse> {
        Ok(self.create_collection(details).await?)
    }
    async fn delete_collection(&self, collection_name: &str) -> Result<CollectionOperationResponse> {
        Ok(self.delete_collection(collection_name).await?)
    }
    async fn collection_info(&self, collection_name: &str) -> Result<GetCollectionInfoResponse> {
        Ok(self.collection_info(collection_name).await?)
    }
    async fn search_points(&self, details: SearchPointsBuilder) -> Result<SearchResponse> {
        Ok(self.search_points(details).await?)
    }
    async fn upsert_points(&self, details: UpsertPointsBuilder) -> Result<PointsOperationResponse> {
        Ok(self.upsert_points(details).await?)
    }
    async fn scroll(&self, details: ScrollPointsBuilder) -> Result<ScrollResponse> {
        Ok(self.scroll(details).await?)
    }
    async fn create_field_index(&self, details: CreateFieldIndexCollectionBuilder) -> Result<PointsOperationResponse> {
        Ok(self.create_field_index(details).await?)
    }
}
