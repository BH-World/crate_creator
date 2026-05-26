use cc_core::ir::ApplicationUseCase;

/// Builds a prompt for generating the body of a use case execute function.
pub fn use_case_logic_prompt(use_case: &ApplicationUseCase, context: &str) -> String {
    let fn_sig = format!(
        "async fn execute(&self, user: EntityId, input: {name}Input) -> Result<{name}Output, {name}Error>",
        name = use_case.name,
    );
    format!(
        "You generate Rust code for a use case body. Return only the Rust statements that belong inside the function. Do not return markdown, comments, or the function signature.\n\nFunction: {fn_sig}\n\nMission: {mission}\n\nContext:\n{context}\n",
        fn_sig = fn_sig,
        mission = use_case.ia.as_deref().unwrap_or("(no mission specified)"),
        context = context,
    )
}
