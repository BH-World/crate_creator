use crate::{
    error::CoreError,
    generate::writer::{ensure_dir, write_file},
};

fn cargo_toml_content(crate_name: &str) -> String {
    format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\naxum = \"0.8\"\nauth = {{ git = \"ssh://git@github.com/BH-World/auth.git\" }}\ncommon = {{ git = \"ssh://git@github.com/BH-World/common.git\" }}\ndotenvy = \"0.15\"\nserde_json = \"1\"\nsqlx = {{ version = \"0.8.6\", features = [\"runtime-tokio\", \"tls-rustls\", \"postgres\"] }}\ntokio = {{ version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"net\"] }}\nuser = {{ git = \"ssh://git@github.com/BH-World/user.git\" }}\nuser_permission = {{ git = \"ssh://git@github.com/BH-World/user_permission.git\" }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\n",
        crate_name
    )
}

/// Generates the Cargo.toml for the output crate.
pub fn generate_cargo_toml(crate_name: &str, path: &str) -> Result<(), CoreError> {
    ensure_dir(path)?;
    let file_path = format!("{}/Cargo.toml", path);
    write_file(&file_path, &cargo_toml_content(crate_name))?;
    Ok(())
}
