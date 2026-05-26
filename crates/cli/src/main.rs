use std::{path::PathBuf, process::exit};

use cc_core::{generate::generate_crate, validate::validate};
use clap::Parser;
use parser_json::parse;

#[derive(Parser)]
#[command(name = "cli", about = "Generate a Rust crate from a JSON config")]
struct Args {
    /// Path to the JSON config file
    #[arg(short, long)]
    file: PathBuf,

    /// Output directory
    #[arg(short, long, default_value = "./crate")]
    output: PathBuf,

    /// Enable AI-assisted logic generation for use cases marked with `ia`
    #[arg(long, default_value_t = false)]
    ai: bool,
}

fn main() {
    dotenvy::dotenv().ok();
    let args = Args::parse();

    let content = match std::fs::read_to_string(&args.file) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", args.file.display(), e);
            exit(1);
        }
    };
    let json: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Error parsing JSON: {}", e);
            exit(1);
        }
    };

    let output = args.output.to_string_lossy();
    let graph = match parse(&json, &output) {
        Ok(g) => g,
        Err(errors) => {
            eprintln!("Parse errors ({}):", errors.len());
            for e in &errors {
                eprintln!("  - {}", e);
            }
            exit(1);
        }
    };

    if let Err(e) = validate(&graph) {
        eprintln!("Validation failed:\n{}", e);
        exit(1);
    }

    let ai_client = if args.ai {
        match ai::ai_client_from_env() {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!(
                    "Warning: AI client unavailable ({}), falling back to defaults.",
                    e
                );
                None
            }
        }
    } else {
        None
    };

    let logic_gen: Option<&dyn cc_core::generate::context::LogicGenerator> = ai_client
        .as_ref()
        .map(|c| c as &dyn cc_core::generate::context::LogicGenerator);

    match generate_crate(&graph, &output, logic_gen) {
        Ok(()) => {
            println!("Crate '{}' generated at '{}'.", graph.name, graph.path);
        }
        Err(e) => {
            eprintln!("Generation failed: {}", e);
            exit(1);
        }
    }
}
