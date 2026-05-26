use super::{
    execute_logic::render_execute_logic, trait_decl::render_trait_decl, use_case_helpers::*,
};
use crate::{
    error::{CoreError, GenerateError},
    generate::{context::GenerateContext, writer::apply_template},
    ir::{ApplicationUseCase, ReturnCall},
};
use heck::ToUpperCamelCase;
use std::collections::HashSet;

fn build_ai_prompt(
    uc: &ApplicationUseCase,
    ctx: &GenerateContext,
    output_type: &str,
    skeleton: &str,
) -> String {
    let fn_sig = format!(
        "async fn execute(&self, user: EntityId, input: {name}Input) -> Result<{output}, {name}Error>",
        name = uc.name,
        output = output_type
    );
    let entity_ctx = storage_need(uc)
        .and_then(|n| ctx.created_domains.entities.get(n))
        .map(describe_entity)
        .unwrap_or_else(|| "No domain entity context available.".to_string());
    let errors = if uc.errors.is_empty() {
        "- use the generated error enum variants visible in the skeleton".to_string()
    } else {
        uc.errors
            .iter()
            .map(|e| format!("- {}", e))
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "You generate Rust code for a use case body. Return only the Rust statements that belong inside the function below. Do not return markdown, comments, or the function signature.\n\nFunction to implement:\n{fn_sig}\n\nMission:\n{mission}\n\nInputs:\n{inputs}\n\nOutputs:\n{outputs}\n\nNeeds:\n{needs}\n\nDeclared errors:\n{errors}\n\nAvailable services:\n{services}\n\nAvailable domain structures:\n{domain_structures}\n\nPrimary domain context:\n{entity_ctx}\n\nConstraints:\n- Use only imports, structs, traits and services already available in the skeleton.\n- Map service/storage failures with .map_err({name}Error::Unknown)? unless a more specific variant exists.\n- If a permission check is required, return {name}Error::Forbidden when permission is false.\n- If an item lookup can fail and {name}Error::NotFound exists, use it for the missing entity case.\n- The result must compile as the body of execute.\n\nSkeleton:\n{skeleton}\n",
        name = uc.name,
        fn_sig = fn_sig,
        mission = uc.ia.as_deref().unwrap_or_default(),
        inputs = format_io_entries(&uc.inputs),
        outputs = format_io_entries(&uc.outputs),
        needs = format_needs(uc),
        errors = errors,
        services = available_services(uc),
        domain_structures = available_domain_structures(&ctx.created_domains),
        entity_ctx = entity_ctx,
        skeleton = skeleton,
    )
}

fn build_struct_and_impl(
    uc: &ApplicationUseCase,
    storage_entity: &str,
    output_type: &str,
) -> (String, String, String, String) {
    let has_storage = inferred_storage_need(uc).is_some()
        || matches!(
            uc.returns.as_ref().map(|r| &r.call),
            Some(ReturnCall::StorageCall { .. })
        );
    let has_permission = permission_need(uc).is_some();
    let explicit_id = explicit_entity_id_input_name(uc);
    let has_entity_id_input = explicit_id.is_some();
    let _storage_entity_has_id = false;

    if has_storage && has_permission {
        let (target, action) = permission_need(uc).unwrap();
        let perm_check = format!(
            "        let has_permission = self\n            .permission_service\n            .check_permission(\n                user,\n                DomainTargetPermission::{},\n                DomainActionPermission::{},\n            )\n            .await\n            .map_err(__USE_CASE__Error::Unknown)?;\n\n        if !has_permission {{\n            return Err(__USE_CASE__Error::Forbidden);\n        }}\n",
            target.to_upper_camel_case(),
            action.to_upper_camel_case()
        );
        let exec = if action == "read" && output_type == storage_entity && has_entity_id_input {
            let id = explicit_id.clone().unwrap_or_else(|| "id".to_string());
            format!(
                "        self.storage\n            .find_one(input.{})\n            .await\n            .map_err(__USE_CASE__Error::Unknown)?\n            .ok_or(__USE_CASE__Error::NotFound)",
                id
            )
        } else if action == "delete" && has_entity_id_input {
            let id = explicit_id.clone().unwrap_or_else(|| "id".to_string());
            format!(
                "        self.storage\n            .delete(input.{})\n            .await\n            .map_err(__USE_CASE__Error::Unknown)",
                id
            )
        } else {
            format!(
                "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
                uc.name
            )
        };
        let struct_decl = format!(
            "pub struct __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync,\n{{\n    storage: S,\n    permission_service: P,\n}}",
            storage_entity
        );
        let impl_block = format!(
            "impl<S, P> __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync\n{{\n    pub fn new(storage: S, permission_service: P) -> Self {{ Self {{ storage, permission_service }} }}\n}}\n\nimpl<S, P> UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase<S, P>\nwhere\n    S: Storage<{}> + Send + Sync,\n    P: PermissionServiceTrait<DomainTargetPermission, DomainActionPermission> + Send + Sync\n{{\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {{\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }}\n}}",
            storage_entity, storage_entity
        );
        (struct_decl, impl_block, perm_check, exec)
    } else if has_storage {
        let exec = format!(
            "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
            uc.name
        );
        let struct_decl = format!(
            "pub struct __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync,\n{{\n    storage: S,\n}}",
            storage_entity
        );
        let impl_block = format!(
            "impl<S> __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync\n{{\n    pub fn new(storage: S) -> Self {{ Self {{ storage }} }}\n}}\n\nimpl<S> UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase<S>\nwhere\n    S: Storage<{}> + Send + Sync\n{{\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {{\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }}\n}}",
            storage_entity, storage_entity
        );
        (struct_decl, impl_block, String::new(), exec)
    } else {
        let exec = format!(
            "        Err(__USE_CASE__Error::Unknown(\"unsupported use case configuration: {}\".to_string()))",
            uc.name
        );
        let impl_block = "impl __USE_CASE__UseCase {\n    pub fn new() -> Self { Self }\n}\n\nimpl UseCase<__USE_CASE__Input, __OUTPUT_TYPE__, __USE_CASE__Error> for __USE_CASE__UseCase {\n    async fn execute(&self, user: EntityId, input: __USE_CASE__Input) -> Result<__OUTPUT_TYPE__, __USE_CASE__Error> {\n__PERMISSION_CHECK__\n__EXECUTE_LOGIC__\n    }\n}".to_string();
        (
            "pub struct __USE_CASE__UseCase;".to_string(),
            impl_block,
            String::new(),
            exec,
        )
    }
}

/// Renders the complete Rust file content for a use case.
pub fn render_use_case_file(
    uc: &ApplicationUseCase,
    ctx: &GenerateContext,
) -> Result<String, CoreError> {
    let effective_storage = inferred_storage_need(uc);

    if effective_storage.is_some() && uc.returns.is_none() {
        return Err(CoreError::Generate(GenerateError::Template {
            template: format!("use_case:{}", uc.name),
            reason: "depends on storage; provide a `returns` specification".to_string(),
        }));
    }

    let storage_entity = effective_storage.as_deref().unwrap_or("()");

    let output_type = if !uc.outputs.is_empty() {
        if uc.outputs.len() == 1 && uc.outputs.iter().next().unwrap().0 == "value" {
            io_kind_to_string(uc.outputs.iter().next().unwrap().1)
        } else {
            format!("{}Output", uc.name)
        }
    } else if let Some(ret) = &uc.returns {
        match &ret.call {
            ReturnCall::Expr(s) if s == "storage" || s == "infrastructure" => {
                storage_entity.to_string()
            }
            ReturnCall::Expr(s) => s.clone(),
            ReturnCall::StorageCall { .. } | ReturnCall::InfrastructureCall { .. } => {
                storage_entity.to_string()
            }
        }
    } else {
        "()".to_string()
    };

    let input_fields = {
        let mut v: Vec<_> = uc.inputs.iter().collect();
        v.sort_by(|(a, _), (b, _)| a.cmp(b));
        v.iter()
            .map(|(n, t)| format!("    pub {}: {},", n, io_kind_to_string(t)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let output_fields = if uc.outputs.is_empty() {
        String::new()
    } else {
        let mut v: Vec<_> = uc.outputs.iter().collect();
        v.sort_by(|(a, _), (b, _)| a.cmp(b));
        v.iter()
            .map(|(n, t)| format!("    pub {}: {},", n, io_kind_to_string(t)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut error_variants_list = if uc.errors.is_empty() {
        vec!["Unknown(String)".to_string()]
    } else {
        uc.errors.clone()
    };
    let has_unknown = error_variants_list.iter().any(|e| e.starts_with("Unknown"));
    if !has_unknown {
        error_variants_list.push("Unknown(String)".to_string());
    }
    let error_variants_list: Vec<String> = error_variants_list
        .into_iter()
        .map(|e| {
            if e == "Unknown" {
                "Unknown(String)".to_string()
            } else {
                e
            }
        })
        .collect();
    let error_variants = error_variants_list
        .iter()
        .map(|e| format!("    {},", e))
        .collect::<Vec<_>>()
        .join("\n");

    let uses_entity_id = explicit_entity_id_input_name(uc).is_some()
        || ctx
            .created_domains
            .entities
            .get(storage_entity)
            .map(|e| e.fields.iter().any(|(f, _)| f == "id"))
            .unwrap_or(false);
    let uses_user_id = uc
        .inputs
        .values()
        .chain(uc.outputs.values())
        .any(|k| base_type(&io_kind_to_string(k)) == "UserId");
    let has_permission = permission_need(uc).is_some();
    let has_storage_flag = inferred_storage_need(uc).is_some()
        || matches!(
            uc.returns.as_ref().map(|r| &r.call),
            Some(ReturnCall::StorageCall { .. })
        );
    let needs_list_query = {
        use heck::ToSnakeCase;
        let snake = uc.name.to_snake_case();
        snake.starts_with("list_")
            || snake.starts_with("search_")
            || matches!(uc.returns.as_ref().map(|r| &r.call), Some(ReturnCall::StorageCall { method, .. }) if method == "list")
    };

    let mut domain_symbols: HashSet<String> =
        collect_domain_imports(uc, effective_storage.as_deref())
            .into_iter()
            .collect();
    if has_permission {
        domain_symbols.insert("DomainActionPermission".to_string());
        domain_symbols.insert("DomainTargetPermission".to_string());
    }

    let mut imports = Vec::new();
    if !domain_symbols.is_empty() {
        let mut syms: Vec<String> = domain_symbols.into_iter().collect();
        syms.sort();
        imports.push(format!("use crate::domains::{{{}}};", syms.join(", ")));
    }
    let mut common = vec!["UseCase".to_string()];
    if has_storage_flag {
        common.push("Storage".to_string());
    }
    if uses_entity_id {
        common.push("EntityId".to_string());
    }
    if needs_list_query {
        common.extend([
            "StorageListQuery".to_string(),
            "StoragePredicate".to_string(),
            "StoragePredicateOperator".to_string(),
        ]);
    }
    imports.push(format!("use common::{{{}}};", common.join(", ")));
    if has_permission {
        imports.push("use user_permission::PermissionServiceTrait;".to_string());
    }
    if uses_user_id {
        imports.push("use user::UserId;".to_string());
    }

    let trait_decl = render_trait_decl(&uc.name, &output_type);
    let (struct_decl, impl_block, perm_check, default_exec) =
        build_struct_and_impl(uc, storage_entity, &output_type);

    let template = include_str!("../templates/applications_use_case.txt");
    let imports_str = imports.join("\n");

    let skeleton = apply_template(
        template,
        &[
            ("__IMPORTS__", &imports_str),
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
            ("__USE_CASE__", &uc.name),
        ],
    );

    let execute_logic = render_execute_logic(
        uc,
        &ctx.created_domains,
        storage_entity,
        &output_type,
        &default_exec,
    )
    .map_err(|r| {
        CoreError::Generate(GenerateError::Template {
            template: format!("use_case:{}", uc.name),
            reason: r,
        })
    })?;

    let (final_perm_check, final_exec) = if uc.ia.is_some() {
        if let Some(logic_gen) = ctx.logic_gen {
            let prompt = build_ai_prompt(uc, ctx, &output_type, &skeleton);
            match logic_gen.generate_logic(&prompt) {
                Ok(generated) => {
                    if let Some(clean) = sanitize_ai_logic(&generated) {
                        (String::new(), indent_block(&clean, "        "))
                    } else {
                        (perm_check, execute_logic)
                    }
                }
                Err(_) => (perm_check, execute_logic),
            }
        } else {
            (perm_check, execute_logic)
        }
    } else {
        (perm_check, execute_logic)
    };

    Ok(apply_template(
        template,
        &[
            ("__IMPORTS__", &imports_str),
            ("__INPUT_FIELDS__", &input_fields),
            ("__OUTPUT_FIELDS__", &output_fields),
            ("__ERROR_VARIANTS__", &error_variants),
            ("__TRAIT_DECL__", &trait_decl),
            ("__STRUCT_DECL__", &struct_decl),
            ("__IMPL_BLOCK__", &impl_block),
            ("__PERMISSION_CHECK__", &final_perm_check),
            ("__EXECUTE_LOGIC__", &final_exec),
            ("__OUTPUT_TYPE__", &output_type),
            ("__USE_CASE__", &uc.name),
        ],
    ))
}
