use deep_repo::{pipeline, Config};
use env_logger;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    // Parse configuration
    let config = Config::from_args();

    // Set log level based on verbosity
    if config.verbose {
        std::env::set_var("RUST_LOG", "debug");
    } else if config.quiet {
        std::env::set_var("RUST_LOG", "error");
    } else {
        std::env::set_var("RUST_LOG", "info");
    }

    // Print configuration summary
    if !config.quiet {
        println!("Repository Context Extractor");
        println!("Repository: {:?}", config.repo);
        println!("Output: {:?}", config.out);
        println!("Format: {:?}", config.format);
        println!("Parallelism: {}", config.parallelism);
        println!("Respect .gitignore: {}", config.respect_gitignore);
        if config.skip_content {
            println!("Mode: Metadata only");
        } else {
            println!("Mode: Full content extraction");
        }
        println!();
    }

    // Run the pipeline
    let quiet = config.quiet;
    pipeline::run_pipeline(config)?;

    if !quiet {
        println!("Repository analysis complete!");
    }

    Ok(())
}
