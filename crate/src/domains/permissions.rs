use user_permission::{PermissionAction, PermissionTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainTargetPermission {
    House,
}

impl PermissionTarget for DomainTargetPermission {
    fn as_str(&self) -> &str {
        match self {
            DomainTargetPermission::House => "house",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "house" => Ok(DomainTargetPermission::House),
            _ => Err(format!("invalid domain target permission: {}", value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainActionPermission {
    Create,
    Read,
    Update,
    Delete,
}

impl PermissionAction for DomainActionPermission {
    fn as_str(&self) -> &str {
        match self {
            DomainActionPermission::Create => "create",
            DomainActionPermission::Read => "read",
            DomainActionPermission::Update => "update",
            DomainActionPermission::Delete => "delete",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "create" => Ok(DomainActionPermission::Create),
            "read" => Ok(DomainActionPermission::Read),
            "update" => Ok(DomainActionPermission::Update),
            "delete" => Ok(DomainActionPermission::Delete),
            _ => Err(format!("invalid domain action permission: {}", value)),
        }
    }
}
