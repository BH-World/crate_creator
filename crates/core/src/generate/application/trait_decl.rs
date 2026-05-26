/// Generates the `UseCaseTrait` declaration and blanket impl for a use case.
pub fn render_trait_decl(use_case_name: &str, output_type: &str) -> String {
    format!(
        "pub trait {name}UseCaseTrait: UseCase<{name}Input, {output}, {name}Error> + Send + Sync {{}}\n\n\
        impl<T> {name}UseCaseTrait for T where T: UseCase<{name}Input, {output}, {name}Error> + Send + Sync {{}}",
        name = use_case_name,
        output = output_type,
    )
}
