# Sample GitHub Issues for AccessPass

## Issue #1: Feature Request - Add Serializable Types with Serde

**Description:**
Add Serde derive macros to Role, Permission, and AccessError types to support serialization/deserialization for storage or API communication.

**Acceptance Criteria:**
- Role enum should derive Serialize and Deserialize
- Permission struct should derive Serialize and Deserialize
- AccessError enum should derive Serialize and Deserialize
- Add serde as an optional dependency behind a feature flag
- Test serialization/deserialization functionality

**Labels:** enhancement, good first issue

---

## Issue #2: Bug - Owner Can't Revoke Their Own Admin Role

**Description:**
Currently the code doesn't prevent the owner from revoking their own Admin role, which could lead to system lockout.

**Acceptance Criteria:**
- Add check in revoke_role() method to prevent revoking Admin role from the owner
- Test to verify owner can't revoke their own Admin role
- Return appropriate error when attempting this action

**Labels:** bug, security

---

## Issue #3: Feature - Add Role Audit Log

**Description:**
Implement an audit log that tracks all role changes (grants, revocations, updates) including timestamp, caller, and affected user.

**Acceptance Criteria:**
- Add audit log storage mechanism
- Log events for grant_role, revoke_role, and role expiration
- Expose method to retrieve audit history
- Include caller, action type, user affected, role, and timestamp in logs

**Labels:** enhancement, high priority

---

## Issue #4: Documentation - Add Usage Examples in Docs.rs Format

**Description:**
Add comprehensive documentation comments to all public types and methods using Rust's docs.rs conventions.

**Acceptance Criteria:**
- All public structs, enums, and methods have doc comments
- Include code examples in doc comments
- Add crate-level documentation at the top of lib.rs
- Test examples with cargo test --doc

**Labels:** documentation, good first issue

---

## Issue #5: Feature - Custom Role Hierarchies

**Description:**
Allow users to define custom role hierarchies instead of the hardcoded Admin → Contributor → Viewer.

**Acceptance Criteria:**
- Design a way to register custom role hierarchies
- Maintain backward compatibility with existing hardcoded hierarchy
- Add tests for custom hierarchy functionality
- Update documentation to explain custom hierarchies

**Labels:** enhancement, breaking change candidate

---

## Issue #6: Feature - Add Batch Role Operations

**Description:**
Add batch operations to grant or revoke multiple roles at once for efficiency.

**Acceptance Criteria:**
- Add grant_roles method to grant multiple roles to a user in one call
- Add revoke_roles method to revoke multiple roles from a user in one call
- Maintain atomicity (either all succeed or all fail)
- Add comprehensive tests

**Labels:** enhancement
