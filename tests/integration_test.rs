use rust_context::api::Context7Client;
use rust_context::types::{FetchDocsOptions, SearchResponse};

#[tokio::test]
async fn test_search_libraries() {
    let client = Context7Client::new(None, None).expect("Failed to create client");

    let result = client.search_libraries("react", None).await;

    // Even without an API key, the request should complete
    // (though it may be rate limited)
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_fetch_documentation() {
    let client = Context7Client::new(None, None).expect("Failed to create client");

    let options = FetchDocsOptions {
        tokens: Some(5000),
        topic: None,
    };

    let result = client
        .fetch_library_documentation("facebook/react", options, None)
        .await;

    // Even without an API key, the request should complete
    assert!(result.is_ok());
}

#[cfg(feature = "local-docs")]
#[tokio::test]
async fn test_local_indexing() {
    use rust_context::local::{LocalDocIndexer, LocalDocSearcher};
    use std::fs;
    use std::io::Write;
    use std::path::Path;
    use tempfile::TempDir;

    // Create temporary directories
    let temp_docs = TempDir::new().expect("Failed to create temp docs dir");
    let temp_index = TempDir::new().expect("Failed to create temp index dir");

    // Create some test documentation files
    let test_doc = temp_docs.path().join("test.md");
    let mut file = fs::File::create(&test_doc).expect("Failed to create test file");
    writeln!(file, "# Test Documentation").expect("Failed to write");
    writeln!(file, "").expect("Failed to write");
    writeln!(file, "This is a test documentation file for the search functionality.").expect("Failed to write");

    // Index the documentation
    let mut indexer = LocalDocIndexer::new(temp_index.path()).expect("Failed to create indexer");
    let count = indexer
        .index_directory(temp_docs.path())
        .expect("Failed to index");

    assert_eq!(count, 1, "Should have indexed 1 document");

    // Search the documentation
    let searcher = LocalDocSearcher::new(indexer.index().clone());
    let results = searcher.search("test", 10).expect("Failed to search");

    assert!(!results.results.is_empty(), "Should find results");
    assert_eq!(results.results[0].title, "Test Documentation");
}
