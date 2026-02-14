/// Clear command - clears the terminal screen
pub fn execute(_args: Vec<String>) {
    // Use ANSI escape codes to clear screen and move cursor to top-left
    // This works on Unix/Linux/Mac and modern Windows (Windows 10+)
    print!("\x1B[2J\x1B[1;1H");
    
    // Flush to ensure it's displayed immediately
    use std::io::{self, Write};
    let _ = io::stdout().flush();
}