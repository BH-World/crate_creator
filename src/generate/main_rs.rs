use heck::{ToSnakeCase, ToTitleCase};

use crate::parse::{
    adapters::{AdapterType, AuthKind, CrateAdapter, HttpRouteNeed},
    applications::{ApplicationNeeds, ApplicationUseCase, CrateApplication, IOKind},
    infrastructures::{CrateInfrastructure, StorageKind},
};

use super::tools::{apply_template, create_file, create_folder};

fn main_rs_file_path(path: &str) -> String {
    format!("{}/src/main.rs", path)
}

fn io_kind_to_string(kind: &IOKind) -> String {
    match kind {
        IOKind::Value(t) => t.clone(),
        IOKind::Option(t) => format!("Option<{}>", t),
    }
}

fn base_type(type_name: &str) -> &str {
    if type_name.starts_with("Option<") && type_name.ends_with('>') {
        &type_name[7..type_name.len() - 1]
    } else if type_name.starts_with("Vec<") && type_name.ends_with('>') {
        &type_name[4..type_name.len() - 1]
    } else {
        type_name
    }
}

fn is_storage_candidate(type_name: &str) -> bool {
    !matches!(
        type_name,
        "String"
            | "str"
            | "bool"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "isize"
            | "f32"
            | "f64"
            | "EntityId"
            | "UserId"
    )
}

fn storage_need(use_case: &ApplicationUseCase) -> Option<String> {
    if let Some(storage) = use_case.needs.iter().find_map(|need| match need {
        ApplicationNeeds::Storage(storage) => Some(storage.clone()),
        _ => None,
    }) {
        return Some(storage);
    }

    let mut output_types = use_case
        .outputs
        .values()
        .map(io_kind_to_string)
        .map(|typ| base_type(&typ).to_string())
        .filter(|typ| is_storage_candidate(typ))
        .collect::<Vec<String>>();
    if !output_types.is_empty() {
        output_types.sort();
        output_types.dedup();
        return output_types.into_iter().next();
    }

    let mut input_types = use_case
        .inputs
        .values()
        .map(io_kind_to_string)
        .map(|typ| base_type(&typ).to_string())
        .filter(|typ| is_storage_candidate(typ))
        .collect::<Vec<String>>();
    if !input_types.is_empty() {
        input_types.sort();
        input_types.dedup();
        return input_types.into_iter().next();
    }

    None
}

fn needs_permission_service(use_case: &ApplicationUseCase) -> bool {
    use_case
        .needs
        .iter()
        .any(|need| matches!(need, ApplicationNeeds::Permission(_)))
}

fn find_use_case<'a>(applications: &'a [CrateApplication], name: &str) -> Option<&'a ApplicationUseCase> {
    applications
        .iter()
        .flat_map(|application| application.use_cases.iter())
        .find(|use_case| use_case.name == name)
}

fn presenter_struct_name(crate_name: &str) -> String {
    format!("{}HttpPresenter", crate_name.to_title_case().replace(' ', ""))
}

fn psql_storage_struct_name(entity_name: &str) -> String {
    format!("Postgres{}Storage", entity_name)
}

fn http_use_case_names(adapters: &[CrateAdapter]) -> Vec<String> {
    let mut use_case_names = Vec::new();

    for adapter in adapters {
        if let AdapterType::Http(config) = &adapter.adapter_type {
            for route in &config.routes {
                for need in &route.needs {
                    if let HttpRouteNeed::UseCase(use_case) = need {
                        if !use_case_names.contains(&use_case.name) {
                            use_case_names.push(use_case.name.clone());
                        }
                    }
                }
            }
        }
    }

    use_case_names.sort_by_key(|name| name.to_snake_case());

    use_case_names
}

fn http_uses_auth(adapters: &[CrateAdapter]) -> bool {
    adapters.iter().any(|adapter| {
        matches!(&adapter.adapter_type, AdapterType::Http(config) if config.routes.iter().any(|route| {
            route.needs.iter().any(|need| matches!(need, HttpRouteNeed::Auth(AuthKind::JWT)))
        }))
    })
}

fn psql_entities(infrastructures: &[CrateInfrastructure]) -> Vec<String> {
    let mut entities = Vec::new();

    for infrastructure in infrastructures {
        for storage in &infrastructure.storages {
            if let StorageKind::Psql(psql) = storage {
                for entity in &psql.entities {
                    if !entities.contains(&entity.name) {
                        entities.push(entity.name.clone());
                    }
                }
            }
        }
    }

    entities
}

fn http_needs_permission_service(
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
) -> bool {
    http_use_case_names(adapters).iter().any(|use_case_name| {
        find_use_case(applications, use_case_name)
            .map(needs_permission_service)
            .unwrap_or(false)
    })
}

fn http_needs_database(
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
    infrastructures: &[CrateInfrastructure],
) -> bool {
    !psql_entities(infrastructures).is_empty()
        || http_needs_permission_service(adapters, applications)
        || http_uses_auth(adapters)
}

fn infer_env_vars(
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
    infrastructures: &[CrateInfrastructure],
) -> Vec<(&'static str, &'static str)> {
    let mut env_vars = Vec::new();

    let has_http_adapter = adapters
        .iter()
        .any(|adapter| matches!(adapter.adapter_type, AdapterType::Http(_)));
    if has_http_adapter {
        env_vars.push(("APP_HOST", "0.0.0.0"));
        env_vars.push(("APP_PORT", "3000"));
    }

    if http_needs_database(adapters, applications, infrastructures) {
        env_vars.push((
            "DATABASE_URL",
            "postgres://postgres:postgres@localhost:5432/postgres",
        ));
    }

    env_vars
}

fn render_env_initializer(env_vars: &[(&str, &str)]) -> String {
    if env_vars.is_empty() {
        "fn init_env() -> std::collections::HashMap<&'static str, String> {\n    std::collections::HashMap::new()\n}\n"
            .to_string()
    } else {
        let initialized_values = env_vars
            .iter()
            .map(|(name, default)| {
                format!(
                    "    values.insert(\"{}\", std::env::var(\"{}\").unwrap_or_else(|_| \"{}\".to_string()));",
                    name, name, default
                )
            })
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            "fn init_env() -> std::collections::HashMap<&'static str, String> {{\n    let mut values = std::collections::HashMap::new();\n{}\n    values\n}}\n",
            initialized_values
        )
    }
}

fn render_http_bootstrap(
    crate_name: &str,
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
    infrastructures: &[CrateInfrastructure],
) -> Result<(String, String), String> {
    let crate_module = crate_name.to_snake_case();
    let presenter_name = presenter_struct_name(crate_name);
    let use_case_names = http_use_case_names(adapters);
    let psql_entities = psql_entities(infrastructures);
    let requires_permission_service = use_case_names.iter().any(|use_case_name| {
        find_use_case(applications, use_case_name)
            .map(needs_permission_service)
            .unwrap_or(false)
    });
    let needs_auth_service = http_uses_auth(adapters);
    let needs_database = !psql_entities.is_empty() || requires_permission_service || needs_auth_service;

    let mut imports = vec![
        if needs_database {
            "use common::{HttpPresenter, SQLConnector, run_migrations};".to_string()
        } else {
            "use common::HttpPresenter;".to_string()
        },
        if needs_auth_service {
            "use auth::{AuthHttpPresenter, AuthService};".to_string()
        } else {
            String::new()
        },
        format!(
            "use {}::adapters::http::presenter::{};",
            crate_module, presenter_name
        ),
    ];

    if !psql_entities.is_empty() {
        let storage_imports = psql_entities
            .iter()
            .map(|entity| psql_storage_struct_name(entity))
            .collect::<Vec<String>>()
            .join(", ");
        imports.push(format!(
            "use {}::infrastructures::storage::psql::{{{}}};",
            crate_module, storage_imports
        ));
        imports.push(format!(
            "use {}::infrastructures::storage::psql::all_migrations;",
            crate_module
        ));
    }

    if needs_auth_service {
        imports.push("use user::{UserService, UserStorage};".to_string());
    }

    if requires_permission_service {
        imports.push(format!(
            "use {}::domains::{{DomainActionPermission, DomainTargetPermission}};",
            crate_module
        ));
        imports.push("use user_permission::{PermissionStorage, UserPermissionService};".to_string());
    }

    if !use_case_names.is_empty() {
        let app_imports = use_case_names
            .iter()
            .map(|use_case_name| format!("{}UseCase", use_case_name))
            .collect::<Vec<String>>()
            .join(", ");
        imports.push(format!(
            "use {}::applications::{{{}}};",
            crate_module, app_imports
        ));
    }

    imports.sort();
    imports.dedup();

    let mut bootstrap_lines = Vec::new();

    if needs_database {
        bootstrap_lines.push("    let database_url = env_values".to_string());
        bootstrap_lines.push("        .get(\"DATABASE_URL\")".to_string());
        bootstrap_lines.push("        .cloned()".to_string());
        bootstrap_lines.push("        .expect(\"DATABASE_URL is required to initialize storage\");".to_string());
        bootstrap_lines.push("    let db = SQLConnector::connect(&database_url)".to_string());
        bootstrap_lines.push("        .await".to_string());
        bootstrap_lines.push("        .expect(\"Failed to connect to database\");".to_string());
        if !psql_entities.is_empty() {
            bootstrap_lines.push("    let migrations = all_migrations();".to_string());
            bootstrap_lines.push("    run_migrations(db.pool(), &migrations).await.expect(\"Failed to run migrations\");".to_string());
        }
    }

    for entity in &psql_entities {
        bootstrap_lines.push(format!(
            "    let {}_storage = {}::new(db.clone());",
            entity.to_snake_case(),
            psql_storage_struct_name(entity)
        ));
    }

    if requires_permission_service {
        bootstrap_lines.push(
            "    let permission_storage = PermissionStorage::<DomainTargetPermission, DomainActionPermission>::new(db.clone());".to_string(),
        );
        bootstrap_lines.push(
            "    let permission_service = UserPermissionService::new(permission_storage);".to_string(),
        );
    }

    if needs_auth_service {
        bootstrap_lines.push("    let user_storage = UserStorage::new(db.clone());".to_string());
        bootstrap_lines.push("    let user_service = UserService::new(user_storage);".to_string());
        bootstrap_lines.push("    let auth_service = AuthService::new(user_service);".to_string());
        bootstrap_lines.push(
            "    let auth_presenter = Arc::new(AuthHttpPresenter::new(auth_service));".to_string(),
        );
    }

    let mut presenter_args = Vec::new();
    for use_case_name in &use_case_names {
        let use_case = find_use_case(applications, use_case_name)
            .ok_or_else(|| format!("HTTP route references unknown use case '{}'", use_case_name))?;
        let use_case_var = use_case_name.to_snake_case();
        let mut ctor_args = Vec::new();

        if let Some(entity_name) = storage_need(use_case) {
            ctor_args.push(format!("{}_storage.clone()", entity_name.to_snake_case()));
        }
        if needs_permission_service(use_case) {
            ctor_args.push("permission_service.clone()".to_string());
        }

        bootstrap_lines.push(format!(
            "    let {} = {}UseCase::new({});",
            use_case_var,
            use_case_name,
            ctor_args.join(", ")
        ));
        presenter_args.push(use_case_var);
    }

    bootstrap_lines.push(format!(
        "    let presenter = Arc::new({}::new({}));",
        presenter_name,
        presenter_args.join(", ")
    ));
    bootstrap_lines.push("    let app = presenter.router();".to_string());
    if needs_auth_service {
        bootstrap_lines.push("    let app = app.merge(auth_presenter.router());".to_string());
    }

    Ok((imports.join("\n"), bootstrap_lines.join("\n")))
}

fn main_rs_content(
    crate_name: &str,
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
    infrastructures: &[CrateInfrastructure],
) -> Result<String, String> {
    let env_vars = infer_env_vars(adapters, applications, infrastructures);
    let init_env_fn = render_env_initializer(&env_vars);

    let has_http_adapter = adapters
        .iter()
        .any(|adapter| matches!(adapter.adapter_type, AdapterType::Http(_)));

    let main_body = if has_http_adapter {
        let (imports, http_bootstrap) =
            render_http_bootstrap(crate_name, adapters, applications, infrastructures)?;
        let mut body = String::new();
        body.push_str("    dotenvy::dotenv().ok();\n    let env_values = init_env();\n\n    let host = env_values\n        .get(\"APP_HOST\")\n        .cloned()\n        .unwrap_or_else(|| \"0.0.0.0\".to_string());\n    let port = env_values\n        .get(\"APP_PORT\")\n        .cloned()\n        .unwrap_or_else(|| \"3000\".to_string());\n    let address = format!(\"{}:{}\", host, port);\n\n");
        body.push_str(&http_bootstrap);
        body.push_str("\n\n    let listener = tokio::net::TcpListener::bind(&address)\n        .await\n        .expect(\"Failed to bind to address\");\n\n    println!(\"HTTP server running on {}\", address);\n\n    axum::serve(listener, app)\n        .await\n        .expect(\"Failed to start HTTP server\");");
        apply_template(
            include_str!("templates/main_rs.txt"),
            &[
                ("__IMPORTS__", &imports),
                ("__INIT_ENV_FN__", &init_env_fn),
                ("__MAIN_BODY__", &body),
            ],
        )
    } else {
        apply_template(
            include_str!("templates/main_rs.txt"),
            &[
                ("__IMPORTS__", ""),
                ("__INIT_ENV_FN__", &init_env_fn),
                ("__MAIN_BODY__", "    dotenvy::dotenv().ok();\n    let _ = init_env();\n    println!(\"No HTTP adapter configured; generated crate is initialized.\");\n    Ok(())"),
            ],
        )
    };

    Ok(main_body)
}

pub fn generate_main_rs(
    crate_name: &str,
    path: &str,
    adapters: &[CrateAdapter],
    applications: &[CrateApplication],
    infrastructures: &[CrateInfrastructure],
) -> Result<(), String> {
    let src_path = format!("{}/src", path);
    create_folder(&src_path)?;
    create_file(
        &main_rs_file_path(path),
        &main_rs_content(crate_name, adapters, applications, infrastructures)?,
    )
}
