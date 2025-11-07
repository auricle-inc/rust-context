use serde::{Deserialize, Serialize};

/// State of a library's documentation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DocumentState {
    Initial,
    Finalized,
    Error,
    Delete,
}

/// Search result for a library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub description: String,
    pub branch: String,
    #[serde(rename = "lastUpdateDate")]
    pub last_update_date: String,
    pub state: DocumentState,
    #[serde(rename = "totalTokens")]
    pub total_tokens: i64,
    #[serde(rename = "totalSnippets")]
    pub total_snippets: i64,
    #[serde(rename = "totalPages")]
    pub total_pages: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stars: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "trustScore")]
    pub trust_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub versions: Option<Vec<String>>,
}

/// Response from library search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub results: Vec<SearchResult>,
}

/// Options for fetching library documentation
#[derive(Debug, Clone, Default)]
pub struct FetchDocsOptions {
    pub tokens: Option<u32>,
    pub topic: Option<String>,
}

/// Configuration for the MCP server
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub api_key: Option<String>,
    pub local_docs_path: Option<String>,
    pub enable_local_cache: bool,
    pub encryption_key: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            local_docs_path: None,
            enable_local_cache: true,
            encryption_key: None,
        }
    }
}

/// Transport type for the MCP server
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportType {
    Stdio,
    Http,
    Sse,
}

impl std::str::FromStr for TransportType {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "stdio" => Ok(TransportType::Stdio),
            "http" => Ok(TransportType::Http),
            "sse" => Ok(TransportType::Sse),
            _ => Err(format!("Invalid transport type: {}", s)),
        }
    }
}

/// Result type alias for the application
pub type Result<T> = std::result::Result<T, anyhow::Error>;
