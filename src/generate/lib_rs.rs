use crate::generate::tools::create_file;

fn lib_rs_file_path(path: &str) -> String {
    format!("{}/src/lib.rs", path)
}

fn lib_rs_content() -> String {
    [
        "pub mod adapters;",
        "pub mod applications;",
        "pub mod domains;",
        "pub mod infrastructures;",
    ]
    .join("\n")
        + "\n"
}

pub fn generate_lib_rs(path: &str) -> Result<(), String> {
    create_file(&lib_rs_file_path(path), &lib_rs_content())
}
