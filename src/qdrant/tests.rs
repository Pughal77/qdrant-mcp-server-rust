use super::*;
use mockall::mock;
use qdrant_client::qdrant::{CollectionDescription, ListCollectionsResponse, CollectionOperationResponse, GetCollectionInfoResponse, SearchResponse, PointsOperationResponse, ScrollResponse};
use anyhow::Result;
use async_trait::async_trait;

mock! {
    pub QdrantClient {}
    #[async_trait]
    impl QdrantClientTrait for QdrantClient {
        async fn list_collections(&self) -> Result<ListCollectionsResponse>;
        async fn create_collection(&self, details: CreateCollectionBuilder) -> Result<CollectionOperationResponse>;
        async fn delete_collection(&self, collection_name: &str) -> Result<CollectionOperationResponse>;
        async fn collection_info(&self, collection_name: &str) -> Result<GetCollectionInfoResponse>;
        async fn search_points(&self, details: SearchPointsBuilder) -> Result<SearchResponse>;
        async fn upsert_points(&self, details: UpsertPointsBuilder) -> Result<PointsOperationResponse>;
        async fn scroll(&self, details: ScrollPointsBuilder) -> Result<ScrollResponse>;
        async fn create_field_index(&self, details: CreateFieldIndexCollectionBuilder) -> Result<PointsOperationResponse>;
    }
}

#[tokio::test]
async fn test_list_collections_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_list_collections()
        .returning(|| Ok(ListCollectionsResponse {
            collections: vec![
                CollectionDescription { name: "col1".to_string() },
                CollectionDescription { name: "col2".to_string() },
            ],
            time: 0.1,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let result = service.list_collections(Parameters(ListCollectionsArgs {})).await.unwrap();
    
    let text = &result.content[0].as_text().unwrap().text;
    assert!(text.contains("- col1"));
    assert!(text.contains("- col2"));
}

#[tokio::test]
async fn test_list_collections_empty() {
    let mut mock = MockQdrantClient::new();
    mock.expect_list_collections()
        .returning(|| Ok(ListCollectionsResponse {
            collections: vec![],
            time: 0.1,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let result = service.list_collections(Parameters(ListCollectionsArgs {})).await.unwrap();
    
    assert_eq!(result.content[0].as_text().unwrap().text, "No collections found.");
}

#[tokio::test]
async fn test_create_collection_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_create_collection()
        .returning(|_| Ok(CollectionOperationResponse {
            result: true,
            time: 0.1,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = CreateCollectionArgs {
        name: "new_col".to_string(),
        vector_size: 128,
        distance: VectorDistance::Cosine,
    };
    let result = service.create_collection(Parameters(args)).await.unwrap();
    
    assert_eq!(result.content[0].as_text().unwrap().text, "Collection 'new_col' created successfully.");
}

#[tokio::test]
async fn test_delete_collection_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_delete_collection()
        .with(mockall::predicate::eq("old_col"))
        .returning(|_| Ok(CollectionOperationResponse {
            result: true,
            time: 0.1,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = DeleteCollectionArgs {
        name: "old_col".to_string(),
    };
    let result = service.delete_collection(Parameters(args)).await.unwrap();
    
    assert_eq!(result.content[0].as_text().unwrap().text, "Collection 'old_col' deleted successfully.");
}

#[tokio::test]
async fn test_get_collection_success() {
    use qdrant_client::qdrant::CollectionInfo;
    let mut mock = MockQdrantClient::new();
    mock.expect_collection_info()
        .returning(|_| Ok(GetCollectionInfoResponse {
            result: Some(CollectionInfo::default()),
            time: 0.1,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let result = service.get_collection(Parameters(GetCollectionArgs { name: "test".into() })).await.unwrap();
    assert!(result.content[0].as_text().unwrap().text.contains("Collection Info for 'test'"));
}

#[tokio::test]
async fn test_search_points_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_search_points()
        .returning(|_| Ok(SearchResponse {
            result: vec![],
            time: 0.1,
            usage: None,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = SearchPointsArgs {
        collection_name: "test".into(),
        vector: vec![0.1, 0.2],
        limit: Some(5),
    };
    let result = service.search_points(Parameters(args)).await.unwrap();
    assert!(result.content[0].as_text().unwrap().text.contains("Search results in 'test'"));
}

#[tokio::test]
async fn test_upsert_points_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_upsert_points()
        .returning(|_| Ok(PointsOperationResponse {
            result: None,
            time: 0.1,
            usage: None,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = UpsertPointsArgs {
        collection_name: "test".into(),
        points: vec![PointItem {
            id: "1".into(),
            vector: vec![0.1],
            payload: None,
        }],
    };
    let result = service.upsert_points(Parameters(args)).await.unwrap();
    assert_eq!(result.content[0].as_text().unwrap().text, "Points upserted successfully.");
}

#[tokio::test]
async fn test_scroll_points_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_scroll()
        .returning(|_| Ok(ScrollResponse {
            result: vec![],
            next_page_offset: None,
            time: 0.1,
            usage: None,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = ScrollPointsArgs {
        collection_name: "test".into(),
        limit: None,
        offset: None,
    };
    let result = service.scroll_points(Parameters(args)).await.unwrap();
    assert!(result.content[0].as_text().unwrap().text.contains("Scroll results in 'test'"));
}

#[tokio::test]
async fn test_create_payload_index_success() {
    let mut mock = MockQdrantClient::new();
    mock.expect_create_field_index()
        .returning(|_| Ok(PointsOperationResponse {
            result: None,
            time: 0.1,
            usage: None,
        }));

    let service = QdrantService::with_client(Box::new(mock));
    let args = CreatePayloadIndexArgs {
        collection_name: "test".into(),
        field_name: "field".into(),
        schema_type: PayloadSchemaType::Keyword,
    };
    let result = service.create_payload_index(Parameters(args)).await.unwrap();
    assert_eq!(result.content[0].as_text().unwrap().text, "Payload index created successfully.");
}
