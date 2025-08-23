use std::fs; // File system operations like copy(), create_dir_all(), read_dir()
use std::path::Path;
use std::io; // For io::Error type used in file operations

/// Copy (cp) command - copies files and directories
pub fn execute(args: Vec<String>) {

    // Needs at least 2 arguments (source and destination)
    if args.len() < 2 {
        eprintln!("cp: missing file operand");
        return;
    }
    
    let mut recursive = false;
    let mut paths = Vec::new();
    
    // Parse arguments
    for arg in args {
        // Only supports -r or -R for recursive copying
        if arg.starts_with('-') {
            // Parse options
            for ch in arg.chars().skip(1) {
                match ch {
                    'r' | 'R' => recursive = true,
                    _ => {
                        eprintln!("cp: invalid option -- '{}'", ch);
                        return;
                    }
                }
            }
        } else {
            paths.push(arg);
        }
    }
    
    // Handles case like cp -r (flag but insufficient paths)
    if paths.len() < 2 {
        eprintln!("cp: missing destination file operand");
        return;
    }
    
    // Last argument is destination
    let destination = &paths[paths.len() - 1];
    let sources = &paths[..paths.len() - 1];
    
    // Handle multiple sources or single source
    for source in sources {
        if let Err(e) = copy_item(source, destination, recursive) {
            eprintln!("cp: cannot copy '{}' to '{}': {}", source, destination, e);
        }
    }
}

/// Copy a file or directory
fn copy_item(source: &str, destination: &str, recursive: bool) -> Result<(), Box<dyn std::error::Error>> {
    let source_path = Path::new(source);
    let dest_path = Path::new(destination);
    
    // Directory: Requires -r flag, otherwise error
    if source_path.is_dir() {
        if !recursive {
            return Err("omitting directory (use -r to copy directories)".into());
        }
        // Is recursive copy: Call directory copying function
        copy_directory(source_path, dest_path)?;
    } else if source_path.is_file() {
        // Regular file: Call file copying function
        copy_file(source_path, dest_path)?;
    } else {
        return Err("no such file or directory".into());
    }
    
    Ok(())
}

/// Copy a single file
fn copy_file(source: &Path, destination: &Path) -> Result<(), io::Error> {
    // If destination is a directory, copy file into that directory
    let final_dest = if destination.is_dir() {
        // Existing directory: Copy file INTO the directory (keeps original filename)
        destination.join(source.file_name().unwrap())
    } else {
        // New path: Use as exact destination path (can rename during copy)
        destination.to_path_buf()
    };
    
    fs::copy(source, &final_dest)?;
    Ok(())
}

/// Recursively copy a directory
fn copy_directory(source: &Path, destination: &Path) -> Result<(), Box<dyn std::error::Error>> {
    
    // Create destination directory
    let final_dest = if destination.exists() && destination.is_dir() {
        // Existing directory: Create subdirectory inside it
        destination.join(source.file_name().unwrap()) 
    } else {
        // New path: Create directory at exact location
        destination.to_path_buf()
    };
    
    // Creates the destination directory and any missing parent directories
    fs::create_dir_all(&final_dest)?;
    
    // Copy all contents
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let dest_path = final_dest.join(entry.file_name());
        
        if source_path.is_dir() {
            copy_directory(&source_path, &dest_path)?; // for subdirectories
        } else {
            fs::copy(&source_path, &dest_path)?; // for files
        }
    }
    
    Ok(())
}