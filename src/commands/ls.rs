use std::fs;
use std::path::Path;

// Platform-specific imports
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

struct LsOptions {
    long_format: bool, // -l
    show_all: bool,    // -a
    classify: bool,    // -F
}

impl Default for LsOptions {
    fn default() -> Self {
        LsOptions {
            long_format: false,
            show_all: false,
            classify: false,
        }
    }
}

pub fn execute(args: Vec<String>) {
    let mut options = LsOptions::default();
    let mut paths = Vec::new();

    // Parse arguments
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg.starts_with('-') {
            // Parse flags
            for c in arg.chars().skip(1) {
                match c {
                    'l' => options.long_format = true,
                    'a' => options.show_all = true,
                    'F' => options.classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", c);
                        return;
                    }
                }
            }
        } else {
            paths.push(arg.clone());
        }
        i += 1;
    }

    // If no paths specified, use current directory
    if paths.is_empty() {
        paths.push(".".to_string());
    }

    // List each path
    for path_str in paths {
        let path = Path::new(&path_str);

        // Check if path exists
        if !path.exists() {
            eprintln!(
                "ls: cannot access '{}': No such file or directory (os error 2)",
                path_str
            );
            continue;
        }

        // If it's a file (not a directory), just print the filename
        if path.is_file() {
            if options.long_format {
                list_file_detailed(path, &options);
            } else {
                println!("{}", path_str);
            }
            continue;
        }

        // Otherwise, list directory contents
        list_directory(&path_str, &options);
    }
}

// Helper function to list contents of a directory
fn list_directory(path_str: &str, options: &LsOptions) {
    let path = Path::new(path_str);

    // Attempts to read the directory, handling errors gracefully.
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("ls: cannot access '{}': {}", path_str, e);
            return;
        }
    };

    let mut files = Vec::new();

    // Add . and .. entries if -a is specified
    if options.show_all {
        files.push((".".to_string(), path.to_path_buf()));
        files.push((
            "..".to_string(),
            path.parent().unwrap_or(path).to_path_buf(),
        ));
    }

    // Iterates through directory entries, handling individual entry errors
    for entry in entries {
        // Handle potential error in reading an entry
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("ls: error reading directory: {}", e);
                continue;
            }
        };

        // .file_name() returns a OsString — an operating-system-specific string type, which may not be valid UTF-8.
        // "Lossy" means that if the original file name has invalid UTF-8 characters, they will be replaced with the Unicode replacement character (�). This is necessary because OsString may contain bytes that don't map directly to UTF-8.
        let file_name = entry.file_name().to_string_lossy().to_string();

        // Skip hidden files unless -a is specified - hidden files start with a dot (.)
        if !options.show_all && file_name.starts_with('.') {
            continue;
        }

        // Stores each file as tuple of (name, full_path)
        files.push((file_name, entry.path()));
    }

    // Sort files by name
    files.sort_by(|a, b| a.0.cmp(&b.0));

    // Print files in the requested format
    // if -l is specified, use long format; otherwise, simple format
    if options.long_format {
        print_long_format(&files, options);
    } else {
        print_simple_format(&files, options);
    }
}

// Prints files in simple format (just names)
fn print_simple_format(files: &[(String, std::path::PathBuf)], options: &LsOptions) {
    // Loops through each file to print its name
    for (name, path) in files {
        // name is a ref to a String, so we clone it to create a mutable copy
        let mut display_name = name.clone();

        // If -F flag used, adds '/' after directories and '*' after executables
        if options.classify {
            if path.is_dir() {
                display_name.push('/');
            } else if is_executable(path) {
                display_name.push('*');
            }
        }

        // Prints all names on one line with spaces, adds newline at end
        print!("{}  ", display_name);
    }

    if !files.is_empty() {
        println!();
    }
}

// Prints files in long format (detailed info)
fn print_long_format(files: &[(String, std::path::PathBuf)], options: &LsOptions) {
    // Calculate total blocks (512-byte blocks)
    let mut total_blocks = 0;
    for (_, path) in files {
        if let Ok(metadata) = path.metadata() {
            #[cfg(unix)]
            {
                // On Unix, get actual block count
                use std::os::unix::fs::MetadataExt;
                total_blocks += metadata.blocks() / 2; // Convert 512-byte blocks to 1K blocks
            }
            #[cfg(not(unix))]
            {
                // On other platforms, estimate from file size
                total_blocks += (metadata.len() + 1023) / 1024;
            }
        }
    }

    // Print total line
    println!("total {}", total_blocks);

    // Loops through each file to print detailed info
    for (name, path) in files {
        // Gets detailed metadata for each file
        let metadata = match path.metadata() {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };

        // File type and permissions
        let file_type = if metadata.is_dir() { 'd' } else { '-' };
        let permissions = get_permissions(&metadata);

        // Number of hard links (Unix only, shows 1 on other platforms)
        let nlink = get_nlink(&metadata);

        // Owner and group
        let (owner, group) = get_owner_group(&metadata);

        // File size
        let size = metadata.len();

        // Modified time - Unix ls format
        let modified = match metadata.modified() {
            Ok(time) => {
                use chrono::{DateTime, Local};
                let datetime: DateTime<Local> = time.into();
                datetime.format("%b %d %H:%M").to_string()
            }
            Err(_) => "unknown".to_string(),
        };

        // Add classifier suffix if -F is specified
        let mut display_name = name.clone();
        if options.classify {
            if metadata.is_dir() {
                display_name.push('/');
            } else if is_executable(path) {
                display_name.push('*');
            }
        }

        // Prints all info in formatted columns
        println!(
            "{}{} {:>2} {:>5} {:>5} {:>5} {} {}",
            file_type, permissions, nlink, owner, group, size, modified, display_name
        );
    }
}

fn get_permissions(metadata: &fs::Metadata) -> String {
    #[cfg(unix)]
    {
        // On Unix systems, use actual file permissions
        let mode = metadata.permissions().mode();
        format_permissions(mode)
    }

    #[cfg(windows)]
    {
        // On Windows, simulate Unix permissions based on file attributes
        let readonly = metadata.file_attributes() & 0x1 != 0;

        if metadata.is_dir() {
            if readonly {
                "r-xr-xr-x".to_string() // 555
            } else {
                "rwxr-xr-x".to_string() // 755
            }
        } else {
            if readonly {
                "r--r--r--".to_string() // 444
            } else {
                "rw-r--r--".to_string() // 644
            }
        }
    }
}

#[cfg(unix)]
fn format_permissions(mode: u32) -> String {
    // Allocate a string with capacity for 9 characters:
    let mut perms = String::with_capacity(9);

    // Build the string one character at a time using bitwise checks:
    // Owner permissions
    perms.push(if mode & 0o400 != 0 { 'r' } else { '-' }); // "Is the 0o400 bit set in mode?"
    perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });

    // Group permissions
    perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });

    // Other permissions
    perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });

    perms
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        // On Unix, check if file has execute permission for owner
        if let Ok(metadata) = path.metadata() {
            metadata.permissions().mode() & 0o100 != 0
        } else {
            false
        }
    }

    #[cfg(windows)]
    {
        // On Windows, check file extension
        if let Some(ext) = path.extension() {
            matches!(
                ext.to_str(),
                Some("exe") | Some("bat") | Some("cmd") | Some("com")
            )
        } else {
            false
        }
    }
}

fn get_nlink(_metadata: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        _metadata.nlink()
    }

    #[cfg(not(unix))]
    {
        // On non-Unix systems, return 1 as default
        1
    }
}

fn get_owner_group(_metadata: &fs::Metadata) -> (String, String) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = _metadata.uid();
        let gid = _metadata.gid();

        // Try to get username, fall back to UID
        let owner = get_username(uid).unwrap_or_else(|| uid.to_string());
        let group = get_groupname(gid).unwrap_or_else(|| gid.to_string());

        (owner, group)
    }

    #[cfg(not(unix))]
    {
        // On non-Unix systems, use placeholder
        ("user".to_string(), "group".to_string())
    }
}

#[cfg(unix)]
fn get_username(uid: u32) -> Option<String> {
    use std::ffi::CStr;
    unsafe {
        let passwd = libc::getpwuid(uid);
        if passwd.is_null() {
            None
        } else {
            let name = CStr::from_ptr((*passwd).pw_name);
            Some(name.to_string_lossy().to_string())
        }
    }
}

#[cfg(unix)]
fn get_groupname(gid: u32) -> Option<String> {
    use std::ffi::CStr;
    unsafe {
        let group = libc::getgrgid(gid);
        if group.is_null() {
            None
        } else {
            let name = CStr::from_ptr((*group).gr_name);
            Some(name.to_string_lossy().to_string())
        }
    }
}

// Helper function to list a single file in detail
fn list_file_detailed(path: &Path, options: &LsOptions) {
    let metadata = match path.metadata() {
        Ok(metadata) => metadata,
        Err(e) => {
            eprintln!("ls: cannot access '{}': {}", path.display(), e);
            return;
        }
    };
    
    let file_type = if metadata.is_dir() { 'd' } else { '-' };
    let permissions = get_permissions(&metadata);
    let nlink = get_nlink(&metadata);
    let (owner, group) = get_owner_group(&metadata);
    let size = metadata.len();
    
    let modified = match metadata.modified() {
        Ok(time) => {
            use chrono::{DateTime, Local};
            let datetime: DateTime<Local> = time.into();
            datetime.format("%b %d %H:%M").to_string()
        }
        Err(_) => "unknown".to_string(),
    };

    let mut display_name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    
    if options.classify {
        if metadata.is_dir() {
            display_name.push('/');
        } else if is_executable(path) {
            display_name.push('*');
        }
    }

    println!("{}{} {:>2} {:>5} {:>5} {:>5} {} {}", 
        file_type, permissions, nlink, owner, group, size, modified, display_name);
}
