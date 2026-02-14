use std::fs::OpenOptions;

/// Touch command - creates an empty file or updates timestamp
pub fn execute(args: Vec<String>) {
    if args.is_empty() {
        eprintln!("touch: missing file operand");
        return;
    }

    for file_path in args {
        if let Err(e) = OpenOptions::new()
            .create(true)
            .write(true)
            .open(&file_path)
        {
            eprintln!("touch: cannot touch '{}': {}", file_path, e);
        }
    }
}