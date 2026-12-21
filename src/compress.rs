use std::collections::HashMap;

pub fn get_content_encoding_header(accept_encoding_header: Vec<&str>) -> Option<(String, String)> {
    for encoding in accept_encoding_header {
        println!("{}", encoding);
        match encoding {
            "gzip" => return Some(("Content-Encoding".to_string(), encoding.to_string())),
            _ => {}
        }
    }

    None
}

pub fn is_encoding_header_valid(accept_encoding_header: &str) -> bool {
    if (accept_encoding_header == "gzip") {
        return true;
    }
    false
}