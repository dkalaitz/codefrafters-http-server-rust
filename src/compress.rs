use std::collections::HashMap;

pub fn get_content_encoding_header(accept_encoding_header: String) -> (String, String) {
    ("Content-Encoding".to_string(), accept_encoding_header)
}