use crate::types::{FetchDocsOptions, Result, SearchResponse};
use crate::utils::generate_headers;
use anyhow::Context as AnyhowContext;
use reqwest::Client;
use std::collections::HashMap;
use std::env;

const CONTEXT7_API_BASE_URL: &str = "https://context7.com/api";
const DEFAULT_TYPE: &str = "txt";

/// Client for interacting with the Context7 API
pub struct Context7Client {
    client: Client,
    api_key: Option<String>,
    encryption_key: Option<String>,
}

impl Context7Client {
    /// Creates a new Context7 API client
    pub fn new(api_key: Option<String>, encryption_key: Option<String>) -> Result<Self> {
        let mut client_builder = Client::builder();

        // Configure proxy if specified in environment variables
        if let Some(proxy_url) = Self::get_proxy_url() {
            if let Ok(proxy) = reqwest::Proxy::all(&proxy_url) {
                client_builder = client_builder.proxy(proxy);
                tracing::info!("Configured HTTP proxy: {}", proxy_url);
            } else {
                tracing::warn!("Failed to configure proxy: {}", proxy_url);
            }
        }

        let client = client_builder
            .build()
            .context("Failed to build HTTP client")?;

        Ok(Self {
            client,
            api_key,
            encryption_key,
        })
    }

    /// Gets the proxy URL from environment variables
    fn get_proxy_url() -> Option<String> {
        env::var("HTTPS_PROXY")
            .or_else(|_| env::var("https_proxy"))
            .or_else(|_| env::var("HTTP_PROXY"))
            .or_else(|_| env::var("http_proxy"))
            .ok()
            .filter(|url| !url.starts_with('$') && url.starts_with("http"))
    }

    /// Searches for libraries matching the given query
    pub async fn search_libraries(
        &self,
        query: &str,
        client_ip: Option<&str>,
    ) -> Result<SearchResponse> {
        let url = format!("{}/v1/search?query={}", CONTEXT7_API_BASE_URL,
            urlencoding::encode(query));

        let headers = generate_headers(
            client_ip,
            self.api_key.as_deref(),
            self.encryption_key.as_deref(),
            None,
        );

        let mut request = self.client.get(&url);
        for (key, value) in headers {
            request = request.header(key, value);
        }

        let response = request.send().await?;

        match response.status().as_u16() {
            200 => {
                let search_response = response.json::<SearchResponse>().await?;
                Ok(search_response)
            }
            429 => {
                let error_msg = "Rate limited due to too many requests. Please try again later.";
                tracing::error!("{}", error_msg);
                Ok(SearchResponse {
                    results: vec![],
                    error: Some(error_msg.to_string()),
                })
            }
            401 => {
                let error_msg = "Unauthorized. Please check your API key.";
                tracing::error!("{}", error_msg);
                Ok(SearchResponse {
                    results: vec![],
                    error: Some(error_msg.to_string()),
                })
            }
            status => {
                let error_msg = format!(
                    "Failed to search libraries. Please try again later. Error code: {}",
                    status
                );
                tracing::error!("{}", error_msg);
                Ok(SearchResponse {
                    results: vec![],
                    error: Some(error_msg),
                })
            }
        }
    }

    /// Fetches documentation for a specific library
    pub async fn fetch_library_documentation(
        &self,
        library_id: &str,
        options: FetchDocsOptions,
        client_ip: Option<&str>,
    ) -> Result<Option<String>> {
        // Remove leading slash if present
        let library_id = library_id.strip_prefix('/').unwrap_or(library_id);

        let mut url = format!("{}/v1/{}", CONTEXT7_API_BASE_URL, library_id);
        let mut params = vec![("type", DEFAULT_TYPE.to_string())];

        if let Some(tokens) = options.tokens {
            params.push(("tokens", tokens.to_string()));
        }
        if let Some(topic) = options.topic {
            params.push(("topic", topic));
        }

        let query_string: String = params
            .iter()
            .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&");

        if !query_string.is_empty() {
            url.push('?');
            url.push_str(&query_string);
        }

        let mut extra_headers = HashMap::new();
        extra_headers.insert("X-Context7-Source".to_string(), "mcp-server".to_string());

        let headers = generate_headers(
            client_ip,
            self.api_key.as_deref(),
            self.encryption_key.as_deref(),
            Some(extra_headers),
        );

        let mut request = self.client.get(&url);
        for (key, value) in headers {
            request = request.header(key, value);
        }

        let response = request.send().await?;

        match response.status().as_u16() {
            200 => {
                let text = response.text().await?;
                if text.is_empty()
                    || text == "No content available"
                    || text == "No context data available"
                {
                    Ok(None)
                } else {
                    Ok(Some(text))
                }
            }
            429 => {
                let error_msg = "Rate limited due to too many requests. Please try again later.";
                tracing::error!("{}", error_msg);
                Ok(Some(error_msg.to_string()))
            }
            404 => {
                let error_msg = "The library you are trying to access does not exist. Please try with a different library ID.";
                tracing::error!("{}", error_msg);
                Ok(Some(error_msg.to_string()))
            }
            401 => {
                let error_msg = "Unauthorized. Please check your API key.";
                tracing::error!("{}", error_msg);
                Ok(Some(error_msg.to_string()))
            }
            status => {
                let error_msg = format!(
                    "Failed to fetch documentation. Please try again later. Error code: {}",
                    status
                );
                tracing::error!("{}", error_msg);
                Ok(Some(error_msg))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_creation() {
        let client = Context7Client::new(None, None);
        assert!(client.is_ok());
    }

    #[test]
    fn test_get_proxy_url() {
        // This test will pass if no proxy is set or if a valid proxy is found
        let proxy = Context7Client::get_proxy_url();
        if let Some(url) = proxy {
            assert!(url.starts_with("http"));
        }
    }
}
