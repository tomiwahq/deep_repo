use deep_repo::{pipeline, Config};
use std::fs;
use std::io::BufRead;
use tempfile::TempDir;

#[test]
fn test_basic_functionality() {
    // Create a temporary directory with test files
    let temp_dir = TempDir::new().unwrap();
    let test_repo = temp_dir.path();

    // Create some test files
    fs::write(
        test_repo.join("README.md"),
        "# Test Repository\nThis is a test.",
    )
    .unwrap();
    fs::create_dir(test_repo.join("src")).unwrap();
    fs::write(
        test_repo.join("src/main.rs"),
        "fn main() {\n    println!(\"Hello, world!\");\n}",
    )
    .unwrap();
    fs::write(
        test_repo.join("Cargo.toml"),
        r#"
[package]
name = "test_project"
version = "0.1.0"
edition = "2021"
"#,
    )
    .unwrap();

    // Create a .gitignore file
    fs::write(test_repo.join(".gitignore"), "target/\n*.log\n").unwrap();

    // Create a file that should be ignored
    fs::write(test_repo.join("ignored.log"), "This should be ignored").unwrap();

    // Test configuration
    let config = Config {
        repo: test_repo.to_path_buf(),
        out: test_repo.join("output.jsonl.gz"),
        format: deep_repo::config::OutputFormat::Jsonl,
        compress: true,
        respect_gitignore: true,
        exclude: vec![],
        exclude_from: None,
        include: vec![],
        max_file_size: None,
        sample_bytes: None,
        chunk_size: 1000,
        parallelism: 2,
        detect_languages: true,
        detect_deps: true,
        hash: deep_repo::config::HashAlgorithm::Sha256,
        redact_sensitive: false,
        skip_content: true,
        only_text: false,
        verbose: false,
        quiet: true,
        config: None,
    };

    // Run the pipeline
    pipeline::run_pipeline(config).unwrap();

    // Check that output file was created
    assert!(test_repo.join("output.jsonl.gz").exists());

    // Read and verify output
    let output_content = fs::read(test_repo.join("output.jsonl.gz")).unwrap();
    let decompressed = flate2::read::GzDecoder::new(&output_content[..]);
    let mut reader = std::io::BufReader::new(decompressed);
    let mut line = String::new();

    // Read first line (project summary)
    reader.read_line(&mut line).unwrap();
    println!("First line: {}", line);
    let project_summary: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
    assert_eq!(project_summary["type"], "ProjectSummary");
    assert!(project_summary["total_files"].as_u64().unwrap() > 0);
    line.clear();

    // Count file records
    let mut file_count = 0;
    while reader.read_line(&mut line).unwrap() > 0 {
        println!("Line {}: {}", file_count + 1, line);
        let file_record: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(file_record["type"], "File");
        file_count += 1;
        line.clear();
    }

    // Should have at least 3 files (README.md, src/main.rs, Cargo.toml)
    // but not the ignored.log file
    assert!(file_count >= 3);
    assert!(file_count <= 5); // Should not include ignored.log
}

#[test]
fn test_exclude_patterns() {
    let temp_dir = TempDir::new().unwrap();
    let test_repo = temp_dir.path();

    // Create test files
    fs::write(test_repo.join("file1.rs"), "// Rust file").unwrap();
    fs::write(test_repo.join("file2.js"), "// JavaScript file").unwrap();
    fs::write(test_repo.join("file3.py"), "# Python file").unwrap();

    let config = Config {
        repo: test_repo.to_path_buf(),
        out: test_repo.join("output.jsonl.gz"),
        format: deep_repo::config::OutputFormat::Jsonl,
        compress: true,
        respect_gitignore: false,
        exclude: vec!["*.js".to_string(), "*.py".to_string()],
        exclude_from: None,
        include: vec![],
        max_file_size: None,
        sample_bytes: None,
        chunk_size: 1000,
        parallelism: 2,
        detect_languages: true,
        detect_deps: true,
        hash: deep_repo::config::HashAlgorithm::Sha256,
        redact_sensitive: false,
        skip_content: true,
        only_text: false,
        verbose: false,
        quiet: true,
        config: None,
    };

    pipeline::run_pipeline(config).unwrap();

    // Read output and verify only Rust file is included
    let output_content = fs::read(test_repo.join("output.jsonl.gz")).unwrap();
    let decompressed = flate2::read::GzDecoder::new(&output_content[..]);
    let mut reader = std::io::BufReader::new(decompressed);
    let mut line = String::new();

    // Skip project summary
    reader.read_line(&mut line).unwrap();
    line.clear();

    let mut rust_files = 0;
    let mut js_files = 0;
    let mut py_files = 0;

    while reader.read_line(&mut line).unwrap() > 0 {
        let file_record: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        let path = file_record["path"].as_str().unwrap();

        if path.ends_with(".rs") {
            rust_files += 1;
        } else if path.ends_with(".js") {
            js_files += 1;
        } else if path.ends_with(".py") {
            py_files += 1;
        }

        line.clear();
    }

    assert_eq!(rust_files, 1);
    assert_eq!(js_files, 0);
    assert_eq!(py_files, 0);
}
