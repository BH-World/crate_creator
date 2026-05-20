use crate::generate::tools::{create_file, create_folder};

fn cargo_toml_file_path(path: &str) -> String {
    format!("{}/Cargo.toml", path)
}

fn cargo_toml_content(crate_name: &str) -> String {
    format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\naxum = \"0.8\"\nauth = {{ git = \"ssh://git@github.com/BH-World/auth.git\" }}\ncommon = {{ git = \"ssh://git@github.com/BH-World/common.git\" }}\ndotenvy = \"0.15\"\nserde_json = \"1\"\nsqlx = {{ version = \"0.8.6\", features = [\"runtime-tokio\", \"tls-rustls\", \"postgres\"] }}\ntokio = {{ version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"net\"] }}\nuser = {{ git = \"ssh://git@github.com/BH-World/user.git\" }}\nuser_permission = {{ git = \"ssh://git@github.com/BH-World/user_permission.git\" }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\n",
        crate_name
    )
}

pub fn generate_cargo_toml(crate_name: &str, path: &str) -> Result<(), String> {
    create_folder(path)?;
    create_file(&cargo_toml_file_path(path), &cargo_toml_content(crate_name))
}
