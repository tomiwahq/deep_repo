use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RecordType {
    ProjectSummary(ProjectSummary),
    File(FileRecord),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub repo_root: String,
    pub project_name: String,
    pub total_files: usize,
    pub total_bytes: u64,
    pub languages: HashMap<String, usize>,
    pub frameworks: Vec<FrameworkInfo>,
    pub top_level_files: Vec<String>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkInfo {
    pub name: String,
    pub version: Option<String>,
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub path: String,
    pub rel_path: String,
    pub size: u64,
    pub mode: String,
    pub mtime: DateTime<Utc>,
    pub sha256: String,
    pub is_binary: bool,
    pub language: Option<String>,
    pub detected_frameworks: Vec<String>,
    pub lines: Option<usize>,
    pub content: Option<String>,
    pub content_chunked: Option<Vec<ContentChunk>>,
    pub notes: Vec<String>,
    pub extracted_metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentChunk {
    pub index: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub text: String,
}

impl FileRecord {
    pub fn new(path: String, rel_path: String) -> Self {
        Self {
            path,
            rel_path,
            size: 0,
            mode: String::new(),
            mtime: Utc::now(),
            sha256: String::new(),
            is_binary: false,
            language: None,
            detected_frameworks: Vec::new(),
            lines: None,
            content: None,
            content_chunked: None,
            notes: Vec::new(),
            extracted_metadata: HashMap::new(),
        }
    }
}
