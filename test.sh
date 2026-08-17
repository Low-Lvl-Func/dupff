#!/bin/bash

# Exit on error
set -e

echo "Creating test environment..."
TEST_DIR="test_folder"
rm -rf "$TEST_DIR"
mkdir -p "$TEST_DIR"

# Create some unique files
echo "Hello World" > "$TEST_DIR/file1.txt"
echo "Rust is awesome" > "$TEST_DIR/file2.txt"
echo "This is a unique file" > "$TEST_DIR/file3.txt"

# Create duplicates
echo "Creating duplicate files..."
cp "$TEST_DIR/file1.txt" "$TEST_DIR/file1_dup.txt"
cp "$TEST_DIR/file2.txt" "$TEST_DIR/file2_dup.txt"

# Create a subdirectory with more duplicates
mkdir -p "$TEST_DIR/sub_folder"
cp "$TEST_DIR/file1.txt" "$TEST_DIR/sub_folder/file1_dup_nested.txt"
echo "Another unique file" > "$TEST_DIR/sub_folder/file4.txt"

echo ""
echo "Test environment created in '$TEST_DIR'."
echo "Running dupff..."
echo "----------------------------------------"

# Run the app
cargo run -- "$TEST_DIR"

echo "----------------------------------------"
echo "Test complete."
