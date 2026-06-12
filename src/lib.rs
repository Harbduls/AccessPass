use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Admin,
    Contributor,
    Viewer,
}

impl Role {
    /// Check if this role implies another role (Hierarchy).
    pub fn implies(&self, other: Role) -> bool {
        match (self, other) {
            (Role::Admin, _) => true,
            (Role::Contributor, Role::Contributor) => true,
            (Role::Contributor, Role::Viewer) => true,
            (Role::Viewer, Role::Viewer) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Permission {
    pub role: Role,
    pub expires_at: Option<u64>, // Unix timestamp in seconds, None means permanent
}

pub struct AccessPass {
    // Map of user identifier to their list of permissions
    user_roles: HashMap<String, Vec<Permission>>,
    // The initial owner
    owner: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccessError {
    Unauthorized,
    RoleNotFound,
    UserNotFound,
    InvalidExpiry,
}

impl std::fmt::Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccessError::Unauthorized => write!(f, "Unauthorized: caller lacks required permissions"),
            AccessError::RoleNotFound => write!(f, "Role not found for user"),
            AccessError::UserNotFound => write!(f, "User not found"),
            AccessError::InvalidExpiry => write!(f, "Invalid expiration timestamp"),
        }
    }
}

impl std::error::Error for AccessError {}

impl AccessPass {
    pub fn new(owner: String) -> Self {
        let mut user_roles = HashMap::new();
        // Owner starts with permanent Admin role
        user_roles.insert(
            owner.clone(),
            vec![Permission {
                role: Role::Admin,
                expires_at: None,
            }],
        );

        Self { user_roles, owner }
    }

    /// Checks if a user has any of the required roles.
    pub fn has_any_role(&self, user: &str, roles: &[Role], current_time: u64) -> bool {
        roles.iter().any(|&role| self.has_role(user, role, current_time))
    }

    /// Grant a role to a user.
    /// If role already exists, its expiration is updated.
    pub fn grant_role(
        &mut self,
        caller: &str,
        user: String,
        role: Role,
        expires_at: Option<u64>,
        current_time: u64,
    ) -> Result<(), AccessError> {
        // Only Admin can grant roles
        if !self.has_role(caller, Role::Admin, current_time) {
            return Err(AccessError::Unauthorized);
        }

        if let Some(expiry) = expires_at {
            if expiry <= current_time {
                return Err(AccessError::InvalidExpiry);
            }
        }

        let permissions = self.user_roles.entry(user).or_insert(Vec::new());
        
        // Update if role already exists, or add new
        if let Some(perm) = permissions.iter_mut().find(|p| p.role == role) {
            perm.expires_at = expires_at;
        } else {
            permissions.push(Permission { role, expires_at });
        }

        Ok(())
    }

    /// Revoke a role from a user.
    pub fn revoke_role(
        &mut self,
        caller: &str,
        user: &str,
        role: Role,
        current_time: u64,
    ) -> Result<(), AccessError> {
        // Only Admin can revoke roles
        if !self.has_role(caller, Role::Admin, current_time) {
            return Err(AccessError::Unauthorized);
        }

        if let Some(permissions) = self.user_roles.get_mut(user) {
            let initial_len = permissions.len();
            permissions.retain(|p| p.role != role);
            
            if permissions.len() == initial_len {
                return Err(AccessError::RoleNotFound);
            }
            Ok(())
        } else {
            Err(AccessError::UserNotFound)
        }
    }

    /// Check if a user has a specific role (or higher) at a given timestamp.
    pub fn has_role(&self, user: &str, role: Role, current_time: u64) -> bool {
        if let Some(permissions) = self.user_roles.get(user) {
            permissions.iter().any(|p| {
                if !p.role.implies(role) {
                    return false;
                }
                match p.expires_at {
                    Some(expiry) => expiry > current_time,
                    None => true,
                }
            })
        } else {
            false
        }
    }

    /// Get all active roles for a user at a given timestamp.
    pub fn get_active_roles(&self, user: &str, current_time: u64) -> Vec<Role> {
        if let Some(permissions) = self.user_roles.get(user) {
            permissions
                .iter()
                .filter(|p| match p.expires_at {
                    Some(expiry) => expiry > current_time,
                    None => true,
                })
                .map(|p| p.role)
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Get the owner of the AccessPass instance
    pub fn get_owner(&self) -> &str {
        &self.owner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_access_pass() {
        let ap = AccessPass::new("admin".to_string());
        assert!(ap.has_role("admin", Role::Admin, 0));
        assert_eq!(ap.get_owner(), "admin");
    }

    #[test]
    fn test_grant_role() {
        let mut ap = AccessPass::new("admin".to_string());
        ap.grant_role("admin", "user1".to_string(), Role::Contributor, None, 0).unwrap();
        assert!(ap.has_role("user1", Role::Contributor, 0));
    }

    #[test]
    fn test_unauthorized_grant() {
        let mut ap = AccessPass::new("admin".to_string());
        let result = ap.grant_role("user1", "user2".to_string(), Role::Contributor, None, 0);
        assert_eq!(result, Err(AccessError::Unauthorized));
    }

    #[test]
    fn test_time_based_permission() {
        let mut ap = AccessPass::new("admin".to_string());
        let expiry = 1000;
        ap.grant_role("admin", "user1".to_string(), Role::Viewer, Some(expiry), 0).unwrap();
        
        assert!(ap.has_role("user1", Role::Viewer, 500));
        assert!(!ap.has_role("user1", Role::Viewer, 1001));
    }

    #[test]
    fn test_multi_role() {
        let mut ap = AccessPass::new("admin".to_string());
        ap.grant_role("admin", "user1".to_string(), Role::Contributor, None, 0).unwrap();
        ap.grant_role("admin", "user1".to_string(), Role::Viewer, None, 0).unwrap();
        
        let roles = ap.get_active_roles("user1", 0);
        assert!(roles.contains(&Role::Contributor));
        assert!(roles.contains(&Role::Viewer));
    }

    #[test]
    fn test_role_hierarchy() {
        let ap = AccessPass::new("admin".to_string());
        // Admin should have Contributor and Viewer roles
        assert!(ap.has_role("admin", Role::Admin, 0));
        assert!(ap.has_role("admin", Role::Contributor, 0));
        assert!(ap.has_role("admin", Role::Viewer, 0));
    }

    #[test]
    fn test_revocation() {
        let mut ap = AccessPass::new("admin".to_string());
        ap.grant_role("admin", "user1".to_string(), Role::Contributor, None, 0).unwrap();
        assert!(ap.has_role("user1", Role::Contributor, 0));
        
        ap.revoke_role("admin", "user1", Role::Contributor, 0).unwrap();
        assert!(!ap.has_role("user1", Role::Contributor, 0));
    }

    #[test]
    fn test_invalid_expiry() {
        let mut ap = AccessPass::new("admin".to_string());
        let result = ap.grant_role("admin", "user1".to_string(), Role::Viewer, Some(0), 100);
        assert_eq!(result, Err(AccessError::InvalidExpiry));
    }
}
