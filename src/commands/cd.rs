use std::env; // provides environment variable and current directory functions
use std::path::Path; // provides path manipulation utilities

/// Change directory command - cd
pub fn execute(args: Vec<String>) {
    // Starts a conditional to determine where to change directory to
    let target = if args.is_empty() {
        // No argument: go to home directory
        // On Windows, try USERPROFILE first, then HOME
        env::var("HOME")
            .or_else(|_| env::var("USERPROFILE"))
            .unwrap_or_else(|_| {
                eprintln!("cd: HOME not set");
                return Default::default();
            })
    } else {
        // Argument provided: use it as the target directory
        args[0].clone()
    };

    // Creates a Path object from the target string. Path provides cross-platform path handling.
    let path = Path::new(&target);
    
    // Attempts to change the current directory. If it fails, prints an error message.
    if let Err(e) = env::set_current_dir(&path) {
        eprintln!("cd: {}: {}", target, e);
    }
}
