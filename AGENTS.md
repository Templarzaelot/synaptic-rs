# Project: Modern Synaptic (Rust + Tauri)

## Source of Truth
- Full goals, milestones, tech stack, and constraints: docs/migration-manifest.md
- Architecture, crate layout, pluggable backends, features: docs/architecture-framework.md
- Testing strategy (backend, contract, Oracle, frontend): docs/testing-framework.md

## Hard Rules
- All low-level package interaction must go through the abstract PackageBackend trait. Higher layers must not hard-depend on APT.
- Prefer rust-apt / oma-apt for the initial APT backend.
- Oracle testing against apt / apt-cache / Synaptic is mandatory for existing behavior.
- Do not add new crate dependencies without documenting the reason.
- Follow the milestones. Do not jump to RPM/Arch backends yet.

## Tech Stack
Rust (2024 edition) + Tauri 2 + web frontend in typescript (decide early) + rust-apt.
Cargo workspace from the start.