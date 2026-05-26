use heck::{ToSnakeCase, ToTitleCase};

use crate::{
    error::CoreError,
    generate::writer::{apply_template, ensure_dir, write_file},
    ir::{
        AdapterType, ApplicationNeeds, ApplicationUseCase, AuthKind, CrateAdapter,
        CrateApplication, CrateInfrastructure, HttpRouteNeed, IOKind, StorageKind,
    },
};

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
    if let Some(s) = use_case.needs.iter().find_map(|n| match n {
        ApplicationNeeds::Storage(s) => Some(s.clone()),
        _ => None,
    }) {
        return Some(s);
    }
    let mut out: Vec<String> = use_case
        .outputs
        .values()
        .map(io_kind_to_string)
        .map(|t| base_type(&t).to_string())
        .filter(|t| is_storage_candidate(t))
        .collect();
    if !out.is_empty() {
        out.sort();
        out.dedup();
        return out.into_iter().next();
    }
    let mut inp: Vec<String> = use_case
        .inputs
        .values()
        .map(io_kind_to_string)
        .map(|t| base_type(&t).to_string())
        .filter(|t| is_storage_candidate(t))
        .collect();
    if !inp.is_empty() {
        inp.sort();
        inp.dedup();
        return inp.into_iter().next();
    }
    None
}

fn needs_permission_service(uc: &ApplicationUseCase) -> bool {
    uc.needs
        .iter()
        .any(|n| matches!(n, ApplicationNeeds::Permission(_)))
}

fn find_use_case<'a>(apps: &'a [CrateApplication], name: &str) -> Option<&'a ApplicationUseCase> {
    apps.iter()
        .flat_map(|a| a.use_cases.iter())
        .find(|uc| uc.name == name)
}

fn http_use_case_names(adapters: &[CrateAdapter]) -> Vec<String> {
    let mut names = Vec::new();
    for adapter in adapters {
        let AdapterType::Http(config) = &adapter.adapter_type;
        for route in &config.routes {
            for need in &route.needs {
                if let HttpRouteNeed::UseCase(uc) = need
                    && !names.contains(&uc.name)
                {
                    names.push(uc.name.clone());
                }
            }
        }
    }
    names.sort_by_key(|n| n.to_snake_case());
    names
}

fn http_uses_auth(adapters: &[CrateAdapter]) -> bool {
    adapters.iter().any(|a| matches!(&a.adapter_type, AdapterType::Http(c) if c.routes.iter().any(|r| r.needs.iter().any(|n| matches!(n, HttpRouteNeed::Auth(AuthKind::JWT))))))
}

fn psql_entities(infras: &[CrateInfrastructure]) -> Vec<String> {
    let mut entities = Vec::new();
    for infra in infras {
        for storage in &infra.storages {
            let StorageKind::Psql(psql) = storage;
            for e in &psql.entities {
                if !entities.contains(&e.name) {
                    entities.push(e.name.clone());
                }
            }
        }
    }
    entities
}

fn infer_env_vars(
    adapters: &[CrateAdapter],
    apps: &[CrateApplication],
    infras: &[CrateInfrastructure],
) -> Vec<(&'static str, &'static str)> {
    let mut vars = Vec::new();
    let has_http = adapters
        .iter()
        .any(|a| matches!(a.adapter_type, AdapterType::Http(_)));
    if has_http {
        vars.push(("APP_HOST", "0.0.0.0"));
        vars.push(("APP_PORT", "3000"));
    }
    let needs_db = !psql_entities(infras).is_empty()
        || http_use_case_names(adapters).iter().any(|n| {
            find_use_case(apps, n)
                .map(needs_permission_service)
                .unwrap_or(false)
        })
        || http_uses_auth(adapters);
    if needs_db {
        vars.push((
            "DATABASE_URL",
            "postgres://postgres:postgres@localhost:5432/postgres",
        ));
    }
    vars
}

fn render_env_initializer(vars: &[(&str, &str)]) -> String {
    if vars.is_empty() {
        return "fn init_env() -> std::collections::HashMap<&'static str, String> {\n    std::collections::HashMap::new()\n}\n".to_string();
    }
    let lines = vars.iter().map(|(name, default)| format!(
        "    values.insert(\"{}\", std::env::var(\"{}\").unwrap_or_else(|_| \"{}\".to_string()));",
        name, name, default
    )).collect::<Vec<_>>().join("\n");
    format!(
        "fn init_env() -> std::collections::HashMap<&'static str, String> {{\n    let mut values = std::collections::HashMap::new();\n{}\n    values\n}}\n",
        lines
    )
}

fn render_http_bootstrap(
    crate_name: &str,
    adapters: &[CrateAdapter],
    apps: &[CrateApplication],
    infras: &[CrateInfrastructure],
) -> Result<(String, String), CoreError> {
    let crate_module = crate_name.to_snake_case();
    let presenter_name = format!(
        "{}HttpPresenter",
        crate_name.to_title_case().replace(' ', "")
    );
    let uc_names = http_use_case_names(adapters);
    let entities = psql_entities(infras);
    let needs_perm = uc_names.iter().any(|n| {
        find_use_case(apps, n)
            .map(needs_permission_service)
            .unwrap_or(false)
    });
    let needs_auth = http_uses_auth(adapters);
    let needs_db = !entities.is_empty() || needs_perm || needs_auth;

    let mut imports = vec![
        if needs_db {
            "use common::{HttpPresenter, SQLConnector, run_migrations};".to_string()
        } else {
            "use common::HttpPresenter;".to_string()
        },
        if needs_auth {
            "use auth::{AuthHttpPresenter, AuthService};".to_string()
        } else {
            String::new()
        },
        format!(
            "use {}::adapters::http::presenter::{};",
            crate_module, presenter_name
        ),
    ];
    if !entities.is_empty() {
        let storage_imports = entities
            .iter()
            .map(|e| format!("Postgres{}Storage", e))
            .collect::<Vec<_>>()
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
    if needs_auth {
        imports.push("use user::{UserService, UserStorage};".to_string());
    }
    if needs_perm {
        imports.push(format!(
            "use {}::domains::{{DomainActionPermission, DomainTargetPermission}};",
            crate_module
        ));
        imports
            .push("use user_permission::{PermissionStorage, UserPermissionService};".to_string());
    }
    if !uc_names.is_empty() {
        let app_imports = uc_names
            .iter()
            .map(|n| format!("{}UseCase", n))
            .collect::<Vec<_>>()
            .join(", ");
        imports.push(format!(
            "use {}::applications::{{{}}};",
            crate_module, app_imports
        ));
    }
    imports.sort();
    imports.dedup();

    let mut lines = Vec::new();
    if needs_db {
        lines.push("    let database_url = env_values.get(\"DATABASE_URL\").cloned().expect(\"DATABASE_URL is required to initialize storage\");".to_string());
        lines.push("    let db = SQLConnector::connect(&database_url).await.expect(\"Failed to connect to database\");".to_string());
        if !entities.is_empty() {
            lines.push("    let migrations = all_migrations();".to_string());
            lines.push("    run_migrations(db.pool(), &migrations).await.expect(\"Failed to run migrations\");".to_string());
        }
    }
    for e in &entities {
        lines.push(format!(
            "    let {}_storage = Postgres{}Storage::new(db.clone());",
            e.to_snake_case(),
            e
        ));
    }
    if needs_perm {
        lines.push("    let permission_storage = PermissionStorage::<DomainTargetPermission, DomainActionPermission>::new(db.clone());".to_string());
        lines.push(
            "    let permission_service = UserPermissionService::new(permission_storage);"
                .to_string(),
        );
    }
    if needs_auth {
        lines.push("    let user_storage = UserStorage::new(db.clone());".to_string());
        lines.push("    let user_service = UserService::new(user_storage);".to_string());
        lines.push("    let auth_service = AuthService::new(user_service);".to_string());
        lines.push(
            "    let auth_presenter = Arc::new(AuthHttpPresenter::new(auth_service));".to_string(),
        );
    }

    let mut presenter_args = Vec::new();
    for uc_name in &uc_names {
        let uc =
            find_use_case(apps, uc_name).ok_or_else(|| crate::error::GenerateError::Template {
                template: "main_rs".to_string(),
                reason: format!("unknown use case '{}'", uc_name),
            })?;
        let var = uc_name.to_snake_case();
        let mut ctor = Vec::new();
        if let Some(e) = storage_need(uc) {
            ctor.push(format!("{}_storage.clone()", e.to_snake_case()));
        }
        if needs_permission_service(uc) {
            ctor.push("permission_service.clone()".to_string());
        }
        lines.push(format!(
            "    let {} = {}UseCase::new({});",
            var,
            uc_name,
            ctor.join(", ")
        ));
        presenter_args.push(var);
    }
    lines.push(format!(
        "    let presenter = Arc::new({}::new({}));",
        presenter_name,
        presenter_args.join(", ")
    ));
    lines.push("    let app = presenter.router();".to_string());
    if needs_auth {
        lines.push("    let app = app.merge(auth_presenter.router());".to_string());
    }

    Ok((imports.join("\n"), lines.join("\n")))
}

/// Generates src/main.rs for the output crate.
pub fn generate_main_rs(
    crate_name: &str,
    path: &str,
    adapters: &[CrateAdapter],
    apps: &[CrateApplication],
    infras: &[CrateInfrastructure],
) -> Result<(), CoreError> {
    ensure_dir(&format!("{}/src", path))?;
    let env_vars = infer_env_vars(adapters, apps, infras);
    let init_env_fn = render_env_initializer(&env_vars);
    let has_http = adapters
        .iter()
        .any(|a| matches!(a.adapter_type, AdapterType::Http(_)));
    let template = include_str!("../templates/main_rs.txt");

    let content = if has_http {
        let (imports, bootstrap) = render_http_bootstrap(crate_name, adapters, apps, infras)?;
        let mut body = String::from(
            "    dotenvy::dotenv().ok();\n    let env_values = init_env();\n\n    let host = env_values.get(\"APP_HOST\").cloned().unwrap_or_else(|| \"0.0.0.0\".to_string());\n    let port = env_values.get(\"APP_PORT\").cloned().unwrap_or_else(|| \"3000\".to_string());\n    let address = format!(\"{}:{}\", host, port);\n\n",
        );
        body.push_str(&bootstrap);
        body.push_str("\n\n    let listener = tokio::net::TcpListener::bind(&address).await.expect(\"Failed to bind to address\");\n\n    println!(\"HTTP server running on {}\", address);\n\n    axum::serve(listener, app).await.expect(\"Failed to start HTTP server\");");
        apply_template(
            template,
            &[
                ("__IMPORTS__", &imports),
                ("__INIT_ENV_FN__", &init_env_fn),
                ("__MAIN_BODY__", &body),
            ],
        )
    } else {
        apply_template(
            template,
            &[
                ("__IMPORTS__", ""),
                ("__INIT_ENV_FN__", &init_env_fn),
                (
                    "__MAIN_BODY__",
                    "    dotenvy::dotenv().ok();\n    let _ = init_env();\n    println!(\"No HTTP adapter configured; generated crate is initialized.\");\n    Ok(())",
                ),
            ],
        )
    };

    write_file(&format!("{}/src/main.rs", path), &content)?;
    Ok(())
}
