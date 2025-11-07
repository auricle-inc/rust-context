use crate::types::{SearchResult, SearchResponse};

/// Formats a single search result into a human-readable string
pub fn format_search_result(result: &SearchResult) -> String {
    let mut formatted = vec![
        format!("- Title: {}", result.title),
        format!("- Context7-compatible library ID: {}", result.id),
        format!("- Description: {}", result.description),
    ];

    // Only add code snippets count if it's a valid value (not -1)
    if result.total_snippets != -1 {
        formatted.push(format!("- Code Snippets: {}", result.total_snippets));
    }

    // Only add trust score if it's a valid value
    if let Some(score) = result.trust_score {
        if score != -1.0 {
            formatted.push(format!("- Trust Score: {:.1}", score));
        }
    }

    // Only add versions if available
    if let Some(versions) = &result.versions {
        if !versions.is_empty() {
            formatted.push(format!("- Versions: {}", versions.join(", ")));
        }
    }

    formatted.join("\n")
}

/// Formats a complete search response into a human-readable string
pub fn format_search_results(response: &SearchResponse) -> String {
    if response.results.is_empty() {
        return "No documentation libraries found matching your query.".to_string();
    }

    let formatted_results: Vec<String> = response
        .results
        .iter()
        .map(format_search_result)
        .collect();

    formatted_results.join("\n----------\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DocumentState;

    #[test]
    fn test_format_search_result() {
        let result = SearchResult {
            id: "/test/library".to_string(),
            title: "Test Library".to_string(),
            description: "A test library".to_string(),
            branch: "main".to_string(),
            last_update_date: "2024-01-01".to_string(),
            state: DocumentState::Finalized,
            total_tokens: 1000,
            total_snippets: 50,
            total_pages: 10,
            stars: Some(100),
            trust_score: Some(8.5),
            versions: Some(vec!["v1.0.0".to_string(), "v2.0.0".to_string()]),
        };

        let formatted = format_search_result(&result);
        assert!(formatted.contains("Test Library"));
        assert!(formatted.contains("/test/library"));
        assert!(formatted.contains("Code Snippets: 50"));
        assert!(formatted.contains("Trust Score: 8.5"));
        assert!(formatted.contains("v1.0.0, v2.0.0"));
    }

    #[test]
    fn test_format_empty_results() {
        let response = SearchResponse {
            error: None,
            results: vec![],
        };

        let formatted = format_search_results(&response);
        assert_eq!(formatted, "No documentation libraries found matching your query.");
    }
}
