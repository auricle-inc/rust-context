use crate::api::Context7Client;
use crate::types::Result;
use crate::utils::format_search_results;
use async_trait::async_trait;
use serde_json::{json, Value};

#[cfg(feature = "local-docs")]
use crate::local::LocalDocSearcher;

pub struct ResolveLibraryTool {
    client: Context7Client,
    #[cfg(feature = "local-docs")]
    local_searcher: Option<LocalDocSearcher>,
}

impl ResolveLibraryTool {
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
impl super::McpTool for ResolveLibraryTool {
    fn name(&self) -> &str {
        "resolve-library-id"
    }

    fn description(&self) -> &str {
        r#"Resolves a package/product name to a Context7-compatible library ID and returns a list of matching libraries.

You MUST call this function before 'get-library-docs' to obtain a valid Context7-compatible library ID UNLESS the user explicitly provides a library ID in the format '/org/project' or '/org/project/version' in their query.

Selection Process:
1. Analyze the query to understand what library/package the user is looking for
2. Return the most relevant match based on:
- Name similarity to the query (exact matches prioritized)
- Description relevance to the query's intent
- Documentation coverage (prioritize libraries with higher Code Snippet counts)
- Trust score (consider libraries with scores of 7-10 more authoritative)

Response Format:
- Return the selected library ID in a clearly marked section
- Provide a brief explanation for why this library was chosen
- If multiple good matches exist, acknowledge this but proceed with the most relevant one
- If no good matches exist, clearly state this and suggest query refinements

For ambiguous queries, request clarification before proceeding with a best-guess match."#
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "libraryName": {
                    "type": "string",
                    "description": "Library name to search for and retrieve a Context7-compatible library ID."
                }
            },
            "required": ["libraryName"]
        })
    }

    async fn execute(&self, params: Value) -> Result<Value> {
        let library_name = params
            .get("libraryName")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing required parameter: libraryName"))?;

        // First, try local search if available
        #[cfg(feature = "local-docs")]
        if let Some(searcher) = &self.local_searcher {
            match searcher.search(library_name, 10) {
                Ok(local_response) if !local_response.results.is_empty() => {
                    let results_text = format_search_results(&local_response);
                    return Ok(json!({
                        "content": [{
                            "type": "text",
                            "text": format!(
                                "Local Documentation Results:\n\n{}\n\n\
                                Note: These are from your local documentation. \
                                Searching remote Context7 API as well...",
                                results_text
                            )
                        }]
                    }));
                }
                _ => {}
            }
        }

        // Search remote API
        let response = self.client.search_libraries(library_name, None).await?;

        if response.results.is_empty() {
            let error_text = response
                .error
                .unwrap_or_else(|| "Failed to retrieve library documentation data from Context7".to_string());

            return Ok(json!({
                "content": [{
                    "type": "text",
                    "text": error_text
                }]
            }));
        }

        let results_text = format_search_results(&response);

        Ok(json!({
            "content": [{
                "type": "text",
                "text": format!(
                    "Available Libraries (top matches):\n\n\
                    Each result includes:\n\
                    - Library ID: Context7-compatible identifier (format: /org/project)\n\
                    - Name: Library or package name\n\
                    - Description: Short summary\n\
                    - Code Snippets: Number of available code examples\n\
                    - Trust Score: Authority indicator\n\
                    - Versions: List of versions if available. Use one of those versions if and only if the user explicitly provides a version in their query.\n\n\
                    For best results, select libraries based on name match, trust score, snippet coverage, and relevance to your use case.\n\n\
                    ----------\n\n\
                    {}",
                    results_text
                )
            }]
        }))
    }
}
