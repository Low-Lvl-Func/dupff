use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufReader, Read};
use walkdir::WalkDir;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <target_folder>", args[0]);
        std::process::exit(1);
    }

    let target_folder = &args[1];

    // Group files by size first to avoid unnecessary hashing
    let mut size_map: HashMap<u64, Vec<String>> = HashMap::new();

    for entry in WalkDir::new(target_folder)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                let size = metadata.len();
                size_map
                    .entry(size)
                    .or_default()
                    .push(entry.path().display().to_string());
            }
        }
    }

    let mut hash_map: HashMap<blake3::Hash, Vec<String>> = HashMap::new();

    for (_size, paths) in size_map {
        if paths.len() > 1 {
            for path in paths {
                if let Ok(hash) = hash_file(&path) {
                    hash_map.entry(hash).or_default().push(path);
                }
            }
        }
    }

    let mut found_duplicates = false;
    for (hash, paths) in hash_map {
        if paths.len() > 1 {
            found_duplicates = true;
            println!("Duplicates with hash {}:", hash.to_hex());
            for path in paths {
                println!("  - {}", path);
            }
        }
    }

    if !found_duplicates {
        println!("No duplicate files found.");
    }
}

fn hash_file(path: &str) -> std::io::Result<blake3::Hash> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0; 8192];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hasher.finalize())
}
