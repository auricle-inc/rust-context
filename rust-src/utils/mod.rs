pub mod encryption;
pub mod formatting;

pub use encryption::{encrypt_client_ip, generate_headers};
pub use formatting::{format_search_result, format_search_results};
