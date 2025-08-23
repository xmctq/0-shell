# 0-Shell

A minimalist Unix-like shell implemented in Rust, designed to run core Unix commands using system calls without relying on external binaries or built-in shells like bash or sh.

## Overview

0-Shell is inspired by tools like BusyBox and provides essential shell functionality for embedded Linux environments. It implements fundamental Unix commands from scratch using Rust's standard library and system-level abstractions.

## Features

### Core Shell Functionality
- Interactive command prompt (`$ `)
- Command parsing and execution
- Graceful handling of EOF (Ctrl+D) to exit
- Built-in `exit` command

### Implemented Commands

| Command | Description | Options | Status |
|---------|-------------|---------|--------|
| `echo` | Print arguments to stdout | - | ✅ |
| `pwd` | Print current working directory | - | ✅ |
| `cd` | Change directory (supports `$HOME`) | - | ✅ |
| `ls` | List directory contents | `-l`, `-a`, `-F` | ✅ |
| `cat` | Display file contents or read from stdin | - | ✅ |
| `mkdir` | Create directories | `-p` | ✅ |
| `cp` | Copy files and directories | `-r`, `-R` | ✅ |
| `mv` | Move/rename files and directories | - | ✅ |
| `rm` | Remove files and directories | `-r`, `-R`, `-f` | ✅ |

### Command Details

#### `ls` - List Directory Contents
- `-l`: Long format with detailed file information
- `-a`: Show hidden files (starting with `.`)
- `-F`: Classify files (append `/` for directories, `*` for executables)

#### `mkdir` - Create Directories
- `-p`: Create parent directories as needed

#### `cp` - Copy Files/Directories
- `-r`, `-R`: Recursively copy directories and their contents

#### `rm` - Remove Files/Directories
- `-r`, `-R`: Recursively remove directories and their contents
- `-f`: Force removal, suppress errors for non-existent files

## Building and Running

### Prerequisites
- Rust 2024 edition or later
- Cargo (comes with Rust)

### Build
```bash
cargo build --release
```

### Run
```bash
cargo run
```

Or after building:
```bash
./target/release/0-shell
```

## Testing

### Automated Testing
Run the comprehensive test suite to verify all commands work:
```bash
./test.sh
```

This will:
- Build the shell automatically
- Test all commands (echo, pwd, ls, mkdir, cat, cp, mv, rm, cd)
- Show clear output with spacing between test sections

### Manual Testing
For interactive testing, run the shell directly:
```bash
cargo run
```

Then try commands manually:
```bash
$ echo Hello World
$ pwd
$ ls -l
$ mkdir testdir
$ cd testdir
$ exit
```

### Platform Notes
- **Linux/macOS**: Use `./test.sh` and `./target/release/0-shell`
- **Windows**: Use `./test.sh` in WSL or Git Bash, or run `target\release\0-shell.exe` directly
- **WSL**: The test script automatically uses `0-shell.exe` for compatibility

## Usage Examples

```bash
$ ./0-shell
$ pwd
/home/user/projects/0-shell
$ mkdir test_dir
$ cd test_dir
$ echo "Hello World" > hello.txt
$ cat hello.txt
Hello World
$ ls -la
drwxr-xr-x    2 user  group        64 Feb  5 10:30 .
drwxr-xr-x    3 user  group        96 Feb  5 10:29 ..
-rw-r--r--    1 user  group        12 Feb  5 10:30 hello.txt
$ cp hello.txt backup.txt
$ mv backup.txt hello_backup.txt
$ rm hello.txt
$ ls
hello_backup.txt
$ cd ..
$ rm -r test_dir
$ exit
```

## Architecture

The shell is organized into several modules:

- `main.rs`: Entry point
- `shell.rs`: Main shell loop and user interaction
- `parser.rs`: Command line parsing
- `commands/`: Individual command implementations
  - `mod.rs`: Command dispatcher
  - Individual command files (`echo.rs`, `pwd.rs`, etc.)

## Error Handling

The shell provides Unix-standard error messages:
- Invalid commands: `Command '<name>' not found`
- File operations: Standard Unix error messages (e.g., `No such file or directory`)
- Command-specific errors with proper formatting

## Cross-Platform Considerations

- **File permissions**: Properly handled on Unix systems, simulated on Windows
- **Path handling**: Uses Rust's cross-platform `Path` utilities
- **Executable detection**: Platform-specific logic for Unix permissions vs. Windows file extensions

## Limitations

Current limitations (matching project requirements):
- No piping (`|`)
- No redirection (`>`, `<`)
- No globbing (`*`)
- No command chaining (`;`)
- Basic command syntax only

## Development

### Adding New Commands

1. Create a new file in `src/commands/` (e.g., `newcommand.rs`)
2. Implement the `execute(args: Vec<String>)` function
3. Add the module declaration in `src/commands/mod.rs`
4. Add the command to the match statement in the dispatcher

### Testing

The shell can be tested by building and running interactively, or by using standard Unix command behaviors as a reference.

## License

This project is part of a learning exercise and follows standard educational use guidelines.