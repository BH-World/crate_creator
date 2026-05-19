use serde_json::Value;
use std::collections::{HashMap, HashSet};

use crate::parse::{
    adapters::{AdapterType, CrateAdapter, HttpRouteNeed, get_adapters},
    applications::{ApplicationNeeds, CrateApplication, get_applications},
    domains::{CrateDomain, get_domains},
    infrastructures::{CrateInfrastructure, get_infrastructures},
};

#[derive(Debug)]
pub struct CrateGraph {
    pub name: String,
    pub path: String,
    pub adapters: Vec<CrateAdapter>,
    pub domains: Vec<CrateDomain>,
    pub applications: Vec<CrateApplication>,
    pub infrastructures: Vec<CrateInfrastructure>,
}

pub fn get_key(json: &Value, key: &str) -> Result<Value, String> {
    json.get(key)
        .cloned()
        .ok_or_else(|| format!("Missing or invalid '{}' field", key))
}

fn get_name(json: &Value) -> Result<String, String> {
    get_key(json, "name")?
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "Invalid 'name' field".to_string())
}

fn create_graph(json: &Value, output: &str) -> Result<CrateGraph, String> {
    let name = get_name(json)?;
    let path = format!("{}/{}", output.trim_end_matches('/'), name);
    Ok(CrateGraph {
        name,
        path,
        adapters: get_adapters(json)?,
        domains: get_domains(json)?,
        applications: get_applications(json)?,
        infrastructures: get_infrastructures(json)?,
    })
}

fn validate_graph(graph: &CrateGraph) -> Result<(), String> {
    // Collect all defined use cases
    let mut defined_use_cases: HashSet<String> = HashSet::new();
    for app in &graph.applications {
        for use_case in &app.use_cases {
            defined_use_cases.insert(use_case.name.clone());
        }
    }

    // Collect all referenced use cases from adapters
    let mut referenced_use_cases: HashSet<String> = HashSet::new();
    for adapter in &graph.adapters {
        if let AdapterType::Http(config) = &adapter.adapter_type {
            for route in &config.routes {
                for need in &route.needs {
                    if let HttpRouteNeed::UseCase(use_case_call) = need {
                        referenced_use_cases.insert(use_case_call.name.clone());
                    }
                }
            }
        }
    }

    // Check that all referenced use cases are defined
    let missing_use_cases: Vec<_> = referenced_use_cases
        .iter()
        .filter(|uc| !defined_use_cases.contains(*uc))
        .collect();

    if !missing_use_cases.is_empty() {
        return Err(format!(
            "Adapter references unknown use cases: {}",
            missing_use_cases
                .iter()
                .map(|s| format!("'{}'", s))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    // Collect all required infrastructures from applications
    let mut required_infrastructures: HashSet<String> = HashSet::new();
    for app in &graph.applications {
        for use_case in &app.use_cases {
            for need in &use_case.needs {
                if let ApplicationNeeds::Storage(storage_name) = need {
                    required_infrastructures.insert(storage_name.clone());
                }
            }
        }
    }

    // Collect all defined storage entities
    let mut defined_storages: HashSet<String> = HashSet::new();
    for infra in &graph.infrastructures {
        for storage in &infra.storages {
            // Get storage name from the storage type
            match storage {
                crate::parse::infrastructures::StorageKind::Psql(psql) => {
                    for entity in &psql.entities {
                        defined_storages.insert(entity.name.clone());
                    }
                }
            }
        }
    }

    // Check that all required storages are defined
    let missing_storages: Vec<_> = required_infrastructures
        .iter()
        .filter(|storage| !defined_storages.contains(*storage))
        .collect();

    if !missing_storages.is_empty() {
        return Err(format!(
            "Use cases reference unknown storages: {}",
            missing_storages
                .iter()
                .map(|s| format!("'{}'", s))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    Ok(())
}

pub fn parse_crate(json: &Value, output: &str) -> Result<CrateGraph, String> {
    let graph = create_graph(json, output)?;
    validate_graph(&graph)?;
    Ok(graph)
}
