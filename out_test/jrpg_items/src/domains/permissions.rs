use user_permission::{PermissionAction, PermissionTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainTargetPermission {
    Items,
    ItemInstances,
    Recipes,
}

impl PermissionTarget for DomainTargetPermission {
    fn as_str(&self) -> &str {
        match self {
            DomainTargetPermission::Items => "items",
            DomainTargetPermission::ItemInstances => "item_instances",
            DomainTargetPermission::Recipes => "recipes",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "items" => Ok(DomainTargetPermission::Items),
            "item_instances" => Ok(DomainTargetPermission::ItemInstances),
            "recipes" => Ok(DomainTargetPermission::Recipes),
            _ => Err(format!("invalid domain target permission: {}", value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainActionPermission {
    Read,
    Create,
    Update,
    Delete,
}

impl PermissionAction for DomainActionPermission {
    fn as_str(&self) -> &str {
        match self {
            DomainActionPermission::Read => "read",
            DomainActionPermission::Create => "create",
            DomainActionPermission::Update => "update",
            DomainActionPermission::Delete => "delete",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "read" => Ok(DomainActionPermission::Read),
            "create" => Ok(DomainActionPermission::Create),
            "update" => Ok(DomainActionPermission::Update),
            "delete" => Ok(DomainActionPermission::Delete),
            _ => Err(format!("invalid domain action permission: {}", value)),
        }
    }
}
