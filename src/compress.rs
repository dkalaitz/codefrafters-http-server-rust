use std::collections::HashMap;

pub fn get_content_encoding_header(accept_encoding_header: &str) -> Option<(String, String)> {
    if accept_encoding_header == "gzip" {
        Some(("Content-Encoding".to_string(), "gzip".to_string()))
    } else {
        None
    }
}