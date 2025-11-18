use std::io::{self, Read};
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

fn main() {
    // ---- read stdin ----
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    let input: Value = serde_json::from_str(&buf)
        .unwrap_or_else(|_| json!([]));

    // ---- parse new simplified array format inputs ----
    let Some(input_array) = input.as_array() else {
        eprintln!(r#"{{"error": "input must be a JSON array"}}"#);
        return;
    };
    
    // Extract file path from position 0 (direct string)
    let Some(path_value) = input_array.get(0) else {
        eprintln!(r#"{{"error": "missing required file path at position 0"}}"#);
        return;
    };
    
    let Some(file_path) = path_value.as_str() else {
        eprintln!(r#"{{"error": "file path at position 0 must be a string"}}"#);
        return;
    };

    // Extract content from position 1 (string)
    let Some(content_value) = input_array.get(1) else {
        eprintln!(r#"{{"error": "missing required content at position 1"}}"#);
        return;
    };
    
    let Some(content_str) = content_value.as_str() else {
        eprintln!(r#"{{"error": "content at position 1 must be a string"}}"#);
        return;
    };

    // Convert string content to bytes
    let file_content = content_str.as_bytes().to_vec();

    // ---- Create parent directory if it doesn't exist ----
    if let Some(parent) = Path::new(file_path).parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            let error_output = json!([
                {
                    "error": format!("Failed to create parent directory: {}", e)
                }
            ]);
            eprintln!("{}", error_output.to_string());
            return;
        }
    }

    // ---- Write file ----
    match fs::write(file_path, &file_content) {
        Ok(_) => {
            // Success: output to stdout as simplified array format
            let output = json!([
                {
                    "path": file_path,
                    "size": file_content.len(),
                    "written": true
                }
            ]);
            
            println!("{}", output.to_string());
        }
        Err(e) => {
            // Error: output to stderr as simplified array format
            let error_output = json!([
                {
                    "error": e.to_string()
                }
            ]);
            eprintln!("{}", error_output.to_string());
        }
    }
}

