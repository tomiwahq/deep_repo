use crate::analyzer::FileAnalyzer;
use crate::config::Config;
use crate::data::FileRecord;
use crate::walker::spawn_walker;
use crate::writer::OutputWriter;
use anyhow::Result;
use crossbeam_channel::bounded;
use std::path::PathBuf;
use std::sync::Arc;

pub fn run_pipeline(config: Config) -> Result<()> {
    // Create channels
    let (path_tx, path_rx) = bounded::<PathBuf>(1000);
    let (file_tx, file_rx) = bounded::<FileRecord>(1000);

    // Spawn walker thread
    spawn_walker(&config, path_tx)?;

    // Spawn worker threads
    let config_arc = Arc::new(config.clone());
    let mut handles = Vec::new();

    for _ in 0..config.parallelism {
        let config = Arc::clone(&config_arc);
        let path_rx = path_rx.clone();
        let file_tx = file_tx.clone();
        
        let handle = std::thread::spawn(move || {
            let analyzer = FileAnalyzer::new((*config).clone());
            
            while let Ok(path) = path_rx.recv() {
                match analyzer.analyze_file(&path) {
                    Ok(record) => {
                        if let Err(_) = file_tx.send(record) {
                            // Channel closed, stop processing
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("Error analyzing file {:?}: {}", path, e);
                    }
                }
            }
        });
        
        handles.push(handle);
    }

    // Drop the original receivers to close channels when walker and workers finish
    drop(path_rx);
    drop(file_tx);

    // Spawn writer thread
    let writer_handle = std::thread::spawn(move || {
        let mut writer = OutputWriter::new(config);
        if let Err(e) = writer.write_output(file_rx) {
            eprintln!("Error writing output: {}", e);
        }
    });

    // Wait for all threads to complete
    for handle in handles {
        let _ = handle.join();
    }
    
    writer_handle.join().unwrap();

    Ok(())
}
