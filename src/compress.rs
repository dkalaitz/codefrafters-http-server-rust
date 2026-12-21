use flate2::write::GzEncoder;
use flate2::Compression;
use std::io::{self, Write};

pub fn get_content_encoding_header(accept_encoding_header: Vec<&str>) -> Option<(String, String)> {
    for encoding in accept_encoding_header {
        match encoding.trim() {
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

pub fn gzip_compress(body: &str) -> io::Result<Vec<u8>>{
    let mut encoder = GzEncoder::new(
        Vec::new(),
        Compression::default(),
    );
    encoder.write_all(body.as_bytes())?;

    encoder.finish()
}