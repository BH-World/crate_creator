pub mod adapter;
pub mod application;
pub mod context;
pub mod domain;
pub mod infrastructure;
pub mod scaffold;
pub mod writer;

use crate::{error::CoreError, ir::CrateGraph};
use context::{GenerateContext, LogicGenerator};

use self::{
    adapter::generate_adapters,
    application::generate_applications,
    domain::generate_domains,
    infrastructure::generate_infrastructures,
    scaffold::{
        cargo_toml::generate_cargo_toml, lib_rs::generate_lib_rs, main_rs::generate_main_rs,
    },
    writer::format_crate,
};

/// Generates a complete Rust crate from the given graph.
///
/// When `logic_gen` is `Some`, AI-assisted logic generation is used for use
/// cases that declare an `ia` prompt.
pub fn generate_crate(
    graph: &CrateGraph,
    _output: &str,
    logic_gen: Option<&dyn LogicGenerator>,
) -> Result<(), CoreError> {
    let path = &graph.path;

    generate_cargo_toml(&graph.name, path)?;
    generate_main_rs(
        &graph.name,
        path,
        &graph.adapters,
        &graph.applications,
        &graph.infrastructures,
    )?;

    let created_domains = generate_domains(&graph.name, path, graph.domains.clone())?;

    let ctx = GenerateContext {
        crate_name: graph.name.clone(),
        crate_path: path.clone(),
        created_domains,
        logic_gen,
    };

    generate_infrastructures(path, &graph.infrastructures, &ctx.created_domains)?;
    generate_adapters(&graph.name, path, &graph.adapters, &graph.applications)?;
    generate_applications(path, graph.applications.clone(), &ctx)?;
    generate_lib_rs(path)?;
    format_crate(path)?;

    Ok(())
}
