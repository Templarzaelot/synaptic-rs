# Migration Manifest: Synaptic → Rust + Tauri

**Document purpose**  
A single source of truth for humans and AI agents. Defines goals, constraints, methodology, milestones, tech stack, and research process. Keep this document updated as decisions are made.

**Version**: 0.3 (M0 decisions)  
**Date**: 2026-12-27  
**Status**: Active planning

---

## 1. End Goal

Produce a modern, open-source graphical package manager for Debian/Ubuntu systems that:

- Matches or exceeds Synaptic’s core reliability and feature set for APT/deb package management.
- Provides superior dependency visualization and power-user tooling for complex environments (multiple Python versions, npm/npx, system libraries, AI tooling, etc.).
- Is implemented primarily in Rust (backend) + Tauri (desktop shell + frontend).
- Is incrementally deliverable, well-tested, and maintainable by a small team or individual with AI agent assistance.
- Remains compatible with existing APT workflows and privilege models.
- Has a **cleanly modular, pluggable low-level package interaction layer**. Higher-level features (UI/UX, dependency trees, staging, repository management, filtering) must depend only on a stable abstract interface. This allows additional backends (RPM, Arch, etc.) to be added later without modifying the rest of the application.

**Success looks like**: A user can open the app, see a fast, filterable package list, explore forward/reverse dependency trees interactively, stage changes safely, apply them, and manage repositories — with clearer insight into mixed ecosystems than current Synaptic provides. The same higher-level features continue to work unchanged when a different package-manager backend is plugged in.

---

## 2. Clear Goals

1. **Parity first, then extension** — Achieve reliable Synaptic-level core operations before adding major new features.
2. **Agent-assisted, human-supervised** — Use AI coding agents for the bulk of implementation; humans own architecture, verification strategy, and final review.
3. **Behavioral reliability** — Package operations, dependency resolution, and privilege handling must be trustworthy. Prefer verification against existing tools (`apt`, `apt-cache`, Synaptic, `python-apt`) over pure reimplementation.
4. **Incremental delivery** — Ship usable slices (package listing + search + trees, then staging/apply, etc.) rather than a big-bang rewrite.
5. **Modern but focused UI** — Redesign the interface for power users; do not clone the old Glade/GTK layout 1:1.
6. **Open source** — Target a permissive or GPL-compatible license consistent with the project’s goals and dependency constraints (note: `libapt-pkg` is GPL).
7. **Pluggable low-level backends** — The OS-level package interaction must be behind a clean, stable interface (adapter/plugin style). Higher layers must not hard-depend on APT-specific details. This is a foundational architectural constraint, not an afterthought.

---

## 3. Things to Avoid

- **Full line-by-line port of the C++/GTK codebase.** Prefer clean Rust reimplementation of logic using `rust-apt`/`oma-apt` and modern patterns.
- **Big-bang rewrite.** Do not attempt to replace Synaptic completely before intermediate milestones are usable.
- **Scope creep into “manage everything” early.** Snap, Flatpak, AppImage, full npm/pip management, containers, etc. are secondary or later phases unless a specific feature is tiny and high-value.
- **Reimplementing APT’s dependency solver.** Use the existing `libapt-pkg` via established Rust bindings.
- **Treating the UI as a pure visual clone.** Modernize layout, filtering, and dependency exploration.
- **Unchecked agent output.** Every non-trivial change must have tests or verification against an oracle (original tool, fixtures, or recorded behavior).
- **Ignoring privilege and security model.** Do not invent a new root escalation mechanism without careful review.
- **Hard-coding APT details into higher layers.** All package queries, dependency resolution, staging execution, and repository operations that touch the OS must go through the abstract package-backend interface.

---

## 4. Tech Stack (Explicit)

| Layer | Technology | Notes / Rationale |
|-------|------------|-------------------|
| **Language** | Rust (edition 2024+) | Safety, performance, ecosystem fit |
| **Package backends** | Abstract `PackageBackend` trait + concrete implementations | First implementation: APT via `rust-apt` 0.12. Designed so RPM, Arch (pacman), etc. can be added as additional crates without changing higher layers. |
| **APT backend (initial)** | `rust-apt` 0.12 | Upstream bindings to `libapt-pkg` >= 2.0.2. Chosen over the `oma-apt` fork (see docs/decisions/0001-m0-foundation.md). |
| **Desktop shell** | Tauri 2.x | Small binaries, system webview, Rust backend commands, good Linux support |
| **Frontend** | Svelte + TypeScript | Official Tauri `svelte-ts` template. Decided for M0. |
| **Styling** | Tailwind CSS | Utility-first styling for the M0 package list |
| **State / data** | TanStack Query (`@tanstack/svelte-query`) + Rust-owned source of truth | Backend is authoritative; frontend caches and displays |
| **Testing** | Rust unit/integration tests + fixture systems + comparison harnesses against `apt`/`apt-cache` | Critical for reliability |
| **Verification aids** | `rust-anything` where applicable; custom oracles; snapshot/diff tests | Behavioral checking for ported logic |
| **Privilege** | polkit / pkexec or a small privileged helper process | Match existing Debian/Ubuntu expectations |
| **Packaging** | `.deb` via cargo-deb or similar; AppImage optional later | Primary target is Ubuntu/Debian users |
| **Build / CI** | Cargo workspace + GitHub Actions (or equivalent) | Multi-crate from the start |

**Frontend framework decision**: Svelte + TypeScript (M0). Recorded in docs/decisions/0001-m0-foundation.md.

---

## 5. Methodology

### 5.1 Overall Approach
- **Incremental, feature-sliced development**.
- **Oracle-driven verification**: Where possible, compare outputs against `apt`, `apt-cache`, `python-apt`, or a running Synaptic instance.
- **Agent swarm with human gates**: Agents propose and implement; humans define contracts, review architecture, and approve merges.
- **Workspace layout**: Cargo workspace with clear crate boundaries from day one.

### 5.2 Researching Additional Dependencies
When a feature cannot be cleanly expressed with the current `rust-apt`/`oma-apt` surface:

1. **Document the gap** — Write a short issue or note: “Need X. Current bindings expose Y. Missing Z.”
2. **Search existing solutions** in this order:
   - Other Rust crates (`lib.rs`, crates.io) related to apt, deb, dpkg, sources.list, debconf.
   - Pure Rust parsers (e.g., for control files, sources.list, changelog).
   - Lightweight FFI or process invocation of existing CLI tools as a temporary bridge (only if well-isolated).
3. **Evaluate**:
   - License compatibility (especially GPL implications).
   - Maintenance status and API stability.
   - Size and transitive dependency cost.
   - Whether it can be wrapped behind a clean internal trait so it can be replaced later.
4. **Decision record** — Record the choice (or decision to implement a thin wrapper) in this manifest or an ADR (Architecture Decision Record).
5. **Prefer composition over reimplementation** — Wrapping a well-tested tool or library is often better than writing a new solver or parser.

This process must be followed before adding any non-trivial dependency.

### 5.3 Agent Workflow
- Define clear interfaces and tests first (or in parallel with a spike).
- Use agents for scaffolding, implementation, and refactoring.
- Require agents to cite verification steps.
- Keep prompts and skills versioned where useful.
- Prefer small, reviewable pull requests / change sets.

---

## 6. Milestones

| Milestone | Name | Deliverable | Exit Criteria |
|-----------|------|-------------|---------------|
| **M0** | Foundation | Cargo workspace, Tauri shell, basic `rust-apt` integration, CI | App launches, can list packages (name + version) from cache |
| **M1** | Core visibility | Search, filters (status, section, name), package details pane | Fast filtering on a real system; basic details match `apt-cache show` |
| **M2** | Dependency insight | Forward and reverse dependency trees (interactive), “why is this installed?”, broken package highlighting | Trees are accurate vs. `apt-cache depends` / `rdepends` |
| **M3** | Staging & Apply | Mark install/remove/upgrade, review staged changes, apply with progress | Matches Synaptic’s stage-then-apply model; privilege handling works |
| **M4** | System operations | Full upgrade, smart upgrade, fix broken dependencies, repository (sources) management | Core daily workflows are reliable |
| **M5** | Power-user v1 | Enhanced multi-ecosystem metadata awareness (Python, npm as annotations), better bulk operations, export/scripting hooks | Clearly more useful than Synaptic for complex dev machines |
| **M6+** | Extensions | Snap/Flatpak awareness, advanced visualization, plugin/scripting system | Optional; driven by user demand |
| **M7** | Additional package backends | New low-level modules for RPM (Red Hat-family) and Arch Linux (pacman) that implement the same abstract interface | Higher-level features (trees, staging, UI, filters, repositories) work unchanged with the new backends. No modifications required to core domain or frontend logic. |

Each milestone should produce a runnable binary that is an improvement over the previous one.

---

## 7. High-Level To-Dos (Initial)

- [x] Finalize frontend framework choice and document it. Svelte + TypeScript.
- [x] Create Cargo workspace structure with proposed crates (see Architecture Framework). M0 crates only.
- [x] Spike: minimal Tauri + rust-apt package list. M0 `list_packages`.
- [x] Define verification strategy and first fixture set. Contract fixture in `synaptic-backend-api`; host-cache smoke test is ignored.
- [ ] Map Synaptic feature list to “Must copy / Nice to have / Out of scope”.
- [x] Set up decision log for any dependency additions. docs/decisions/0001-m0-foundation.md.
- [ ] Write initial contribution / agent guidelines.

---

## 8. Open Questions (to resolve early)

Resolved for M0 (see docs/decisions/0001-m0-foundation.md):

- Frontend framework: Svelte + TypeScript.
- License: GPL-3.0-or-later, required by linking `libapt-pkg` through `rust-apt`.
- APT binding: `rust-apt` 0.12.
- M0 development OS: Ubuntu 24.04 (WebKitGTK 4.1 and `libapt-pkg` >= 2.0.2).

Still open:

- Preferred privilege model details (direct pkexec vs helper)?
- How aggressively to surface non-APT ecosystems in v1?

---

*This manifest is the controlling document for scope and approach. Update it when major decisions are made.*
