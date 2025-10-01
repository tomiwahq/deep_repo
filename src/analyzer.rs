use crate::config::Config;
use crate::data::{ContentChunk, FileRecord, FrameworkInfo};
use anyhow::Result;
use base64::{engine::general_purpose, Engine as _};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

pub struct FileAnalyzer {
    config: Config,
    language_map: HashMap<String, String>,
}

impl FileAnalyzer {
    pub fn new(config: Config) -> Self {
        let mut language_map = HashMap::new();

        // Common file extensions to language mapping
        let extensions = [
            ("rs", "Rust"),
            ("py", "Python"),
            ("js", "JavaScript"),
            ("ts", "TypeScript"),
            ("jsx", "JavaScript"),
            ("tsx", "TypeScript"),
            ("java", "Java"),
            ("kt", "Kotlin"),
            ("go", "Go"),
            ("cpp", "C++"),
            ("c", "C"),
            ("h", "C"),
            ("hpp", "C++"),
            ("cs", "C#"),
            ("php", "PHP"),
            ("rb", "Ruby"),
            ("swift", "Swift"),
            ("scala", "Scala"),
            ("r", "R"),
            ("m", "Objective-C"),
            ("mm", "Objective-C++"),
            ("sh", "Shell"),
            ("bash", "Bash"),
            ("zsh", "Zsh"),
            ("fish", "Fish"),
            ("ps1", "PowerShell"),
            ("bat", "Batch"),
            ("cmd", "Batch"),
            ("html", "HTML"),
            ("htm", "HTML"),
            ("css", "CSS"),
            ("scss", "SCSS"),
            ("sass", "Sass"),
            ("less", "Less"),
            ("xml", "XML"),
            ("yaml", "YAML"),
            ("yml", "YAML"),
            ("json", "JSON"),
            ("toml", "TOML"),
            ("ini", "INI"),
            ("cfg", "Config"),
            ("conf", "Config"),
            ("sql", "SQL"),
            ("md", "Markdown"),
            ("txt", "Text"),
            ("log", "Log"),
            ("dockerfile", "Dockerfile"),
            ("Dockerfile", "Dockerfile"),
            ("makefile", "Makefile"),
            ("Makefile", "Makefile"),
        ];

        for (ext, lang) in extensions.iter() {
            language_map.insert(ext.to_string(), lang.to_string());
        }

        Self {
            config,
            language_map,
        }
    }

    pub fn analyze_file(&self, path: &Path) -> Result<FileRecord> {
        let mut record = FileRecord::new(
            path.to_string_lossy().to_string(),
            path.to_string_lossy().to_string(),
        );

        // Get file metadata
        let metadata = fs::metadata(path)?;
        record.size = metadata.len();
        record.mtime = DateTime::from_timestamp(
            metadata
                .modified()?
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64,
            0,
        )
        .unwrap_or_else(Utc::now);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            record.mode = format!("{:o}", metadata.permissions().mode() & 0o777);
        }
        #[cfg(not(unix))]
        {
            record.mode = "unknown".to_string();
        }

        // Check if file should be skipped based on size
        if let Some(max_size) = self.config.max_file_size {
            if record.size > max_size {
                record.notes.push(format!(
                    "Skipped: file size {} exceeds limit {}",
                    record.size, max_size
                ));
                return Ok(record);
            }
        }

        // Read file content for analysis
        let content = self.read_file_content(path)?;
        record.is_binary = self.is_binary(&content);

        // Skip binary files if only_text is enabled
        if self.config.only_text && record.is_binary {
            record.notes.push("Skipped: binary file".to_string());
            return Ok(record);
        }

        // Compute hash
        record.sha256 = self.compute_hash(&content).to_string();

        // Detect language
        if self.config.detect_languages {
            record.language = self.detect_language(path, &content);
        }

        // Count lines for text files
        if !record.is_binary {
            let content_str = String::from_utf8_lossy(&content);
            record.lines = Some(content_str.lines().count());
        }

        // Read content if not skipped
        if !self.config.skip_content {
            if let Some(sample_bytes) = self.config.sample_bytes {
                let sample = if content.len() > sample_bytes {
                    &content[..sample_bytes]
                } else {
                    &content
                };

                if record.is_binary {
                    record.content = Some(general_purpose::STANDARD.encode(sample));
                    record.notes.push("Content base64 encoded".to_string());
                } else {
                    record.content = Some(String::from_utf8_lossy(sample).to_string());
                    if content.len() > sample_bytes {
                        record
                            .notes
                            .push(format!("Content truncated to {} bytes", sample_bytes));
                    }
                }
            } else {
                if record.is_binary {
                    record.content = Some(general_purpose::STANDARD.encode(&content));
                    record.notes.push("Content base64 encoded".to_string());
                } else {
                    record.content = Some(String::from_utf8_lossy(&content).to_string());
                }
            }

            // Create content chunks if requested
            if !record.is_binary && self.config.chunk_size > 0 {
                record.content_chunked = Some(self.create_content_chunks(&content));
            }
        }

        // Detect frameworks and dependencies
        if self.config.detect_deps {
            record.detected_frameworks = self.detect_frameworks(path, &content);
            record.extracted_metadata = self.extract_metadata(path, &content);
        }

        Ok(record)
    }

    fn read_file_content(&self, path: &Path) -> Result<Vec<u8>> {
        let mut file = fs::File::open(path)?;
        let mut content = Vec::new();

        if let Some(sample_bytes) = self.config.sample_bytes {
            let mut buffer = vec![0; sample_bytes];
            let bytes_read = file.read(&mut buffer)?;
            content = buffer[..bytes_read].to_vec();
        } else {
            file.read_to_end(&mut content)?;
        }

        Ok(content)
    }

    fn is_binary(&self, content: &[u8]) -> bool {
        // Check for NUL bytes or high percentage of non-UTF-8 characters
        if content.len() > 4096 {
            let sample = &content[..4096];
            sample.contains(&0) || String::from_utf8(sample.to_vec()).is_err()
        } else {
            content.contains(&0) || String::from_utf8(content.to_vec()).is_err()
        }
    }

    fn compute_hash(&self, content: &[u8]) -> String {
        match self.config.hash {
            crate::config::HashAlgorithm::Sha256 => {
                let mut hasher = Sha256::new();
                hasher.update(content);
                format!("{:x}", hasher.finalize())
            }
            crate::config::HashAlgorithm::Sha1 => {
                use sha1::{Digest, Sha1};
                let mut hasher = Sha1::new();
                hasher.update(content);
                format!("{:x}", hasher.finalize())
            }
        }
    }

    fn detect_language(&self, path: &Path, content: &[u8]) -> Option<String> {
        // Try extension first
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            if let Some(lang) = self.language_map.get(ext) {
                return Some(lang.clone());
            }
        }

        // Try shebang
        if let Ok(content_str) = String::from_utf8(content.to_vec()) {
            if let Some(first_line) = content_str.lines().next() {
                if first_line.starts_with("#!") {
                    return self.detect_language_from_shebang(first_line);
                }
            }
        }

        None
    }

    fn detect_language_from_shebang(&self, shebang: &str) -> Option<String> {
        let shebang_lower = shebang.to_lowercase();
        if shebang_lower.contains("python") {
            Some("Python".to_string())
        } else if shebang_lower.contains("node") {
            Some("JavaScript".to_string())
        } else if shebang_lower.contains("ruby") {
            Some("Ruby".to_string())
        } else if shebang_lower.contains("perl") {
            Some("Perl".to_string())
        } else if shebang_lower.contains("bash") {
            Some("Bash".to_string())
        } else if shebang_lower.contains("sh") {
            Some("Shell".to_string())
        } else {
            None
        }
    }

    fn create_content_chunks(&self, content: &[u8]) -> Vec<ContentChunk> {
        let content_str = String::from_utf8_lossy(content);
        let lines: Vec<&str> = content_str.lines().collect();
        let mut chunks = Vec::new();

        for (i, chunk_lines) in lines.chunks(self.config.chunk_size).enumerate() {
            let start_line = i * self.config.chunk_size + 1;
            let end_line = start_line + chunk_lines.len() - 1;
            let text = chunk_lines.join("\n");

            chunks.push(ContentChunk {
                index: i,
                start_line,
                end_line,
                text,
            });
        }

        chunks
    }

    fn detect_frameworks(&self, path: &Path, content: &[u8]) -> Vec<String> {
        let mut frameworks = Vec::new();
        let content_str = String::from_utf8_lossy(content);

        // Detect based on file name
        if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
            match file_name {
                "Cargo.toml" => frameworks.push("Rust".to_string()),
                "package.json" => frameworks.push("Node.js".to_string()),
                "composer.json" => frameworks.push("PHP".to_string()),
                "requirements.txt" => frameworks.push("Python".to_string()),
                "go.mod" => frameworks.push("Go".to_string()),
                "pom.xml" => frameworks.push("Maven".to_string()),
                "build.gradle" => frameworks.push("Gradle".to_string()),
                _ => {}
            }
        }

        // Detect based on content patterns
        if content_str.contains("actix-web") {
            frameworks.push("Actix Web".to_string());
        }
        if content_str.contains("rocket") {
            frameworks.push("Rocket".to_string());
        }
        if content_str.contains("express") {
            frameworks.push("Express.js".to_string());
        }
        if content_str.contains("react") {
            frameworks.push("React".to_string());
        }
        if content_str.contains("vue") {
            frameworks.push("Vue.js".to_string());
        }
        if content_str.contains("angular") {
            frameworks.push("Angular".to_string());
        }
        if content_str.contains("django") {
            frameworks.push("Django".to_string());
        }
        if content_str.contains("flask") {
            frameworks.push("Flask".to_string());
        }
        if content_str.contains("laravel") {
            frameworks.push("Laravel".to_string());
        }

        frameworks
    }

    fn extract_metadata(&self, path: &Path, content: &[u8]) -> HashMap<String, serde_json::Value> {
        let mut metadata = HashMap::new();
        let content_str = String::from_utf8_lossy(content);

        // Parse Cargo.toml
        if path.file_name().and_then(|s| s.to_str()) == Some("Cargo.toml") {
            if let Ok(cargo_toml) = toml::from_str::<toml::Value>(&content_str) {
                metadata.insert(
                    "cargo".to_string(),
                    serde_json::to_value(cargo_toml).unwrap_or_default(),
                );
            }
        }

        // Parse package.json
        if path.file_name().and_then(|s| s.to_str()) == Some("package.json") {
            if let Ok(package_json) = serde_json::from_str::<serde_json::Value>(&content_str) {
                metadata.insert("package".to_string(), package_json);
            }
        }

        // Parse composer.json
        if path.file_name().and_then(|s| s.to_str()) == Some("composer.json") {
            if let Ok(composer_json) = serde_json::from_str::<serde_json::Value>(&content_str) {
                metadata.insert("composer".to_string(), composer_json);
            }
        }

        metadata
    }
}

pub fn detect_dependencies(repo_path: &Path) -> Result<Vec<FrameworkInfo>> {
    let mut frameworks = Vec::new();

    // Check for Cargo.toml
    let cargo_path = repo_path.join("Cargo.toml");
    if cargo_path.exists() {
        if let Ok(content) = fs::read_to_string(&cargo_path) {
            if let Ok(cargo_toml) = toml::from_str::<toml::Value>(&content) {
                if let Some(package) = cargo_toml.get("package") {
                    if let Some(name) = package.get("name").and_then(|v| v.as_str()) {
                        let version = package
                            .get("version")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        frameworks.push(FrameworkInfo {
                            name: name.to_string(),
                            version,
                            file: "Cargo.toml".to_string(),
                        });
                    }
                }
            }
        }
    }

    // Check for package.json
    let package_path = repo_path.join("package.json");
    if package_path.exists() {
        if let Ok(content) = fs::read_to_string(&package_path) {
            if let Ok(package_json) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(name) = package_json.get("name").and_then(|v| v.as_str()) {
                    let version = package_json
                        .get("version")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    frameworks.push(FrameworkInfo {
                        name: name.to_string(),
                        version,
                        file: "package.json".to_string(),
                    });
                }
            }
        }
    }

    Ok(frameworks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_language_detection() {
        let config = Config {
            repo: std::path::PathBuf::from("."),
            out: std::path::PathBuf::from("test.jsonl.gz"),
            format: crate::config::OutputFormat::Jsonl,
            compress: true,
            respect_gitignore: true,
            exclude: vec![],
            exclude_from: None,
            include: vec![],
            max_file_size: None,
            sample_bytes: None,
            chunk_size: 1000,
            parallelism: 1,
            detect_languages: true,
            detect_deps: true,
            hash: crate::config::HashAlgorithm::Sha256,
            redact_sensitive: false,
            skip_content: true,
            only_text: false,
            verbose: false,
            quiet: true,
            config: None,
        };

        let analyzer = FileAnalyzer::new(config);

        // Test extension-based detection
        assert_eq!(
            analyzer.detect_language(Path::new("test.rs"), b"fn main() {}"),
            Some("Rust".to_string())
        );
        assert_eq!(
            analyzer.detect_language(Path::new("test.py"), b"print('hello')"),
            Some("Python".to_string())
        );
        assert_eq!(
            analyzer.detect_language(Path::new("test.js"), b"console.log('hello')"),
            Some("JavaScript".to_string())
        );

        // Test shebang detection
        assert_eq!(
            analyzer.detect_language(
                Path::new("script"),
                b"#!/usr/bin/env python3\nprint('hello')"
            ),
            Some("Python".to_string())
        );
        assert_eq!(
            analyzer.detect_language(
                Path::new("script"),
                b"#!/usr/bin/env node\nconsole.log('hello')"
            ),
            Some("JavaScript".to_string())
        );
    }

    #[test]
    fn test_binary_detection() {
        let config = Config {
            repo: std::path::PathBuf::from("."),
            out: std::path::PathBuf::from("test.jsonl.gz"),
            format: crate::config::OutputFormat::Jsonl,
            compress: true,
            respect_gitignore: true,
            exclude: vec![],
            exclude_from: None,
            include: vec![],
            max_file_size: None,
            sample_bytes: None,
            chunk_size: 1000,
            parallelism: 1,
            detect_languages: true,
            detect_deps: true,
            hash: crate::config::HashAlgorithm::Sha256,
            redact_sensitive: false,
            skip_content: true,
            only_text: false,
            verbose: false,
            quiet: true,
            config: None,
        };

        let analyzer = FileAnalyzer::new(config);

        // Text content should not be binary
        assert!(!analyzer.is_binary(b"Hello, world!\nThis is text."));

        // Content with NUL bytes should be binary
        assert!(analyzer.is_binary(b"Hello\x00world"));

        // Invalid UTF-8 should be binary
        assert!(analyzer.is_binary(b"\xff\xfe\x00\x00"));
    }

    #[test]
    fn test_content_chunking() {
        let config = Config {
            repo: std::path::PathBuf::from("."),
            out: std::path::PathBuf::from("test.jsonl.gz"),
            format: crate::config::OutputFormat::Jsonl,
            compress: true,
            respect_gitignore: true,
            exclude: vec![],
            exclude_from: None,
            include: vec![],
            max_file_size: None,
            sample_bytes: None,
            chunk_size: 3, // Small chunk size for testing
            parallelism: 1,
            detect_languages: true,
            detect_deps: true,
            hash: crate::config::HashAlgorithm::Sha256,
            redact_sensitive: false,
            skip_content: true,
            only_text: false,
            verbose: false,
            quiet: true,
            config: None,
        };

        let analyzer = FileAnalyzer::new(config);

        let content = b"Line 1\nLine 2\nLine 3\nLine 4\nLine 5";
        let chunks = analyzer.create_content_chunks(content);

        assert_eq!(chunks.len(), 2); // 5 lines with chunk_size=3 should create 2 chunks
        assert_eq!(chunks[0].index, 0);
        assert_eq!(chunks[0].start_line, 1);
        assert_eq!(chunks[0].end_line, 3);
        assert_eq!(chunks[0].text, "Line 1\nLine 2\nLine 3");

        assert_eq!(chunks[1].index, 1);
        assert_eq!(chunks[1].start_line, 4);
        assert_eq!(chunks[1].end_line, 5);
        assert_eq!(chunks[1].text, "Line 4\nLine 5");
    }
}
