# AccessPass – Smart Role & Permission Manager

**AccessPass** is a reusable, efficient, and hierarchical role-based access control (RBAC) system implemented in Rust. It is designed to solve the problem of poorly implemented access logic in various applications, particularly those requiring time-based or hierarchical permissions.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust Version](https://img.shields.io/badge/rust-1.75%2B-orange.svg)
![Build Status](https://img.shields.io/badge/build-passing-green.svg)

## Features

- **Role Assignment**: Supports multiple roles including `Admin`, `Contributor`, and `Viewer`.
- **Role Hierarchy**: Built-in logic where higher roles automatically inherit permissions of lower roles (e.g., `Admin` -> `Contributor` -> `Viewer`).
- **Time-Based Permissions**: Grant roles with a specific expiration timestamp (Unix seconds) or permanently.
- **Multi-Role Support**: Users can hold multiple roles simultaneously, each managed independently.
- **Revocation**: Quick and secure revocation of specific roles by administrators.
- **Library Ready**: Designed as a modular library that can be integrated into larger projects or smart contracts.
- **Error Handling**: Comprehensive error types with meaningful messages.

## Project Structure

```
access_pass/
├── src/
│   └── lib.rs       # Core implementation
├── Cargo.toml       # Project configuration
├── README.md        # This file
└── ISSUES.md        # Sample GitHub issues for the project
```

## Getting Started

### Prerequisites

- Rust 1.75+ (latest stable version recommended)
- Cargo

### Installation

Add AccessPass to your `Cargo.toml`:

```toml
[dependencies]
access_pass = { git = "https://github.com/your-username/access_pass" }
```

Or clone the repository and build locally:

```bash
git clone https://github.com/your-username/access_pass.git
cd access_pass
cargo build --release
```

### Running Tests

To verify the implementation:

```bash
cargo test
```

## Usage Example

```rust
use access_pass::{AccessPass, Role, AccessError};

fn main() -> Result<(), AccessError> {
    // Initialize AccessPass with an admin
    let mut manager = AccessPass::new("admin_user".to_string());
    let current_time = 1717400000;

    // Grant a contributor role to 'alice' that expires at timestamp 1717411200
    manager.grant_role(
        "admin_user", 
        "alice".to_string(), 
        Role::Contributor, 
        Some(1717411200), 
        current_time
    )?;

    // Check if alice has 'Viewer' access (inherited from Contributor)
    let has_viewer_access = manager.has_role("alice", Role::Viewer, current_time);
    println!("Alice has viewer access: {}", has_viewer_access); // true

    // Get all active roles for alice
    let roles = manager.get_active_roles("alice", current_time);
    println!("Alice's active roles: {:?}", roles); // [Contributor]

    Ok(())
}
```

## Roadmap

- [ ] Serde support (serialization/deserialization)
- [ ] Custom role hierarchies
- [ ] Audit logging
- [ ] Batch operations
- [ ] WebAssembly support
- [ ] Smart contract bindings (Solidity)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request or open an issue for bug reports, feature requests, or improvements. See `ISSUES.md` for sample issues.

## Why it Matters

Access logic is often the weakest link in complex systems. **AccessPass** provides a standardized, tested, and hierarchical approach to permission management, reducing the risk of security vulnerabilities and code duplication.

## License

This project is licensed under the MIT License.
