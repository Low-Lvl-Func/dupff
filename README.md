# dupff

A duplicate file finder using blake3 hashing, walkdir crate for fast fs traversal (along with `std::fs::File` and `BufReader`) in Rust.

## Prerequisites

Rust is not installed globally on the system; it runs within a devbox environment. Ensure you prefix standard cargo commands with `devbox run` or run them inside a `devbox shell`.

## Usage Instructions

### Compile
To compile the project, run:
```bash
devbox run cargo build
```
Or for a release build:
```bash
devbox run cargo build --release
```

### Run
To run the app, provide the target folder as a command-line argument:
```bash
devbox run cargo run -- <path_to_target_folder>
```
Example:
```bash
devbox run cargo run -- ./test_folder
```

### Clean Build
To clean the build artifacts, run:
```bash
devbox run cargo clean
```

## Testing
You can generate a test directory containing files and duplicates by running the test script provided:
```bash
./test.sh
```
This script will create a `test_folder`, populate it with duplicates, and automatically run `dupff` against it to show the duplicates found.