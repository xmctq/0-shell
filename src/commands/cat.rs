use std::fs; // provides filesystem operations
use std::io::{self, Read}; // provides input/output operations
use std::io::Write;

/// Cat command - reads and displays file contents
pub fn execute(args: Vec<String>) {
    if args.is_empty() {
        // If no arguments, read from stdin
        read_stdin();
        return;
    }
    
    // Process each file argument
    for file_path in args {
        if let Err(e) = cat_file(&file_path) {
            // Error format matches Unix cat: "cat: filename: error_message"
            eprintln!("cat: {}: {}", file_path, e);
        }
    }
}

/// Read and display contents of a single file
fn cat_file(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    print!("{}", contents);
    // Ensure we end with a newline if the file doesn't
    if !contents.is_empty() && !contents.ends_with('\n') {
        println!();
    }
    io::stdout().flush()?;
    Ok(())
}

/// Read from stdin when no file arguments provided
// Reads from standard input until EOF (Ctrl+D on Unix, Ctrl+Z on Windows)
fn read_stdin() {
    let mut buffer = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut buffer) {
        eprintln!("cat: error reading from stdin: {}", e);
        return;
    }
    print!("{}", buffer);
}