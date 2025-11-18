# Write to File WASM Module

A WebAssembly module for writing plain text content to files on the filesystem. Built with Rust.

## Prerequisites

- wasmtime (install with `brew install wasmtime` on macOS, or download from [wasmtime.dev](https://wasmtime.dev/))
- Rust with nightly toolchain

## Quick Start

1. Install wasmtime: `brew install wasmtime`
2. Build the WASM module: `cargo +nightly component build --release`
3. Run a test: `echo '["/path/to/file.txt", "Hello World"]' | wasmtime -S cli --dir /path/to/directory ./target/wasm32-wasip1/release/write-to-file.wasm`

## Building

```bash
cargo +nightly component build --release
```

## Usage

### With wasmtime (Simplified Array Format)

```bash
echo '["/absolute/path/to/file.txt", "Hello World"]' \
  | wasmtime -S cli --dir /path/to/directory ./target/wasm32-wasip1/release/write-to-file.wasm
```

### Writing text content

```bash
echo '["/Users/username/Documents/example.txt", "This is plain text content"]' \
  | wasmtime -S cli --dir /Users/username/Documents ./target/wasm32-wasip1/release/write-to-file.wasm
```

### Creating nested directories

The module automatically creates parent directories if they don't exist:

```bash
echo '["/Users/username/projects/new/file.txt", "Content"]' \
  | wasmtime -S cli --dir /Users/username ./target/wasm32-wasip1/release/write-to-file.wasm
```

## Input Format

The module expects a simplified JSON array:
- **Position 0**: `"/absolute/path/to/file"` - Absolute file path to write (required, string)
- **Position 1**: `"content"` - Content to write as plain text (required, string)

Example:
```json
[
  "/Users/username/Documents/example.txt",
  "Hello World"
]
```

## Output Format

Returns a simplified JSON array:
- **Position 0**: `{"path": "/path/to/file", "size": 1234, "written": true}` - Write operation result

Example:
```json
[
  {
    "path": "/Users/username/Documents/example.txt",
    "size": 11,
    "written": true
  }
]
```

## Error Handling

If the file cannot be written, the module outputs an error to stderr:

```json
[
  {
    "error": "Permission denied (os error 13)"
  }
]
```

Common error scenarios:
- Missing file path or content
- Permission denied
- Invalid file path
- Disk full

## Implementation Notes

This is a pure WebAssembly module built with Rust:
- **File system access** - uses WASI filesystem interfaces for file writing
- **Rust implementation** - compiled to WebAssembly for cross-platform execution
- **wasmtime execution** - requires wasmtime runtime with filesystem support (`-S cli` flag and `--dir` to mount directories)
- **JSON I/O** - reads JSON from stdin, outputs results to stdout
- **Directory creation** - automatically creates parent directories if they don't exist
- **Text files** - writes plain text content to files

The module outputs results in the format: `::starthub:state::{json}` for integration with the StarHub platform.

## Use Cases

- **Text files**: Write configuration files, logs, or any text content
- **File generation**: Create files programmatically in workflows
- **Data persistence**: Save output from other actions to disk

## Security Considerations

- The module requires explicit filesystem write permissions
- Only files within the mounted directory (via `--dir`) can be written
- Parent directories are created automatically - ensure proper path validation in your workflow

