use super::use_case_helpers::io_kind_to_string;
use crate::{
    generate::context::CreatedDomains,
    ir::{ApplicationUseCase, ReturnArg, ReturnCall, ReturnSpec},
};
use std::collections::HashMap;

fn render_constructor_call(
    storage_entity: &str,
    arg_map: &HashMap<String, String>,
    created: &CreatedDomains,
) -> Result<String, String> {
    let entity = created.entities.get(storage_entity).ok_or_else(|| {
        format!(
            "Unknown storage entity '{}' in constructor args",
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
            "Mapping for '{}' is missing field '{}' to build {}::new(...)",
            storage_entity, field_name, storage_entity
        ));
    }
    Ok(format!("{}::new({})", storage_entity, args.join(", ")))
}

fn render_storage_arg(
    storage_entity: &str,
    arg: &ReturnArg,
    created: &CreatedDomains,
) -> Result<String, String> {
    match arg {
        ReturnArg::Expr(expr) => Ok(expr.clone()),
        ReturnArg::Mapping(map) => render_constructor_call(storage_entity, map, created),
        ReturnArg::Args(args) => {
            let rendered: Result<Vec<_>, _> = args
                .iter()
                .map(|a| render_storage_arg(storage_entity, a, created))
                .collect();
            Ok(rendered?.join(", "))
        }
    }
}

/// Renders the execute body from a `returns` specification.
pub fn render_execute_logic(
    uc: &ApplicationUseCase,
    created: &CreatedDomains,
    storage_entity: &str,
    output_type: &str,
    default_logic: &str,
) -> Result<String, String> {
    let Some(ret_spec) = &uc.returns else {
        return Ok(default_logic.to_string());
    };

    match &ret_spec.call {
        ReturnCall::Expr(expr) => {
            if output_type == "()" {
                Ok(format!("        {}", expr))
            } else {
                Ok(format!("        Ok({})", expr))
            }
        }
        ReturnCall::StorageCall {
            method,
            limit,
            offset,
            predicates,
            arg,
        } => render_storage_call(
            uc,
            created,
            storage_entity,
            ret_spec,
            method,
            *limit,
            *offset,
            predicates,
            arg,
        ),
        ReturnCall::InfrastructureCall { method, args } => {
            let args_str = args.as_deref().unwrap_or(&[]).join(", ");
            let mut call = if args_str.is_empty() {
                format!("self.{}()", method)
            } else {
                format!("self.{}({})", method, args_str)
            };
            if !call.contains(".await") {
                call = format!("{}.await", call);
            }
            let on_err = ret_spec.on_err.as_deref().unwrap_or("Unknown");
            Ok(if on_err == "Unknown" {
                format!("        {}.map_err(__USE_CASE__Error::Unknown)", call)
            } else {
                format!("        {}.map_err(__USE_CASE__Error::{})", call, on_err)
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_storage_call(
    uc: &ApplicationUseCase,
    created: &CreatedDomains,
    storage_entity: &str,
    ret_spec: &ReturnSpec,
    method: &str,
    limit: Option<u32>,
    offset: Option<u32>,
    predicates: &Option<Vec<crate::ir::Predicate>>,
    arg: &Option<ReturnArg>,
) -> Result<String, String> {
    let mut call_expr = if method == "find_one" {
        let a = arg
            .as_ref()
            .ok_or_else(|| format!("returns.storage.find_one requires 'arg' for '{}'", uc.name))?;
        format!(
            "self.storage.find_one({})",
            render_storage_arg(storage_entity, a, created)?
        )
    } else if method == "update_one" {
        let a = arg.as_ref().ok_or_else(|| {
            format!(
                "returns.storage.update_one requires 'arg' for '{}'",
                uc.name
            )
        })?;
        match a {
            ReturnArg::Args(items) if items.len() == 2 => {
                let id_expr = render_storage_arg(storage_entity, &items[0], created)?;
                let data_expr = render_storage_arg(storage_entity, &items[1], created)?;
                format!("self.storage.update_one({}, {})", id_expr, data_expr)
            }
            ReturnArg::Args(items) => {
                return Err(format!(
                    "update_one for '{}' requires exactly 2 args, got {}",
                    uc.name,
                    items.len()
                ));
            }
            other => {
                return Err(format!(
                    "update_one for '{}' requires array arg, got {:?}",
                    uc.name, other
                ));
            }
        }
    } else if method == "list" {
        let lim = limit.unwrap_or(100);
        let off = offset.unwrap_or(0);
        let preds = predicates.as_deref().unwrap_or(&[]).iter()
            .map(|p| format!("StoragePredicate {{ field: \"{}\".to_string(), operator: StoragePredicateOperator::{}, value: {} }}", p.field, p.operator, p.value))
            .collect::<Vec<_>>().join(", ");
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
    } else if let Some(a) = arg {
        format!(
            "self.storage.{}({})",
            method,
            render_storage_arg(storage_entity, a, created)?
        )
    } else {
        format!("self.storage.{}()", method)
    };
    if !call_expr.contains(".await") {
        call_expr = format!("{}.await", call_expr);
    }

    let on_err = ret_spec.on_err.as_deref().unwrap_or("Unknown");
    let on_none = ret_spec.on_none.as_deref();
    let is_option = method == "find_one";

    if is_option {
        let map_err = if on_err == "Unknown" {
            ".map_err(__USE_CASE__Error::Unknown)?".to_string()
        } else {
            format!(".map_err(__USE_CASE__Error::{})?", on_err)
        };
        let none_case = on_none.unwrap_or("NotFound");
        Ok(format!(
            "        {}{} .ok_or(__USE_CASE__Error::{})",
            call_expr, map_err, none_case
        ))
    } else {
        // Check if output is Vec-wrapped
        if uc.outputs.len() == 1 {
            let (field_name, field_kind) = uc.outputs.iter().next().unwrap();
            let kind_str = io_kind_to_string(field_kind);
            if kind_str.starts_with("Vec<") {
                return Ok(if on_err == "Unknown" {
                    format!(
                        "        let res = {}.map_err(__USE_CASE__Error::Unknown)?;\n        Ok(__USE_CASE__Output {{ {}: res }})",
                        call_expr, field_name
                    )
                } else {
                    format!(
                        "        let res = {}.map_err(__USE_CASE__Error::{})?;\n        Ok(__USE_CASE__Output {{ {}: res }})",
                        call_expr, on_err, field_name
                    )
                });
            }
        }
        Ok(if on_err == "Unknown" {
            format!("        {}.map_err(__USE_CASE__Error::Unknown)", call_expr)
        } else {
            format!(
                "        {}.map_err(__USE_CASE__Error::{})",
                call_expr, on_err
            )
        })
    }
}
