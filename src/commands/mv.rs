use std::fs; // Provides rename() function for moving/renaming files
use std::path::Path;

/// Move (mv) command - moves/renames files and directories
pub fn execute(args: Vec<String>) {
    if args.len() < 2 {
        eprintln!("mv: missing file operand");
        return;
    }

    // Parse arguments (mv doesn't have options)
    let mut paths = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            eprintln!("mv: invalid option -- '{}'", arg.trim_start_matches('-'));
            return;
        } else {
            paths.push(arg);
        }
    }

    // Double-check that we have enough paths after filtering out invalid options
    if paths.len() < 2 {
        eprintln!("mv: missing destination file operand");
        return;
    }

    // Last argument is destination
    let destination = &paths[paths.len() - 1]; // Last element
    let sources = &paths[..paths.len() - 1]; // All but last

    // Move each source to destination
    for source in sources {
        if let Err(e) = move_item(source, destination) {
            // Prints error but continues with remaining files
            eprintln!("mv: cannot move '{}' to '{}': {}", source, destination, e);
        }
    }
}

/// Move/rename a file or directory
fn move_item(source: &str, destination: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Converts string paths to Path objects for easier manipulation
    let source_path = Path::new(source);
    let dest_path = Path::new(destination);

    // Validate source exists
    if !source_path.exists() {
        return Err("no such file or directory".into()); // .into(): Converts string literal into Box<dyn std::error::Error>
    }

    // Determine final destination path
    let final_dest = if dest_path.exists() && dest_path.is_dir() {
        // Destination is an existing directory - move source INTO it
        dest_path.join(source_path.file_name().unwrap())
    } else {
        // Destination doesn't exist OR is a file
        // If destination is a file and source is a directory, prevent overwrite
        if dest_path.exists() && source_path.is_dir() {
            return Err("cannot overwrite non-directory with directory".into());
        }
        dest_path.to_path_buf()
    };

    // Try to rename (move) the file/directory
    fs::rename(source_path, &final_dest)?;

    Ok(())
}