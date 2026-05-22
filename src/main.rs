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
        documentation::generate_documentation,
        domains::generate_domains,
        infrastructures::generate_infrastructures,
        lib_rs::generate_lib_rs,
        main_rs::generate_main_rs,
        tools::format_crate,
    },
    parse::CrateGraph,
};

struct Config {
    file: String,
    output: String,
}

fn get_conf() -> Result<Config, String> {
    let args = args().collect::<Vec<String>>();
    let mut conf = Config {
        file: String::new(),
        output: String::from("./crate"),
    };

    if args.len() < 2 {
        return Err("Not enough arguments".to_string());
    }

    let mut i = 0;
    while i < args.len() {
        if args[i] == "-f" || args[i] == "--file" {
            if i + 1 < args.len() {
                conf.file = args[i + 1].clone();
                i += 1;
            } else {
                return Err("No file specified".to_string());
            }
        } else if args[i] == "-o" || args[i] == "--output" {
            if i + 1 < args.len() {
                conf.output = args[i + 1].clone();
                i += 1;
            } else {
                return Err("No output path specified".to_string());
            }
        } else if i > 0
            && !args[i].starts_with('-')
            && args[i - 1] != "-f"
            && args[i - 1] != "--file"
            && args[i - 1] != "-o"
            && args[i - 1] != "--output"
        {
            conf.output = args[i].clone();
        }
        i += 1;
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
    let CrateGraph {
        name,
        path,
        adapters,
        domains,
        applications,
        infrastructures,
    } = graph;

    generate_cargo_toml(&name, &path)?;
    generate_main_rs(&name, &path, &adapters, &applications, &infrastructures)?;
    let created_domains = generate_domains(&name, &path, domains)?;
    generate_infrastructures(&name, &path, infrastructures, &created_domains)?;
    generate_adapters(&name, &path, adapters, &applications)?;
    generate_applications(&path, applications, &created_domains)?;
    generate_lib_rs(&path)?;
    generate_documentation(&name, &path)?;
    format_crate(&path)?;
    Ok(())
}

fn main() {
    dotenvy::dotenv().ok();
    let config = get_conf().unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    let content = read_json(&config.file).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    let graph = parse_crate(&content, &config.output).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
    // println!("Parsed graph: {:?}", graph);
    gen_code(graph).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    });
}
