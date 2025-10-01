use crate::config::{Config, OutputFormat};
use crate::data::{FileRecord, ProjectSummary, RecordType};
use anyhow::Result;
use chrono::Utc;
use crossbeam_channel::Receiver;
use flate2::write::GzEncoder;
use flate2::Compression;
use rusqlite::{params, Connection};
use serde_json;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};

pub struct OutputWriter {
    config: Config,
    file_count: usize,
    total_bytes: u64,
    languages: HashMap<String, usize>,
}

impl OutputWriter {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            file_count: 0,
            total_bytes: 0,
            languages: HashMap::new(),
        }
    }

    pub fn write_output(&mut self, rx: Receiver<FileRecord>) -> Result<()> {
        match self.config.format {
            OutputFormat::Jsonl => self.write_jsonl(rx),
            OutputFormat::Json => self.write_json(rx),
            OutputFormat::Sqlite => self.write_sqlite(rx),
        }
    }

    fn write_jsonl(&mut self, rx: Receiver<FileRecord>) -> Result<()> {
        let file = File::create(&self.config.out)?;
        let mut writer: Box<dyn Write> = if self.config.compress {
            Box::new(GzEncoder::new(BufWriter::new(file), Compression::default()))
        } else {
            Box::new(BufWriter::new(file))
        };

        // Process file records and collect statistics
        let mut file_records = Vec::new();
        for record in rx {
            self.update_stats(&record);
            file_records.push(record);
        }

        // Write project summary first
        let summary = self.create_project_summary();
        let summary_record = RecordType::ProjectSummary(summary);
        serde_json::to_writer(&mut *writer, &summary_record)?;
        writer.write_all(b"\n")?;

        // Write file records
        for record in file_records {
            let file_record = RecordType::File(record);
            serde_json::to_writer(&mut *writer, &file_record)?;
            writer.write_all(b"\n")?;
        }

        writer.flush()?;
        Ok(())
    }

    fn write_json(&mut self, rx: Receiver<FileRecord>) -> Result<()> {
        let file = File::create(&self.config.out)?;
        let mut writer: Box<dyn Write> = if self.config.compress {
            Box::new(GzEncoder::new(BufWriter::new(file), Compression::default()))
        } else {
            Box::new(BufWriter::new(file))
        };

        // Collect all records and update statistics
        let mut file_records = Vec::new();
        for record in rx {
            self.update_stats(&record);
            file_records.push(record);
        }

        // Create output structure
        let output = serde_json::json!({
            "project_summary": self.create_project_summary(),
            "files": file_records
        });

        serde_json::to_writer_pretty(&mut *writer, &output)?;
        writer.flush()?;
        Ok(())
    }

    fn write_sqlite(&mut self, rx: Receiver<FileRecord>) -> Result<()> {
        let conn = Connection::open(&self.config.out)?;

        // Create tables
        conn.execute(
            "CREATE TABLE IF NOT EXISTS project_summary (
                id INTEGER PRIMARY KEY,
                repo_root TEXT,
                project_name TEXT,
                total_files INTEGER,
                total_bytes INTEGER,
                languages TEXT,
                frameworks TEXT,
                top_level_files TEXT,
                generated_at TEXT
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS files (
                id INTEGER PRIMARY KEY,
                path TEXT,
                rel_path TEXT,
                size INTEGER,
                mode TEXT,
                mtime TEXT,
                sha256 TEXT,
                is_binary BOOLEAN,
                language TEXT,
                detected_frameworks TEXT,
                lines INTEGER,
                content TEXT,
                content_chunked TEXT,
                notes TEXT,
                extracted_metadata TEXT
            )",
            [],
        )?;

        // Collect all records and update statistics
        let mut file_records = Vec::new();
        for record in rx {
            self.update_stats(&record);
            file_records.push(record);
        }

        // Insert project summary
        let summary = self.create_project_summary();
        conn.execute(
            "INSERT INTO project_summary (repo_root, project_name, total_files, total_bytes, languages, frameworks, top_level_files, generated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                summary.repo_root,
                summary.project_name,
                summary.total_files,
                summary.total_bytes,
                serde_json::to_string(&summary.languages)?,
                serde_json::to_string(&summary.frameworks)?,
                serde_json::to_string(&summary.top_level_files)?,
                summary.generated_at.to_rfc3339()
            ],
        )?;

        // Insert file records
        for record in file_records {
            conn.execute(
                "INSERT INTO files (path, rel_path, size, mode, mtime, sha256, is_binary, language, detected_frameworks, lines, content, content_chunked, notes, extracted_metadata) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    record.path,
                    record.rel_path,
                    record.size,
                    record.mode,
                    record.mtime.to_rfc3339(),
                    record.sha256,
                    record.is_binary,
                    record.language,
                    serde_json::to_string(&record.detected_frameworks)?,
                    record.lines,
                    record.content,
                    serde_json::to_string(&record.content_chunked)?,
                    serde_json::to_string(&record.notes)?,
                    serde_json::to_string(&record.extracted_metadata)?
                ],
            )?;
        }

        Ok(())
    }

    fn update_stats(&mut self, record: &FileRecord) {
        self.file_count += 1;
        self.total_bytes += record.size;

        if let Some(language) = &record.language {
            *self.languages.entry(language.clone()).or_insert(0) += 1;
        }
    }

    fn create_project_summary(&self) -> ProjectSummary {
        let repo_root = self.config.repo.to_string_lossy().to_string();
        let project_name = self
            .config
            .repo
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        // Detect top-level files
        let mut top_level_files = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.config.repo) {
            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if entry.path().is_file() && !file_name.starts_with('.') {
                        top_level_files.push(file_name.to_string());
                    }
                }
            }
        }

        // Detect dependencies
        let frameworks =
            crate::analyzer::detect_dependencies(&self.config.repo).unwrap_or_default();

        ProjectSummary {
            repo_root,
            project_name,
            total_files: self.file_count,
            total_bytes: self.total_bytes,
            languages: self.languages.clone(),
            frameworks,
            top_level_files,
            generated_at: Utc::now(),
        }
    }
}
