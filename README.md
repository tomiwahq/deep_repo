# Deep Repo - Repository Context Extractor

A fast, memory-efficient Rust CLI tool that walks a code repository and produces a single output file containing metadata and optionally contents for every file. Designed for LLM analysis and repository understanding.

## Features

- **Fast & Memory Efficient**: Streams results, never holds entire repo in memory
- **Respects .gitignore**: Automatically excludes ignored files and directories
- **Multiple Output Formats**: NDJSON (gzipped), JSON, or SQLite
- **Language Detection**: Automatic detection based on file extensions and shebangs
- **Dependency Analysis**: Extracts framework and dependency information
- **Content Chunking**: Splits large files into manageable chunks
- **Parallel Processing**: Multi-threaded analysis for speed
- **Flexible Filtering**: Include/exclude patterns, size limits, content sampling

## Installation

### From Source

```bash
git clone <repository-url>
cd deep_repo
cargo build --release
```

The binary will be available at `target/release/deep_repo`.

### Cross-compilation

For cross-platform builds, use `cross`:

```bash
cargo install cross
cross build --release --target x86_64-unknown-linux-gnu
```

## Usage

### Basic Usage

```bash
# Analyze current directory
./deep_repo

# Analyze specific repository
./deep_repo --repo /path/to/repo

# Output to specific file
./deep_repo --out my-repo-context.jsonl.gz

# Skip content, metadata only
./deep_repo --skip-content

# Include only specific file types
./deep_repo --include "*.rs" --include "*.toml"
```

### Advanced Options

```bash
# Custom parallelism and file size limits
./deep_repo --parallelism 8 --max-file-size 1048576

# Sample only first 1KB of each file
./deep_repo --sample-bytes 1024

# Exclude specific patterns
./deep_repo --exclude "*.log" --exclude "target/"

# Different output formats
./deep_repo --format json --out repo.json
./deep_repo --format sqlite --out repo.db

# Disable compression
./deep_repo --no-compress
```

### Configuration File

Create a `repo-extractor.yml` file:

```yaml
repo: "."
out: "output.jsonl.gz"
format: "jsonl"
compress: true
respect_gitignore: true
exclude:
  - "*.log"
  - "target/"
  - "node_modules/"
max_file_size: 1048576
sample_bytes: 1024
chunk_size: 1000
parallelism: 4
detect_languages: true
detect_deps: true
skip_content: false
only_text: false
```

Then run:
```bash
./deep_repo --config repo-extractor.yml
```

## Output Format

### NDJSON (Default)

Each line is a separate JSON object:

```json
{"type":"ProjectSummary","repo_root":".","project_name":"myrepo","total_files":1234,"total_bytes":12345678,"languages":{"Rust":432,"JavaScript":321},"frameworks":[{"name":"actix-web","version":"4.0.0"}],"top_level_files":["Cargo.toml","package.json"],"generated_at":"2025-10-01T12:34:56Z"}
{"type":"File","path":"src/lib.rs","rel_path":"src/lib.rs","size":4321,"mode":"100644","mtime":"2025-10-01T10:00:00Z","sha256":"...","is_binary":false,"language":"Rust","detected_frameworks":["rocket"],"lines":200,"content":"...","content_chunked":[{"index":0,"start_line":1,"end_line":50,"text":"..."}],"notes":[],"extracted_metadata":{"cargo":{"package_name":"x"}}}
```

### JSON Format

Single JSON object with project summary and files array:

```json
{
  "project_summary": { ... },
  "files": [ ... ]
}
```

### SQLite Format

Two tables:
- `project_summary`: Repository-level metadata
- `files`: Individual file records

## Command Line Options

| Option | Description | Default |
|--------|-------------|---------|
| `--repo <PATH>` | Repository path to analyze | `.` |
| `--out <PATH>` | Output file path | `repo-context.jsonl.gz` |
| `--format <FORMAT>` | Output format (json, jsonl, sqlite) | `jsonl` |
| `--compress` | Enable gzip compression | `true` |
| `--respect-gitignore` | Respect .gitignore files | `true` |
| `--exclude <PATTERN>` | Exclude patterns (repeatable) | - |
| `--exclude-from <FILE>` | Exclude patterns from file | - |
| `--include <PATTERN>` | Include patterns (whitelist) | - |
| `--max-file-size <BYTES>` | Maximum file size in bytes | - |
| `--sample-bytes <BYTES>` | Sample only first N bytes | - |
| `--chunk-size <LINES>` | Chunk size for content splitting | `1000` |
| `--parallelism <N>` | Maximum worker threads | CPU count |
| `--detect-languages` | Detect programming languages | `true` |
| `--detect-deps` | Detect dependencies and frameworks | `true` |
| `--hash <ALGORITHM>` | Hash algorithm (sha256, sha1) | `sha256` |
| `--redact-sensitive` | Redact sensitive information | `false` |
| `--skip-content` | Skip file content (metadata only) | `false` |
| `--only-text` | Only process text files | `false` |
| `--verbose` | Verbose output | `false` |
| `--quiet` | Quiet output | `false` |
| `--config <FILE>` | Configuration file | - |

## Supported Languages

The tool automatically detects programming languages based on file extensions and shebangs:

- **Rust** (.rs)
- **Python** (.py, #!/usr/bin/env python*)
- **JavaScript** (.js, .jsx, #!/usr/bin/env node)
- **TypeScript** (.ts, .tsx)
- **Java** (.java)
- **Go** (.go)
- **C/C++** (.c, .cpp, .h, .hpp)
- **C#** (.cs)
- **PHP** (.php)
- **Ruby** (.rb, #!/usr/bin/env ruby)
- **Swift** (.swift)
- **Kotlin** (.kt)
- **Scala** (.scala)
- **R** (.r)
- **Shell** (.sh, .bash, .zsh, .fish, #!/bin/*)
- **PowerShell** (.ps1)
- **HTML** (.html, .htm)
- **CSS** (.css, .scss, .sass, .less)
- **XML** (.xml)
- **YAML** (.yaml, .yml)
- **JSON** (.json)
- **TOML** (.toml)
- **Markdown** (.md)
- **Dockerfile** (Dockerfile, .dockerfile)
- **Makefile** (Makefile, makefile)

## Dependency Detection

The tool automatically detects frameworks and dependencies from:

- **Rust**: Cargo.toml, Cargo.lock
- **Node.js**: package.json, package-lock.json, pnpm-lock.yaml, yarn.lock
- **PHP**: composer.json, composer.lock
- **Python**: pyproject.toml, requirements.txt, Pipfile
- **Go**: go.mod
- **Java**: pom.xml, build.gradle

## Performance

- **Memory Usage**: Constant memory usage regardless of repository size
- **Speed**: Parallel processing with configurable worker threads
- **Large Files**: Configurable size limits and content sampling
- **Streaming**: Output is streamed as files are processed

## Examples

### Basic Repository Analysis

```bash
# Analyze current directory
./deep_repo

# Analyze specific repository with custom output
./deep_repo --repo /path/to/my-project --out analysis.jsonl.gz
```

### Metadata Only Analysis

```bash
# Skip file content for faster analysis
./deep_repo --skip-content --out metadata-only.jsonl.gz
```

### Language-Specific Analysis

```bash
# Analyze only Rust files
./deep_repo --include "*.rs" --include "Cargo.toml" --include "Cargo.lock"

# Exclude test files
./deep_repo --exclude "*_test.rs" --exclude "tests/"
```

### Large Repository Analysis

```bash
# Limit file size and sample content
./deep_repo --max-file-size 1048576 --sample-bytes 1024 --parallelism 16
```

### Database Output

```bash
# Generate SQLite database for querying
./deep_repo --format sqlite --out repo.db

# Query the database
sqlite3 repo.db "SELECT path, language, lines FROM files WHERE language = 'Rust';"
```

## Development

### Building

```bash
cargo build
cargo build --release
```

### Testing

```bash
cargo test
cargo test -- --nocapture  # Show test output
```

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration_tests

# Specific test
cargo test test_basic_functionality
```

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Run `cargo test`
6. Submit a pull request

## Changelog

### v0.1.0
- Initial release
- Basic repository walking and analysis
- Multiple output formats (NDJSON, JSON, SQLite)
- Language detection and dependency analysis
- Parallel processing
- .gitignore support
- Content chunking and sampling
