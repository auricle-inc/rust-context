pub mod resolve_library;
pub mod get_docs;

pub use resolve_library::ResolveLibraryTool;
pub use get_docs::GetDocsTool;

use crate::types::Result;
use async_trait::async_trait;
use serde_json::Value;

/// Trait for MCP tools
#[async_trait]
pub trait McpTool: Send + Sync {
    /// Get the tool name
    fn name(&self) -> &str;

    /// Get the tool description
    fn description(&self) -> &str;

    /// Get the tool input schema
    fn input_schema(&self) -> Value;

    /// Execute the tool
    async fn execute(&self, params: Value) -> Result<Value>;
}
