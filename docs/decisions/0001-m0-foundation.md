# ADR 0001: M0 foundation stack

**Status**: Accepted  
**Date**: 2026-12-27

## Context

Milestone M0 needs a Cargo workspace, a Tauri shell, and one concrete package backend behind `PackageBackend`. The migration manifest left the frontend, the APT binding, and the license open. `libapt-pkg` and `rust-apt` are GPL-3.0-or-later and build only on Debian-family Linux.

## Decisions

- **Development target**: Ubuntu 24.04, including WSL2. The workspace is not set up to compile on Windows. `rust-apt` links `libapt-pkg`, and Tauri 2 on Ubuntu 24.04 uses WebKitGTK 4.1.
- **Frontend**: Svelte + TypeScript, scaffolded from the official Tauri `svelte-ts` template. The current template is SvelteKit in SPA mode (`ssr = false`, `adapter-static`), which is what Tauri expects. Svelte keeps the webview runtime small for a dense package list.
- **Styling**: Tailwind CSS (`tailwindcss` and `@tailwindcss/vite`). Utility classes cover the single M0 screen without a component library.
- **Server state**: `@tanstack/svelte-query`. The Rust backend remains the source of truth; the query caches the `list_packages` response.
- **`serde_json`**: kept from the Tauri template. Tauri uses it for command payloads.
- **APT binding**: `rust-apt` 0.12.0 (crates.io, 2026-12-07). It is the upstream `libapt-pkg` binding. `oma-apt` 0.13.0 is a fork and was last released 2026-01-01. Both need `libapt-pkg` >= 2.0.2 and are GPL-3.0-or-later. M0 uses `rust-apt` only.
- **License**: GPL-3.0-or-later for this repository, because the application links `libapt-pkg` through `rust-apt`.
- **IPC DTO**: `serde` with `derive` on `PackageSummary`, because the struct is returned from a Tauri command.
- **Thread boundary**: `AptBackend` owns one OS thread. All `rust-apt` calls run there. `libapt-pkg` is not safe to use from arbitrary Tauri worker threads.
- **M0 trait surface**: `PackageBackend::list_packages` only. Rows are real packages with a candidate version, or the installed version when there is no candidate. Virtual packages are omitted. Sort order is lexicographic by name, then version string.

## Consequences

- Higher layers depend on `synaptic-backend-api`, not on `rust-apt`. `src-tauri` is the composition root that constructs `AptBackend`.
- Windows 10 has no WSLg. Launching the window from WSL needs an X server and `DISPLAY`. Tests do not need a display.
- Privilege handling, search, filters, and the `apt-cache` diff oracle are unchanged open work after M0.
