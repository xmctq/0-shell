use std::fs; // provides filesystem operations
use std::path::Path; // provides path manipulation utilities

/// Mkdir command - creates directories
pub fn execute(args: Vec<String>) {
    // if no arguments provided, show error and exit
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return;
    }
    
    let mut parents = false; // Boolean flag for -p option (create parent directories)
    let mut paths = Vec::new();
    
    // Parse arguments
    for arg in args {
        // Handle flag
        if arg.starts_with('-') {
            // Parse options
            for ch in arg.chars().skip(1) {
                match ch {
                    'p' => parents = true,
                    _ => {
                        eprintln!("mkdir: invalid option -- '{}'", ch);
                        return;
                    }
                }
            }
        } else {
            // Non-flag arguments are treated as directory paths to create
            paths.push(arg);
        }
    }

    // Handles case like mkdir -p (flag but no directory names)
    if paths.is_empty() {
        eprintln!("mkdir: missing operand");
        return;
    }
    
    // Create each directory
    for path in paths {
        if let Err(e) = create_directory(&path, parents) {
            //  If creation fails, prints error but continues with remaining directories
            eprintln!("mkdir: cannot create directory '{}': {}", path, e);
        }
    }
}

/// Create a directory, optionally creating parent directories
fn create_directory(path: &str, create_parents: bool) -> Result<(), Box<dyn std::error::Error>> {
    
    let path = Path::new(path);
    
    if create_parents {
        fs::create_dir_all(path)?; // creates all missing parent directories
    } else {
        fs::create_dir(path)?; // creates only the specified directory
    }
    
    Ok(())
}