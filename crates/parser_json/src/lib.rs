pub mod adapter;
pub mod application;
pub mod domain;
pub mod error;
pub mod infrastructure;

use cc_core::ir::CrateGraph;
use error::ParseError;
use serde_json::Value;

/// Parses a JSON value into a `CrateGraph`, collecting all errors.
pub fn parse(json: &Value, output: &str) -> Result<CrateGraph, Vec<ParseError>> {
    let mut all_errors = Vec::new();

    let name = json
        .get("name")
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| vec![ParseError::missing("", "name")]);
    let adapters = adapter::parse_adapters(json);
    let domains = domain::parse_domains(json);
    let applications = application::parse_applications(json);
    let infrastructures = infrastructure::parse_infrastructures(json);

    let name = match name {
        Ok(n) => n,
        Err(errs) => {
            all_errors.extend(errs);
            return Err(all_errors);
        }
    };
    let path = format!("{}/{}", output.trim_end_matches('/'), name);

    let adapters = match adapters {
        Ok(a) => a,
        Err(errs) => {
            all_errors.extend(errs);
            vec![]
        }
    };
    let domains = match domains {
        Ok(d) => d,
        Err(errs) => {
            all_errors.extend(errs);
            vec![]
        }
    };
    let applications = match applications {
        Ok(a) => a,
        Err(errs) => {
            all_errors.extend(errs);
            vec![]
        }
    };
    let infrastructures = match infrastructures {
        Ok(i) => i,
        Err(errs) => {
            all_errors.extend(errs);
            vec![]
        }
    };

    if all_errors.is_empty() {
        Ok(CrateGraph {
            name,
            path,
            adapters,
            domains,
            applications,
            infrastructures,
        })
    } else {
        Err(all_errors)
    }
}
