mod parse;
mod generate;
mod claude;

use parse::json::parse_crate;
use std::{env::args, process::exit};

use crate::{
    generate::{
        adapters::generate_adapters,
        applications::generate_applications,
        cargo_toml::generate_cargo_toml,
        domains::generate_domains,
        infrastructures::generate_infrastructures,
        lib_rs::generate_lib_rs,
    },
    parse::CrateGraph,
};

struct Config {
    file: String,
}

fn get_conf() -> Result<Config, String> {
    let args = args().collect::<Vec<String>>();
    let mut conf = Config {
        file: String::new(),
    };

    if args.len() < 2 {
        return Err("Not enough arguments".to_string());
    }

    for i in 0..args.len() {
        if args[i] == "-f" || args[i] == "--file" {
            if i + 1 < args.len() {
                conf.file = args[i + 1].clone();
            } else {
                return Err("No file specified".to_string());
            }
        }
    }
    Ok(conf)
}

fn read_file(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("Error reading file: {}", e))
}

fn read_json(file: &str) -> Result<serde_json::Value, String> {
    let content = read_file(file)?;

    serde_json::from_str(&content).map_err(|e| format!("Error parsing JSON: {}", e))
}

fn gen_code(graph: CrateGraph) -> Result<(), String> {
    generate_cargo_toml(&graph.name, &graph.path)?;
    let created_domains = generate_domains(&graph.name, &graph.path, graph.domains)?;
    generate_infrastructures(&graph.name, &graph.path, graph.infrastructures, &created_domains)?;
    generate_adapters(&graph.name, &graph.path, graph.adapters)?;
    generate_applications(&graph.path, graph.applications, &created_domains)?;
    generate_lib_rs(&graph.path)?;
    Ok(())
}

fn main() {
    let config = get_conf().unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    let content = read_json(&config.file).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    let graph = parse_crate(&content).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    println!("Parsed graph: {:?}", graph);
    gen_code(graph).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
}
