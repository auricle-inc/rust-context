use crate::api::Context7Client;
use crate::types::{FetchDocsOptions, Result};
use async_trait::async_trait;
use serde_json::{json, Value};

#[cfg(feature = "local-docs")]
use crate::local::LocalDocSearcher;

const DEFAULT_MINIMUM_TOKENS: u32 = 10000;

pub struct GetDocsTool {
    client: Context7Client,
    #[cfg(feature = "local-docs")]
    local_searcher: Option<LocalDocSearcher>,
}

impl GetDocsTool {
    pub fn new(client: Context7Client) -> Self {
        Self {
            client,
            #[cfg(feature = "local-docs")]
            local_searcher: None,
        }
    }

    #[cfg(feature = "local-docs")]
    pub fn with_local_searcher(mut self, searcher: LocalDocSearcher) -> Self {
        self.local_searcher = Some(searcher);
        self
    }
}

#[async_trait]
impl super::McpTool for GetDocsTool {
    fn name(&self) -> &str {
        "get-library-docs"
    }

    fn description(&self) -> &str {
        "Fetches up-to-date documentation for a library. You must call 'resolve-library-id' first to obtain the exact Context7-compatible library ID required to use this tool, UNLESS the user explicitly provides a library ID in the format '/org/project' or '/org/project/version' in their query."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "context7CompatibleLibraryID": {
                    "type": "string",
                    "description": "Exact Context7-compatible library ID (e.g., '/mongodb/docs', '/vercel/next.js', '/supabase/supabase', '/vercel/next.js/v14.3.0-canary.87') retrieved from 'resolve-library-id' or directly from user query in the format '/org/project' or '/org/project/version'."
                },
                "topic": {
                    "type": "string",
                    "description": "Topic to focus documentation on (e.g., 'hooks', 'routing')."
                },
                "tokens": {
                    "type": "number",
                    "description": format!(
                        "Maximum number of tokens of documentation to retrieve (default: {}). Higher values provide more context but consume more tokens.",
                        DEFAULT_MINIMUM_TOKENS
                    )
                }
            },
            "required": ["context7CompatibleLibraryID"]
        })
    }

    async fn execute(&self, params: Value) -> Result<Value> {
        let library_id = params
            .get("context7CompatibleLibraryID")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: context7CompatibleLibraryID"))?;

        let topic = params
            .get("topic")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let tokens = params
            .get("tokens")
            .and_then(|v| v.as_u64())
            .map(|n| {
                let n = n as u32;
                if n < DEFAULT_MINIMUM_TOKENS {
                    DEFAULT_MINIMUM_TOKENS
                } else {
                    n
                }
            });

        // Check if this is a local documentation request
        #[cfg(feature = "local-docs")]
        if library_id.starts_with("/local/") {
            if let Some(searcher) = &self.local_searcher {
                let local_id = library_id.strip_prefix("/local/").unwrap_or(library_id);
                match searcher.get_documentation(local_id) {
                    Ok(Some(content)) => {
                        return Ok(json!({
                            "content": [{
                                "type": "text",
                                "text": content
                            }]
                        }));
                    }
                    Ok(None) => {
                        return Ok(json!({
                            "content": [{
                                "type": "text",
                                "text": "Local documentation not found for this library ID."
                            }]
                        }));
                    }
                    Err(e) => {
                        tracing::error!("Error fetching local documentation: {}", e);
                    }
                }
            }
        }

        // Fetch from remote API
        let options = FetchDocsOptions { tokens, topic };

        let response = self
            .client
            .fetch_library_documentation(library_id, options, None)
            .await?;

        if let Some(docs) = response {
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": docs
                }]
            }))
        } else {
            Ok(json!({
                "content": [{
                    "type": "text",
                    "text": "Documentation not found or not finalized for this library. This might have happened because you used an invalid Context7-compatible library ID. To get a valid Context7-compatible library ID, use the 'resolve-library-id' with the package name you wish to retrieve documentation for."
                }]
            }))
        }
    }
}
