use crate::config::Config;
use anyhow::Result;
use crossbeam_channel::Sender;
use ignore::WalkBuilder;
use std::path::PathBuf;

pub fn spawn_walker(cfg: &Config, tx: Sender<PathBuf>) -> Result<()> {
    let repo_path = cfg.repo.clone();
    let respect_gitignore = cfg.respect_gitignore;
    let exclude_patterns = cfg.get_exclude_patterns();
    let include_patterns = cfg.get_include_patterns();

    std::thread::spawn(move || {
        if let Err(e) = walk_repository(
            &repo_path,
            &tx,
            respect_gitignore,
            &exclude_patterns,
            &include_patterns,
        ) {
            eprintln!("Error walking repository: {}", e);
        }
    });

    Ok(())
}

fn walk_repository(
    repo_path: &PathBuf,
    tx: &Sender<PathBuf>,
    respect_gitignore: bool,
    exclude_patterns: &std::collections::HashSet<String>,
    include_patterns: &std::collections::HashSet<String>,
) -> Result<()> {
    let walker = WalkBuilder::new(repo_path)
        .git_ignore(respect_gitignore)
        .build();

    for result in walker {
        match result {
            Ok(entry) => {
                let path = entry.path().to_path_buf();

                // Skip if it's not a regular file
                if !entry.file_type().map_or(false, |ft| ft.is_file()) {
                    continue;
                }

                // Apply include patterns if specified
                if !include_patterns.is_empty() {
                    let path_str = path.to_string_lossy();
                    let matches_include = include_patterns.iter().any(|pattern| {
                        globset::Glob::new(pattern)
                            .ok()
                            .and_then(|g| Some(g.compile_matcher()))
                            .map_or(false, |matcher| matcher.is_match(path_str.as_ref()))
                    });
                    if !matches_include {
                        continue;
                    }
                }

                // Apply exclude patterns
                let path_str = path.to_string_lossy();
                let should_exclude = exclude_patterns.iter().any(|pattern| {
                    globset::Glob::new(pattern)
                        .ok()
                        .and_then(|g| Some(g.compile_matcher()))
                        .map_or(false, |matcher| matcher.is_match(path_str.as_ref()))
                });

                if should_exclude {
                    continue;
                }

                // Send path to worker threads
                if let Err(_) = tx.send(path) {
                    // Channel closed, stop walking
                    break;
                }
            }
            Err(err) => {
                eprintln!("Error walking directory: {}", err);
                // Continue with other files
            }
        }
    }

    Ok(())
}
