#[cfg(feature = "local-docs")]
use anyhow::{Context, Result};
#[cfg(feature = "local-docs")]
use tantivy::collector::TopDocs;
#[cfg(feature = "local-docs")]
use tantivy::query::QueryParser;
#[cfg(feature = "local-docs")]
use tantivy::schema::*;
#[cfg(feature = "local-docs")]
use tantivy::{Index, ReloadPolicy};

#[cfg(feature = "local-docs")]
use crate::types::{DocumentState, SearchResult, SearchResponse};

/// Searches local documentation indexes
#[cfg(feature = "local-docs")]
pub struct LocalDocSearcher {
    index: Index,
    schema: Schema,
}

#[cfg(feature = "local-docs")]
impl LocalDocSearcher {
    /// Creates a new local documentation searcher
    pub fn new(index: Index) -> Self {
        let schema = index.schema();
        Self { index, schema }
    }

    /// Searches the local documentation index
    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResponse> {
        let reader = self
            .index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()
            .context("Failed to create index reader")?;

        let searcher = reader.searcher();

        let id_field = self.schema.get_field("id").unwrap();
        let title_field = self.schema.get_field("title").unwrap();
        let description_field = self.schema.get_field("description").unwrap();
        let path_field = self.schema.get_field("path").unwrap();

        // Create query parser for title, description, and content fields
        let mut query_parser = QueryParser::for_index(
            &self.index,
            vec![title_field, description_field],
        );
        query_parser.set_field_fuzzy(title_field, true, 1, true);
        query_parser.set_field_fuzzy(description_field, true, 1, true);

        let query = query_parser
            .parse_query(query)
            .context("Failed to parse search query")?;

        let top_docs = searcher
            .search(&query, &TopDocs::with_limit(limit))
            .context("Failed to execute search")?;

        let mut results = Vec::new();
        for (_score, doc_address) in top_docs {
            let retrieved_doc: tantivy::TantivyDocument = searcher
                .doc(doc_address)
                .context("Failed to retrieve document")?;

            let id = retrieved_doc
                .get_first(id_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let title = retrieved_doc
                .get_first(title_field)
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled")
                .to_string();

            let description = retrieved_doc
                .get_first(description_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let path = retrieved_doc
                .get_first(path_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            results.push(SearchResult {
                id: format!("/local/{}", id),
                title,
                description,
                branch: "local".to_string(),
                last_update_date: "".to_string(),
                state: DocumentState::Finalized,
                total_tokens: 0,
                total_snippets: 0,
                total_pages: 1,
                stars: None,
                trust_score: None,
                versions: None,
            });
        }

        Ok(SearchResponse {
            error: None,
            results,
        })
    }

    /// Retrieves documentation content by ID
    pub fn get_documentation(&self, doc_id: &str) -> Result<Option<String>> {
        let reader = self
            .index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()
            .context("Failed to create index reader")?;

        let searcher = reader.searcher();

        let id_field = self.schema.get_field("id").unwrap();
        let path_field = self.schema.get_field("path").unwrap();

        // Search for exact ID match
        let query_parser = QueryParser::for_index(&self.index, vec![id_field]);
        let query = query_parser
            .parse_query(&format!("\"{}\"", doc_id))
            .context("Failed to parse document ID query")?;

        let top_docs = searcher
            .search(&query, &TopDocs::with_limit(1))
            .context("Failed to search for document")?;

        if let Some((_score, doc_address)) = top_docs.first() {
            let retrieved_doc: tantivy::TantivyDocument = searcher.doc(*doc_address)?;

            if let Some(path_value) = retrieved_doc.get_first(path_field) {
                if let Some(path_str) = path_value.as_str() {
                    let content = std::fs::read_to_string(path_str)
                        .context("Failed to read documentation file")?;
                    return Ok(Some(content));
                }
            }
        }

        Ok(None)
    }
}

#[cfg(not(feature = "local-docs"))]
pub struct LocalDocSearcher;

#[cfg(not(feature = "local-docs"))]
impl LocalDocSearcher {
    pub fn search(&self, _query: &str, _limit: usize) -> anyhow::Result<crate::types::SearchResponse> {
        anyhow::bail!("Local documentation search is not enabled. Enable the 'local-docs' feature.")
    }

    pub fn get_documentation(&self, _doc_id: &str) -> anyhow::Result<Option<String>> {
        anyhow::bail!("Local documentation search is not enabled. Enable the 'local-docs' feature.")
    }
}
