pub mod api;
pub mod local;
pub mod types;
pub mod utils;

#[cfg(feature = "stdio-transport")]
pub mod tools;

// Re-export commonly used types
pub use types::{
    DocumentState, FetchDocsOptions, Result, SearchResponse, SearchResult, ServerConfig,
    TransportType,
};
