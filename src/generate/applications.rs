use crate::{
    claude::generate_logic,
    generate::domains::{CreatedDomainEntity, CreatedDomains},
    generate::tools::{apply_template, create_file, create_folder, render_module_exports},
    parse::applications::{
        ApplicationNeeds, ApplicationUseCase, CrateApplication, IOKind, ReturnCall, ReturnArg,
    },
};
use heck::{ToSnakeCase, ToUpperCamelCase};

fn application_path(path: &str) -> String {
    format!("{}/src/applications", path)
}

fn application_file_path(path: &str) -> String {
    format!("{}/src/applications.rs", path)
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

fn is_primitive_domain_type(type_name: &str) -> bool {
    matches!(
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
            | "()"
    )
}

fn collect_domain_imports(
    use_case: &ApplicationUseCase,
    storage_entity: Option<&str>,
) -> Vec<String> {
    let mut imports = use_case
        .inputs
        .values()
        .chain(use_case.outputs.values())
        .map(io_kind_to_string)
        .map(|typ| base_type(&typ).to_string())
        .filter(|typ| !is_primitive_domain_type(typ))
        .collect::<Vec<String>>();

    if let Some(storage_entity) = storage_entity {
        let storage_entity = storage_entity.trim();
        if !storage_entity.is_empty() && !is_primitive_domain_type(storage_entity) {
            imports.push(storage_entity.to_string());
        }
    }

    imports.sort();
    imports.dedup();
    imports
}

fn explicit_entity_id_input_name(use_case: &ApplicationUseCase) -> Option<String> {
    let mut candidates = use_case
        .inputs
        .iter()
        .filter_map(|(name, kind)| {
            let typ = io_kind_to_string(kind);
            (base_type(&typ) == "EntityId").then_some(name.clone())
        })
        .collect::<Vec<String>>();

    if candidates.is_empty() {
        return None;
    }

    candidates.sort();
    if candidates.iter().any(|name| name == "id") {
        Some("id".to_string())
    } else {
        candidates.into_iter().next()
    }
}

fn permission_need(use_case: &ApplicationUseCase) -> Option<(&str, &str)> {
    use_case.needs.iter().find_map(|need| match need {
        ApplicationNeeds::Permission(permission) => {
            Some((permission.target.as_str(), permission.action.as_str()))
        }
        _ => None,
    })
}

fn storage_need(use_case: &ApplicationUseCase) -> Option<&str> {
    use_case.needs.iter().find_map(|need| match need {
        ApplicationNeeds::Storage(storage) => Some(storage.as_str()),
        _ => None,
    })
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

fn inferred_storage_need(use_case: &ApplicationUseCase) -> Option<String> {
    if let Some(explicit) = storage_need(use_case) {
        return Some(explicit.to_string());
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

fn format_io_entries(entries: &std::collections::HashMap<String, IOKind>) -> String {
    let mut entries = entries.iter().collect::<Vec<_>>();
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));

    if entries.is_empty() {
        return "- none".to_string();
    }

    entries
        .into_iter()
        .map(|(name, kind)| format!("- {}: {}", name, io_kind_to_string(kind)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_needs(use_case: &ApplicationUseCase) -> String {
    if use_case.needs.is_empty() {
        return "- none".to_string();
    }

    use_case
        .needs
        .iter()
        .map(|need| match need {
            ApplicationNeeds::Permission(permission) => format!(
                "- permission target={} action={}",
                permission.target, permission.action
            ),
            ApplicationNeeds::Storage(storage) => format!("- storage entity={}", storage),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn describe_entity(entity: &CreatedDomainEntity) -> String {
    let fields = entity
        .fields
        .iter()
        .map(|(field, kind)| format!("{}: {}", field, kind))
        .collect::<Vec<_>>()
        .join(", ");

    let constructor = entity
        .fields
        .iter()
        .map(|(field, kind)| format!("{}: {}", field, kind))
        .collect::<Vec<_>>()
        .join(", ");

    let mut methods = Vec::new();
    if entity.fields.iter().any(|(field, _)| field == "id") {
        methods.push("- id() is available through the Entity trait when imported".to_string());
    }
    if entity.fields.iter().any(|(field, _)| field == "name") {
        methods
            .push("- name() is available through the NamedEntity trait when imported".to_string());
    }
    for (field, kind) in &entity.fields {
        if field != "id" && field != "name" {
            methods.push(format!("- {}() -> {}", field, kind));
        }
    }

    format!(
        "Entity {}\nFields: {}\nConstructor: {}::new({})\nMethods:\n{}",
        entity.name,
        fields,
        entity.name,
        constructor,
        if methods.is_empty() {
            "- none".to_string()
        } else {
            methods.join("\n")
        }
    )
}

fn available_services(use_case: &ApplicationUseCase) -> String {
    let mut services = Vec::new();

    if let Some(storage_entity) = storage_need(use_case) {
        services.push(format!(
            "- self.storage: Storage<{}> with async methods save_one(data) -> Result<{}, String>, find_one(id) -> Result<Option<{}>, String>, find_many(ids) -> Result<Vec<{}>, String>, list(query) -> Result<Vec<{}>, String>, update_one(id, data) -> Result<{}, String>, delete(id) -> Result<{}, String>",
            storage_entity,
            storage_entity,
            storage_entity,
            storage_entity,
            storage_entity,
            storage_entity,
            storage_entity,
        ));
    }

    if let Some((target, action)) = permission_need(use_case) {
        services.push(format!(
            "- self.permission_service.check_permission(user, DomainTargetPermission::{}, DomainActionPermission::{}) -> Result<bool, String>",
            target.to_upper_camel_case(),
            action.to_upper_camel_case(),
        ));
    }

    if services.is_empty() {
        return "- no injected services".to_string();
    }

    services.join("\n")
}

fn available_domain_structures(created_domains: &CreatedDomains) -> String {
    if created_domains.entities.is_empty() {
        return "- no domain entities available".to_string();
    }

    let mut entities = created_domains
        .entities
        .values()
        .map(describe_entity)
        .collect::<Vec<_>>();
    entities.sort();
    entities
        .into_iter()
        .map(|entity| format!("- {}", entity.replace('\n', "\n  ")))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_constructor_call(
    storage_entity: &str,
    arg_map: &std::collections::HashMap<String, String>,
    created_domains: &CreatedDomains,
) -> Result<String, String> {
    let entity = created_domains.entities.get(storage_entity).ok_or_else(|| {
        format!(
            "Use case references unknown storage entity '{}' while building constructor args",
            storage_entity
        )
    })?;

    let mut args = Vec::new();
    for (field_name, field_type) in &entity.fields {
        if let Some(expr) = arg_map.get(field_name) {
            args.push(expr.clone());
            continue;
        }

        if field_name == "id" && field_type == "EntityId" {
            args.push("EntityId::default()".to_string());
            continue;
        }

        return Err(format!(
            "Use case mapping for '{}' is missing required field '{}' to build {}::new(...)",
            storage_entity, field_name, storage_entity
        ));
    }

    Ok(format!("{}::new({})", storage_entity, args.join(", ")))
}

fn render_storage_arg(
    storage_entity: &str,
    arg: &ReturnArg,
    created_domains: &CreatedDomains,
) -> Result<String, String> {
    match arg {
        ReturnArg::Expr(expr) => Ok(expr.clone()),
        ReturnArg::Mapping(map) => render_constructor_call(storage_entity, map, created_domains),
        ReturnArg::Args(args) => {
            let rendered = args
                .iter()
                .map(|item| render_storage_arg(storage_entity, item, created_domains))
                .collect::<Result<Vec<String>, String>>()?;
            Ok(rendered.join(", "))
        }
    }
}

fn indent_block(block: &str, indent: &str) -> String {
    block
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("{}{}", indent, line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn sanitize_ai_logic(generated: &str) -> Option<String> {
    let trimmed = generated.trim();
    if trimmed.is_empty() {
        return None;
    }

    // If the model echoes the prompt/instructions instead of code, reject it.
    let looks_like_prompt_echo = [
        "You generate Rust code for a use case body",
        "Function to implement:",
        "Mission:",
        "Constraints:",
        "Skeleton:",
    ]
    .iter()
    .any(|marker| trimmed.contains(marker));
    if looks_like_prompt_echo {
        return None;
    }

    let without_fences = if trimmed.starts_with("```") {
        let mut lines = trimmed.lines();
        let _ = lines.next();
        let mut body_lines = lines.collect::<Vec<&str>>();
        if body_lines.last().map(|line| line.trim()) == Some("```") {
            body_lines.pop();
        }
        body_lines.join("\n").trim().to_string()
    } else {
        trimmed.to_string()
    };

    if without_fences.trim().is_empty() {
        None
    } else {
        Some(without_fences)
    }
}

fn build_ai_prompt(
    use_case: &ApplicationUseCase,
    created_domains: &CreatedDomains,
    output_type: &str,
    skeleton: &str,
) -> String {
    let function_signature = format!(
        "async fn execute(&self, user: EntityId, input: {name}Input) -> Result<{output}, {name}Error>",
        name = use_case.name,
        output = output_type,
    );
    let entity_context = storage_need(use_case)
        .and_then(|name| created_domains.entities.get(name))
        .map(describe_entity)
        .unwrap_or_else(|| "No domain entity context available.".to_string());

    let errors = if use_case.errors.is_empty() {
        "- use the generated error enum variants visible in the skeleton".to_string()
    } else {
        use_case
            .errors
            .iter()
            .map(|error| format!("- {}", error))
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        "You generate Rust code for a use case body. Return only the Rust statements that belong inside the function below. Do not return markdown, comments, or the function signature.\n\nFunction to implement:\n{function_signature}\nExpected return type: Result<{output}, {name}Error>\n\nMission:\n{mission}\n\nInputs:\n{inputs}\n\nOutputs:\n{outputs}\n\nNeeds:\n{needs}\n\nDeclared errors:\n{errors}\n\nAvailable services:\n{services}\n\nAvailable domain structures:\n{domain_structures}\n\nPrimary domain context:\n{entity_context}\n\nConstraints:\n- Use only imports, structs, traits and services already available in the skeleton.\n- Prefer the generated input/output/error structs from the skeleton instead of inventing new types.\n- Use only the domain entities listed above when you need a storage entity or related methods.\n- Map service/storage failures with .map_err({name}Error::Unknown)? unless a more specific generated error variant exists.\n- If a permission check is required, return {name}Error::Forbidden when permission is false.\n- If an item lookup can fail and {name}Error::NotFound exists, use it for the missing entity case.\n- The result must compile as the body of execute.\n\nSkeleton:\n{skeleton}\n",
        name = use_case.name,
        output = output_type,
        mission = use_case.ia.as_deref().unwrap_or_default(),
        inputs = format_io_entries(&use_case.inputs),
        outputs = format_io_entries(&use_case.outputs),
        needs = format_needs(use_case),
        errors = errors,
        services = available_services(use_case),
        domain_structures = available_domain_structures(created_domains),
        entity_context = entity_context,
        skeleton = skeleton,
        function_signature = function_signature,
    )
}

fn render_use_case_file(
    use_case: &ApplicationUseCase,
    created_domains: &CreatedDomains,
) -> Result<String, String> {
    let input_fields = use_case
        .inputs
        .iter()
        .map(|(name, typ)| format!("    pub {}: {},", name, io_kind_to_string(typ)))
        .collect::<Vec<String>>()
        .join("\n");

    let output_fields = if use_case.outputs.is_empty() {
        String::new()
    } else {
        use_case
            .outputs
            .iter()
            .map(|(name, typ)| format!("    pub {}: {},", name, io_kind_to_string(typ)))
            .collect::<Vec<String>>()
            .join("\n")
    };

    let explicit_entity_id_input = explicit_entity_id_input_name(use_case);
    let has_entity_id_input = explicit_entity_id_input.is_some();
    let mut error_variants_list = if use_case.errors.is_empty() {
        vec!["Unknown(String)".to_string()]
    } else {
        use_case.errors.clone()
    };

    let has_unknown = error_variants_list.iter().any(|err| {
        err == "Unknown"
            || err == "Unknown(String)"
            || err == "Unknown()"
            || err.starts_with("Unknown(")
    });
    if !has_unknown {
        error_variants_list.push("Unknown(String)".to_string());
    }

    let error_variants_list = error_variants_list
        .into_iter()
        .map(|err| {
            if err == "Unknown" {
                "Unknown(String)".to_string()
            } else {
                err
            }
        })
        .collect::<Vec<String>>();

    let error_variants = error_variants_list
        .iter()
        .map(|err| {
            if err.ends_with(')') {
                format!("    {},", err)
            } else {
                format!("    {},", err)
            }
        })
        .collect::<Vec<String>>()
        .join("\n");

    let effective_storage_entity = inferred_storage_need(use_case);
    let mut domain_types = use_case
        .inputs
        .iter()
        .map(|(_, typ)| base_type(&io_kind_to_string(typ)).to_string())
        .collect::<Vec<String>>();
    domain_types.extend(
        use_case
            .outputs
            .iter()
            .map(|(_, typ)| base_type(&io_kind_to_string(typ)).to_string()),
    );
    let storage_entity = effective_storage_entity.as_deref().unwrap_or("()");

    let output_type = if !use_case.outputs.is_empty() {
        if use_case.outputs.len() == 1 && use_case.outputs.iter().next().unwrap().0 == "value" {
            format!(
                "{}",
                io_kind_to_string(use_case.outputs.iter().next().unwrap().1)
            )
        } else {
            format!("{}Output", use_case.name)
        }
    } else if let Some(ret_spec) = &use_case.returns {
        // Allow special keywords or structured calls to map to storage/infrastructure results
        match &ret_spec.call {
            ReturnCall::Expr(s) if s == "storage" || s == "infrastructure" => {
                storage_entity.to_string()
            }
            ReturnCall::Expr(s) => s.clone(),
            ReturnCall::StorageCall { .. } => storage_entity.to_string(),
            ReturnCall::InfrastructureCall { .. } => storage_entity.to_string(),
        }
    } else {
        "()".to_string()
    };
    let storage_entity_has_entity_id = created_domains
        .entities
        .get(storage_entity)
        .map(|entity| entity.fields.iter().any(|(field, _)| field == "id"))
        .unwrap_or(false);
    let uses_entity_id = has_entity_id_input || storage_entity_has_entity_id;
    let uses_user_id = domain_types.iter().any(|t| t == "UserId");
    let has_permission = permission_need(use_case).is_some();
    let mut has_storage = effective_storage_entity.is_some();
    if let Some(ret) = &use_case.returns {
        match &ret.call {
            ReturnCall::Expr(s)
                if s.starts_with("storage.") || s.starts_with("infrastructure.") =>
            {
                has_storage = true;
            }
                ReturnCall::StorageCall { .. } => {
                has_storage = true;
            }
            _ => {}
        }
    }

    // Do not assume defaults: if the use case depends on storage, require an explicit `returns` spec
    if effective_storage_entity.is_some() && use_case.returns.is_none() {
        return Err(format!(
            "Use case '{}' depends on storage; please provide a `returns` specification with an explicit call (e.g. 'storage.find_one(input.id)')",
            use_case.name
        ));
    }

    let mut imports = Vec::new();
    // Collect domain-level symbols (entities and permission enums) and
    // render them in a single `use crate::domains::{...};` line to avoid
    // emitting multiple, potentially overlapping import statements.
    let mut domain_symbols = collect_domain_imports(use_case, effective_storage_entity.as_deref())
        .into_iter()
        .collect::<std::collections::HashSet<String>>();

    if has_permission {
        domain_symbols.insert("DomainActionPermission".to_string());
        domain_symbols.insert("DomainTargetPermission".to_string());
    }

    if !domain_symbols.is_empty() {
        let mut symbols = domain_symbols.into_iter().collect::<Vec<String>>();
        symbols.sort();
        imports.push(format!("use crate::domains::{{{}}};", symbols.join(", ")));
    }

    let mut common_imports = vec!["UseCase".to_string()];
    if has_storage {
        common_imports.push("Storage".to_string());
    }
    if uses_entity_id {
        common_imports.push("EntityId".to_string());
    }
    let use_case_snake = use_case.name.to_snake_case();
    let needs_list_query_types = use_case_snake.starts_with("list_")
        || use_case_snake.starts_with("search_")
        || matches!(
            use_case.returns.as_ref().map(|ret| &ret.call),
            Some(ReturnCall::StorageCall { method, .. }) if method == "list"
        );
    if needs_list_query_types {
        common_imports.push("StorageListQuery".to_string());
        common_imports.push("StoragePredicate".to_string());
        common_imports.push("StoragePredicateOperator".to_string());
    }
    imports.push(format!("use common::{{{}}};", common_imports.join(", ")));

    if has_permission {
        imports.push("use user_permission::PermissionServiceTrait;".to_string());
    }
    if uses_user_id {
        imports.push("use user::UserId;".to_string());
    }

    let trait_decl = format!(
        "pub trait __USE_CASE__UseCaseTrait: UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> + Send + Sync {{}}\n\nimpl<T> __USE_CASE__UseCaseTrait for T where T: UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> + Send + Sync {{}}"
    );

    let (struct_decl, impl_block, permission_check, execute_logic) = if has_storage
        && has_permission
    {
        let (target, action) = permission_need(use_case).unwrap();
        let target_variant = target.to_upper_camel_case();
        let action_variant = action.to_upper_camel_case();
        let permission_check = format!(
            "        let has_permission = self\n            .permission_service\n            .check_permission(\n                user,\n                DomainTargetPermission::{},\n                DomainActionPermission::{},\n            )\n            .await\n            .map_err(__USE_CASE__Error::Unknown)?;\n\n        if !has_permission {{\n            return Err(__USE_CASE__Error::Forbidden);\n        }}\n",
            target_variant, action_variant
        );

        let execute_logic = if action == "read"
            && output_type == storage_entity
            && has_entity_id_input
        {
            let id_field = explicit_entity_id_input
                .clone()
                .unwrap_or_else(|| "id".to_string());
            format!(
                "        self.storage\n            .find_one(input.{id_field})\n            .await\n            .map_err(__USE_CASE__Error::Unknown)?\n            .ok_or(__USE_CASE__Error::NotFound)",
                id_field = id_field
            )
        } else if action == "delete" && has_entity_id_input {
            let id_field = explicit_entity_id_input
                .clone()
                .unwrap_or_else(|| "id".to_string());
            format!(
                "        self.storage\n            .delete(input.{id_field})\n            .await\n            .map_err(__USE_CASE__Error::Unknown)",
                id_field = id_field
            )
        } else {
            format!(
                "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
                use_case.name
            )
        };

        let impl_block = format!(
            "impl<S, P> __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync\n{{\n    pub fn new(storage: S, permission_service: P) -> Self {{\n        Self {{\n            storage,\n            permission_service,\n        }}\n    }}\n}}\n\nimpl<S, P> UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync\n{{\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {{\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }}\n}}",
            storage_entity, storage_entity
        );

        let input_name = "input";
        let impl_block = impl_block.replace(
            "input: __USE_CASE__Input",
            &format!("{}: __USE_CASE__Input", input_name),
        );

        (
            format!(
                "pub struct __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,\n{{\n    storage: S,\n    permission_service: P,\n}}",
                storage_entity
            ),
            impl_block,
            permission_check,
            execute_logic,
        )
    } else if has_storage {
        let execute_logic = format!(
            "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
            use_case.name
        );

        let impl_block = format!(
            "impl<S> __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync\n{{\n    pub fn new(storage: S) -> Self {{\n        Self {{ storage }}\n    }}\n}}\n\nimpl<S> UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync\n{{\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {{\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }}\n}}",
            storage_entity, storage_entity
        );

        let impl_block = impl_block.replace("user: EntityId", "user: EntityId");
        let impl_block: String =
            impl_block.replace("input: __USE_CASE__Input", "input: __USE_CASE__Input");

        (
            format!(
                "pub struct __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync,\n{{\n    storage: S,\n}}",
                storage_entity
            ),
            impl_block,
            String::new(),
            execute_logic,
        )
    } else {
        let impl_block = "impl __USE_CASE__UseCase {\n    pub fn new() -> Self {\n        Self\n    }\n}\n\nimpl UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase {\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }\n}".to_string();

        (
            "pub struct __USE_CASE__UseCase;".to_string(),
            impl_block,
            String::new(),
            format!(
                "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
                use_case.name
            ),
        )
    };

    // allow overriding the generated execute logic with an explicit `returns` spec
    let mut execute_logic = execute_logic;
    if let Some(ret_spec) = &use_case.returns {
        match &ret_spec.call {
            ReturnCall::Expr(expr) => {
                if output_type == "()" {
                    execute_logic = format!("        {}", expr);
                } else {
                    execute_logic = format!("        Ok({})", expr);
                }
            }
            ReturnCall::StorageCall {
                method,
                limit,
                offset,
                predicates,
                arg,
            } => {
                // Build call expression
                let mut call_expr = if method == "find_one" {
                    let a = arg.as_ref().ok_or_else(|| {
                        format!(
                            "Use case '{}' returns.storage.find_one requires 'arg'",
                            use_case.name
                        )
                    })?;
                    let rendered = render_storage_arg(storage_entity, a, created_domains)?;
                    format!("self.storage.find_one({})", rendered)
                } else if method == "update_one" {
                    let a = arg.as_ref().ok_or_else(|| {
                        format!(
                            "Use case '{}' returns.storage.update_one requires 'arg'",
                            use_case.name
                        )
                    })?;
                    match a {
                        ReturnArg::Args(items) if items.len() == 2 => {
                            let id_expr = render_storage_arg(storage_entity, &items[0], created_domains)?;
                            let data_expr = render_storage_arg(storage_entity, &items[1], created_domains)?;
                            format!("self.storage.update_one({}, {})", id_expr, data_expr)
                        }
                        ReturnArg::Args(items) => {
                            return Err(format!(
                                "Use case '{}' returns.storage.update_one requires exactly 2 args, got {}",
                                use_case.name,
                                items.len()
                            ));
                        }
                        other => {
                            return Err(format!(
                                "Use case '{}' returns.storage.update_one requires an array arg, got {:?}",
                                use_case.name,
                                other
                            ));
                        }
                    }
                } else if method == "list" {
                    let lim = limit.unwrap_or(100);
                    let off = offset.unwrap_or(0);
                    let preds = if let Some(ps) = predicates {
                        ps.iter()
                            .map(|p| format!("StoragePredicate {{ field: \"{}\".to_string(), operator: StoragePredicateOperator::{}, value: {} }}", p.field, p.operator, p.value))
                            .collect::<Vec<String>>()
                            .join(", ")
                    } else {
                        String::new()
                    };
                    if preds.is_empty() {
                        format!(
                            "self.storage.list(StorageListQuery {{ limit: {}, offset: {}, predicates: vec![] }})",
                            lim, off
                        )
                    } else {
                        format!(
                            "self.storage.list(StorageListQuery {{ limit: {}, offset: {}, predicates: vec![{}] }})",
                            lim, off, preds
                        )
                    }
                } else {
                    // generic storage method with optional arg(s)
                    if let Some(a) = arg {
                        let rendered = render_storage_arg(storage_entity, a, created_domains)?;
                        format!("self.storage.{}({})", method, rendered)
                    } else {
                        format!("self.storage.{}()", method)
                    }
                };
                if !call_expr.contains(".await") {
                    call_expr = format!("{}.await", call_expr);
                }

                let is_option = method == "find_one";
                let on_err_mapping = ret_spec
                    .on_err
                    .as_ref()
                    .map(|v| v.as_str())
                    .unwrap_or("Unknown");
                let on_none_mapping = ret_spec.on_none.as_ref().map(|v| v.as_str());

                if is_option {
                    let map_err = if on_err_mapping == "Unknown" {
                        ".map_err(__USE_CASE__Error::Unknown)?".to_string()
                    } else {
                        format!(".map_err(__USE_CASE__Error::{})?", on_err_mapping)
                    };
                    if let Some(on_none) = on_none_mapping {
                        execute_logic = format!(
                            "        {}{} .ok_or(__USE_CASE__Error::{} )",
                            call_expr, map_err, on_none
                        );
                    } else {
                        execute_logic = format!(
                            "        {}{} .ok_or(__USE_CASE__Error::NotFound)",
                            call_expr, map_err
                        );
                    }
                } else {
                    // assume Result<T, E>
                    let mut wrapped = false;
                    if use_case.outputs.len() == 1 {
                        let (field_name, field_kind) = use_case.outputs.iter().next().unwrap();
                        let kind_str = io_kind_to_string(field_kind);
                        if kind_str.starts_with("Vec<") {
                            if on_err_mapping == "Unknown" {
                                execute_logic = format!(
                                    "        let res = {}.map_err(__USE_CASE__Error::Unknown)?;\n        Ok(__USE_CASE__Output {{ {}: res }})",
                                    call_expr, field_name
                                );
                            } else {
                                execute_logic = format!(
                                    "        let res = {}.map_err(__USE_CASE__Error::{})?;\n        Ok(__USE_CASE__Output {{ {}: res }})",
                                    call_expr, on_err_mapping, field_name
                                );
                            }
                            wrapped = true;
                        }
                    }
                    if !wrapped {
                        if on_err_mapping == "Unknown" {
                            execute_logic = format!(
                                "        {}.map_err(__USE_CASE__Error::Unknown)",
                                call_expr
                            );
                        } else {
                            execute_logic = format!(
                                "        {}.map_err(__USE_CASE__Error::{})",
                                call_expr, on_err_mapping
                            );
                        }
                    }
                }
            }
            ReturnCall::InfrastructureCall { method, args } => {
                let args_str = if let Some(a) = args {
                    a.join(", ")
                } else {
                    String::new()
                };
                let mut call_expr = if args_str.is_empty() {
                    format!("self.{}()", method)
                } else {
                    format!("self.{}({})", method, args_str)
                };
                if !call_expr.contains(".await") {
                    call_expr = format!("{}.await", call_expr);
                }
                let on_err_mapping = ret_spec
                    .on_err
                    .as_ref()
                    .map(|v| v.as_str())
                    .unwrap_or("Unknown");
                if on_err_mapping == "Unknown" {
                    execute_logic =
                        format!("        {}.map_err(__USE_CASE__Error::Unknown)", call_expr);
                } else {
                    execute_logic = format!(
                        "        {}.map_err(__USE_CASE__Error::{})",
                        call_expr, on_err_mapping
                    );
                }
            }
        }
    }

    let template = include_str!("templates/applications_use_case.txt");

    let imports_joined = imports.join("\n");
    let skeleton = apply_template(
        template,
        &[
            ("__IMPORTS__", &imports_joined),
            ("__INPUT_FIELDS__", &input_fields),
            ("__OUTPUT_FIELDS__", &output_fields),
            ("__ERROR_VARIANTS__", &error_variants),
            ("__TRAIT_DECL__", &trait_decl),
            ("__STRUCT_DECL__", &struct_decl),
            ("__IMPL_BLOCK__", &impl_block),
            (
                "__PERMISSION_CHECK__",
                "        /* IA_PERMISSION_OR_LOGIC */",
            ),
            ("__EXECUTE_LOGIC__", "        /* IA_LOGIC */"),
            ("__OUTPUT_TYPE__", &output_type),
            ("__USE_CASE__", &use_case.name),
        ],
    );

    let default_permission_check = permission_check;
    let default_execute_logic = execute_logic;
    let (permission_check, execute_logic) = if use_case.ia.is_some() {
        let generated = generate_logic(&build_ai_prompt(
            use_case,
            created_domains,
            &output_type,
            &skeleton,
        ))?;
        if let Some(generated_logic) = sanitize_ai_logic(&generated) {
            (String::new(), indent_block(&generated_logic, "        "))
        } else {
            (default_permission_check, default_execute_logic)
        }
    } else {
        (default_permission_check, default_execute_logic)
    };

    Ok(apply_template(
        template,
        &[
            ("__IMPORTS__", &imports_joined),
            ("__INPUT_FIELDS__", &input_fields),
            ("__OUTPUT_FIELDS__", &output_fields),
            ("__ERROR_VARIANTS__", &error_variants),
            ("__TRAIT_DECL__", &trait_decl),
            ("__STRUCT_DECL__", &struct_decl),
            ("__IMPL_BLOCK__", &impl_block),
            ("__PERMISSION_CHECK__", &permission_check),
            ("__EXECUTE_LOGIC__", &execute_logic),
            ("__OUTPUT_TYPE__", &output_type),
            ("__USE_CASE__", &use_case.name),
        ],
    ))
}

fn generate_use_case(
    path: &str,
    use_case: &ApplicationUseCase,
    created_domains: &CreatedDomains,
    application_modules: &mut Vec<String>,
) -> Result<(), String> {
    let module_name = use_case.name.to_snake_case();
    let file = format!("{}.rs", module_name);
    let file_path = format!("{}/src/applications/{}", path, file);

    application_modules.push(module_name);

    create_file(
        &file_path,
        &render_use_case_file(use_case, created_domains)?,
    )
}

fn generate_application(
    path: &str,
    application: &CrateApplication,
    created_domains: &CreatedDomains,
    application_modules: &mut Vec<String>,
) -> Result<(), String> {
    application
        .use_cases
        .iter()
        .try_for_each(|x| generate_use_case(path, x, created_domains, application_modules))
}

pub fn generate_applications(
    path: &str,
    applications: Vec<CrateApplication>,
    created_domains: &CreatedDomains,
) -> Result<(), String> {
    let mut application_modules = Vec::new();

    create_folder(&application_path(path))?;
    applications.iter().try_for_each(|x| {
        generate_application(path, x, created_domains, &mut application_modules)
    })?;
    create_file(
        &application_file_path(path),
        &render_module_exports(&application_modules),
    )?;
    Ok(())
}
