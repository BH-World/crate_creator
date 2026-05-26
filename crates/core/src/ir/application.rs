use std::collections::HashMap;

/// Input/output type descriptor.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum IOKind {
    Value(String),
    Option(String),
}

/// A permission requirement on a use case.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserPermission {
    pub target: String,
    pub action: String,
}

/// Use case dependency: permission check or storage entity.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ApplicationNeeds {
    Permission(UserPermission),
    Storage(String),
}

/// A predicate for storage list queries.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Predicate {
    pub field: String,
    pub operator: String,
    pub value: String,
}

/// Argument to a return call.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ReturnArg {
    Expr(String),
    Mapping(HashMap<String, String>),
    Args(Vec<ReturnArg>),
}

/// The kind of call in a return specification.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ReturnCall {
    Expr(String),
    StorageCall {
        method: String,
        limit: Option<u32>,
        offset: Option<u32>,
        predicates: Option<Vec<Predicate>>,
        arg: Option<ReturnArg>,
    },
    InfrastructureCall {
        method: String,
        args: Option<Vec<String>>,
    },
}

/// Specifies how the use case execute method should return.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReturnSpec {
    pub call: ReturnCall,
    pub on_err: Option<String>,
    pub on_none: Option<String>,
}

/// A single use case definition.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApplicationUseCase {
    pub name: String,
    /// Optional AI prompt to generate the execute body.
    pub ia: Option<String>,
    pub inputs: HashMap<String, IOKind>,
    pub outputs: HashMap<String, IOKind>,
    pub needs: Vec<ApplicationNeeds>,
    pub errors: Vec<String>,
    pub templates: HashMap<String, String>,
    pub returns: Option<ReturnSpec>,
}

impl ApplicationUseCase {
    /// Returns the use case name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A collection of use cases in an application layer.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CrateApplication {
    pub use_cases: Vec<ApplicationUseCase>,
}
