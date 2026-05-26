use std::collections::HashMap;
use std::fmt;

/// HTTP method variants.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HttpMethod::GET => write!(f, "GET"),
            HttpMethod::POST => write!(f, "POST"),
            HttpMethod::PUT => write!(f, "PUT"),
            HttpMethod::DELETE => write!(f, "DELETE"),
            HttpMethod::PATCH => write!(f, "PATCH"),
        }
    }
}

/// Supported authentication kinds.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AuthKind {
    JWT,
}

/// A use case invocation from an HTTP route.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UseCaseCall {
    pub name: String,
    pub params: Vec<String>,
    pub body: HashMap<String, String>,
    pub error_mapping: HashMap<String, String>,
}

/// A route-level dependency: authentication or a use case call.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum HttpRouteNeed {
    Auth(AuthKind),
    UseCase(UseCaseCall),
}

/// A single HTTP route definition.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HttpRoute {
    pub method: HttpMethod,
    pub name: String,
    pub path: String,
    pub needs: Vec<HttpRouteNeed>,
}

/// Configuration for the HTTP adapter.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HttpAdapterConfig {
    pub routes: Vec<HttpRoute>,
}

/// Supported adapter types.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AdapterType {
    Http(HttpAdapterConfig),
}

/// An adapter layer entry.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CrateAdapter {
    pub adapter_type: AdapterType,
}
