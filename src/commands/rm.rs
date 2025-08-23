use std::fs; // Provides file removal functions like remove_file(), remove_dir(), and read_dir()
use std::path::Path;

/// Remove command - removes files and directories
pub fn execute(args: Vec<String>) {

    // Validation: Ensure at least one argument is provided
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }
    
    let mut recursive = false; // Boolean for -r or -R flag (remove directories and contents)
    let mut force = false; // Boolean for -f flag (suppress errors, don't prompt)
    let mut paths = Vec::new();
    
    // Parse arguments
    for arg in args {
        // Check for flags
        if arg.starts_with('-') {
            // Parse options
            for ch in arg.chars().skip(1) {
                match ch {
                    'r' | 'R' => recursive = true,
                    'f' => force = true,
                    _ => {
                        eprintln!("rm: invalid option -- '{}'", ch);
                        return;
                    }
                }
            }
        } else {
            paths.push(arg);
        }
    }
    
    // After parsing, ensure we have at least one path to remove
    if paths.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }
    
    // Remove each specified path
    for path in paths {
        if let Err(e) = remove_item(&path, recursive, force) {
            // Only print error if not in force mode
            if !force {
                eprintln!("rm: cannot remove '{}': {}", path, e);
            }
        }
    }
}

/// Remove a file or directory
fn remove_item(path: &str, recursive: bool, force: bool) -> Result<(), Box<dyn std::error::Error>> {
    
    let path_obj = Path::new(path);
    
    // Check if the path exists
    if !path_obj.exists() {
        if force {
            return Ok(()); // -f flag suppresses errors for non-existent files
        } else {
            return Err("no such file or directory".into());
        }
    }
    
    // Determine if it's a file or directory and remove accordingly
    if path_obj.is_dir() {
        if !recursive {
            return Err("is a directory (use -r to remove directories)".into());
        }
        remove_directory(path_obj)?;
    } else {
        fs::remove_file(path_obj)?;
    }
    
    Ok(())
}

/// Recursively remove a directory and its contents
fn remove_directory(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    
    // Read directory contents
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();
        
        if entry_path.is_dir() {
            // Recursively remove subdirectories
            remove_directory(&entry_path)?;
        } else {
            // Remove files
            fs::remove_file(&entry_path)?;
        }
    }
    
    // Remove the now-empty directory
    fs::remove_dir(path)?;
    Ok(())
}