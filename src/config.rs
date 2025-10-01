use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone, Serialize, Deserialize)]
#[command(name = "deep_repo")]
#[command(about = "Extract repository context for LLM analysis")]
#[command(version)]
pub struct Config {
    /// Repository path to analyze
    #[arg(long, default_value = ".")]
    pub repo: PathBuf,

    /// Output file path
    #[arg(long, default_value = "repo-context.jsonl.gz")]
    pub out: PathBuf,

    /// Output format
    #[arg(long, value_enum, default_value = "jsonl")]
    pub format: OutputFormat,

    /// Enable gzip compression
    #[arg(long, default_value = "true")]
    pub compress: bool,

    /// Respect .gitignore files
    #[arg(long, default_value = "true")]
    pub respect_gitignore: bool,

    /// Exclude patterns (glob or regex)
    #[arg(long, short = 'e')]
    pub exclude: Vec<String>,

    /// Exclude patterns from file
    #[arg(long)]
    pub exclude_from: Option<PathBuf>,

    /// Include patterns (whitelist)
    #[arg(long, short = 'i')]
    pub include: Vec<String>,

    /// Maximum file size in bytes
    #[arg(long)]
    pub max_file_size: Option<u64>,

    /// Sample only first N bytes of files
    #[arg(long)]
    pub sample_bytes: Option<usize>,

    /// Chunk size for content splitting
    #[arg(long, default_value = "1000")]
    pub chunk_size: usize,

    /// Maximum worker threads
    #[arg(long, default_value_t = num_cpus::get())]
    pub parallelism: usize,

    /// Detect programming languages
    #[arg(long, default_value = "true")]
    pub detect_languages: bool,

    /// Detect dependencies and frameworks
    #[arg(long, default_value = "true")]
    pub detect_deps: bool,

    /// Hash algorithm
    #[arg(long, value_enum, default_value = "sha256")]
    pub hash: HashAlgorithm,

    /// Redact sensitive information
    #[arg(long)]
    pub redact_sensitive: bool,

    /// Skip file content (metadata only)
    #[arg(long)]
    pub skip_content: bool,

    /// Only process text files
    #[arg(long)]
    pub only_text: bool,

    /// Verbose output
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// Quiet output
    #[arg(long, short = 'q')]
    pub quiet: bool,

    /// Configuration file
    #[arg(long, short = 'c')]
    pub config: Option<PathBuf>,
}

#[derive(clap::ValueEnum, Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    Json,
    Jsonl,
    Sqlite,
}

#[derive(clap::ValueEnum, Debug, Clone, Serialize, Deserialize)]
pub enum HashAlgorithm {
    Sha256,
    Sha1,
}

impl Config {
    pub fn from_args() -> Self {
        let mut config = Self::parse();

        // Load config file if specified
        if let Some(config_path) = &config.config {
            if let Ok(file_config) = Self::from_file(config_path) {
                config.merge(file_config);
            }
        }

        config
    }

    pub fn from_file(path: &PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = if path.extension().and_then(|s| s.to_str()) == Some("yaml") {
            serde_yaml::from_str(&content)?
        } else {
            serde_json::from_str(&content)?
        };
        Ok(config)
    }

    fn merge(&mut self, other: Self) {
        // Merge configuration from file, keeping CLI args as priority
        if other.repo != PathBuf::from(".") {
            self.repo = other.repo;
        }
        if other.out != PathBuf::from("repo-context.jsonl.gz") {
            self.out = other.out;
        }
        // Add more merge logic as needed
    }

    pub fn get_exclude_patterns(&self) -> HashSet<String> {
        let mut patterns = self.exclude.clone();

        if let Some(exclude_file) = &self.exclude_from {
            if let Ok(content) = std::fs::read_to_string(exclude_file) {
                patterns.extend(content.lines().map(|s| s.to_string()));
            }
        }

        patterns.into_iter().collect()
    }

    pub fn get_include_patterns(&self) -> HashSet<String> {
        self.include.iter().cloned().collect()
    }
}
