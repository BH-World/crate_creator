use crate::{error::CoreError, generate::writer::write_file};

/// Generates the src/lib.rs that declares the four architecture layers.
pub fn generate_lib_rs(path: &str) -> Result<(), CoreError> {
    let content = [
        "pub mod adapters;",
        "pub mod applications;",
        "pub mod domains;",
        "pub mod infrastructures;",
    ]
    .join("\n")
        + "\n";

    let file_path = format!("{}/src/lib.rs", path);
    write_file(&file_path, &content)?;
    Ok(())
}
