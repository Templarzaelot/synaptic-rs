# Architecture Framework: Modern Synaptic (Rust + Tauri)

**Document purpose**  
High-level architectural framework. Describes overall structure, feature sets (copied from Synaptic vs new), UI/UX approach, and a general feature-to-crate breakdown.  
This is intentionally **not** a detailed design derived from line-by-line analysis of the current Synaptic C++ sources. Deeper design documents will follow after code review.

**Version**: 0.2 (pluggable backends)  
**Date**: 2026-12-20  
**Related**: Migration Manifest

---

## 1. Architectural Overview

The application is a **Tauri desktop app** with a clear separation:

- **Rust backend** owns all package management truth, dependency resolution, staging, and privilege-sensitive operations.
- **Pluggable package backends** handle all direct interaction with the operating system’s package manager. The rest of the system depends only on a stable abstract interface.
- **Web frontend** (running in the system webview) owns presentation, interaction, filtering UI, dependency visualization, and user workflows.
- Communication is via Tauri commands (and events for progress/long-running operations).

```
┌─────────────────────────────────────────────┐
│                 Frontend                    │
│  (TypeScript + framework in Tauri webview)  │
│  - Package list & filters                   │
│  - Dependency tree visualization            │
│  - Staging review                           │
│  - Settings & repository UI                 │
└──────────────────┬──────────────────────────┘
                   │ Tauri commands / events
┌──────────────────▼──────────────────────────┐
│                 Backend (Rust)              │
│  ┌───────────────────────────────────────┐  │
│  │  Application / Domain layer           │  │
│  │  - Package model, filters, staging    │  │
│  │  - Dependency queries & trees         │  │
│  │  - Change planning                    │  │
│  │  (depends only on abstract interface) │  │
│  └──────────────────┬────────────────────┘  │
│                     │                       │
│  ┌──────────────────▼────────────────────┐  │
│  │  Package Backend Interface            │  │
│  │  (trait / plugin boundary)            │  │
│  └─────────────┬─────────────┬───────────┘  │
│                │             │              │
│     ┌──────────▼──┐   ┌──────▼─────┐        │
│     │ APT Backend │   │ RPM Backend│  ...   │
│     │ (rust-apt)  │   │ (later)    │        │
│     └─────────────┘   └────────────┘        │
│                                             │
│  ┌───────────────────────────────────────┐  │
│  │  Privilege / System interface         │  │
│  │  (polkit, pkexec, or helper)          │  │
│  └───────────────────────────────────────┘  │
└─────────────────────────────────────────────┘
```

**Key principles**:
- Backend domain layer is the single source of truth for application logic.
- **Low-level package interaction is modular and pluggable.** All OS-level package operations go through a stable abstract interface (trait). Concrete backends (APT, and later RPM, Arch/pacman, etc.) implement that interface and can be swapped or added without changing higher layers.
- Frontend is replaceable / redesignable without touching core logic.
- Heavy operations (cache loading, dependency resolution, apply) happen in Rust and report progress via events.
- Prefer composition of existing package-manager capabilities over reimplementation.

---

## 2. Feature Sets

### 2.1 Features to Copy from Synaptic (Must-Have Core)

These form the baseline reliability target:

- Package listing with status (installed, upgradable, not installed, etc.)
- Search and filtering (by name, description, status, section, origin, etc.)
- Package details (version, description, size, dependencies, recommended, etc.)
- Stage changes: mark for install, remove, upgrade, downgrade, purge, lock
- Review staged changes before applying
- Apply changes with progress and error reporting
- Full system upgrade and smart upgrade
- Fix broken dependencies
- Repository / sources.list management (view, enable/disable, add)
- View changelog
- Basic debconf interaction or clear hand-off to existing tools
- Undo/redo of selection marks (before apply)

### 2.2 New Must-Have Features (Power-User Focus)

These justify the rewrite and address the original pain points:

- **Interactive dependency trees**
  - Forward dependencies (what this package needs)
  - Reverse dependencies (what depends on this)
  - Clear visual distinction between Depends, Recommends, Suggests, Conflicts, etc.
  - “Why is this installed?” / “What would break if I remove this?”
- **Fast, modern filtering and views**
  - Saved filters / custom views
  - Multi-criteria filtering that stays responsive on large package sets
- **Clearer status and impact**
  - Highlight broken packages and their causes
  - Show size impact of staged changes
  - Indicate packages that are only present because of a dependency
- **Multi-ecosystem awareness (v1 level)**
  - Annotate packages that relate to common tools (e.g., Python, Node/npm, system libraries used by AI tooling)
  - At minimum: surface relevant metadata and links; do not attempt full management of other ecosystems in early milestones
- **Better bulk and power operations**
  - Select and act on filtered sets safely
  - Export current selection or staged changes

### 2.3 Nice-to-Have / Later Features

- Full Snap and Flatpak awareness and basic management
- Scripting / automation hooks (expose safe commands or a small API)
- Advanced visualizations (graph view of dependency clusters, impact heatmaps)
- Package history / “what changed recently”
- Integration with common developer environments (e.g., detect active Python venvs or Node projects and relate them to system packages)
- Plugin or extension system
- Dark/light theme polish, accessibility improvements, keyboard-driven workflows

### 2.5 Pluggable Package Backends (Architectural Requirement)

The low-level interaction with the operating system’s package manager is isolated behind a stable abstract interface. This is a foundational design constraint:

- Higher-level features (dependency trees going up and down, staging changes, repository management, filtering, UI/UX) depend only on the abstract interface.
- Concrete backends (APT today; RPM, Arch/pacman, and others later) implement the same interface and can be added or swapped without modifying the rest of the application.
- The interface covers the operations needed by higher layers: listing packages, querying details and dependencies, planning and applying changes, managing repositories, and reporting status.
- Milestone M7 (and beyond) is explicitly reserved for adding additional backends once the Debian/Ubuntu experience is solid.

This modularity follows clean-code and dependency-inversion principles so that future multi-distribution support is additive rather than invasive.

### 2.4 Explicitly Out of Scope (Early Phases)

- Replacing `apt` itself or writing a new dependency solver
- Full management of npm, pip, cargo, etc. as first-class citizens
- Non-Debian package formats as primary targets (they are later milestones via the pluggable backend system)
- Mobile or non-Linux targets

---

## 3. UI/UX Approach (General)

**Philosophy**: Power-user first, but approachable. Information density is high where useful; progressive disclosure is used for complexity.

**Core layout (suggested starting point)**:
- Left or top: Global search + filter bar + quick status filters
- Main area: Package list (virtualized for performance)
- Right or bottom panel: Details + dependency tree + actions
- Persistent staging bar or sidebar showing pending changes with clear Apply / Discard
- Dedicated views or tabs for: Repositories, Broken packages, Staged changes review

**Dependency visualization**:
- Tree or indented list as the primary interaction (familiar and fast)
- Optional graph view later
- Click-to-expand, search within tree, highlight cycles or broken links
- Color or icon coding for dependency type and status

**Interaction principles**:
- Stage first, apply later (preserve Synaptic’s safe model)
- Always show the impact of a proposed change before confirmation
- Keyboard shortcuts for common power-user actions
- Responsive even with thousands of packages (virtualized lists, background loading)
- Clear error and progress feedback for long-running operations

**Visual style**:
- Modern, clean, high-contrast
- System theme awareness (light/dark)
- Avoid dense GTK-era chrome; prefer clear hierarchy and breathing room around critical information

The exact visual design can be iterated; the structural approach above is the starting framework.

---

## 4. General Feature-to-Crate Breakdown

This is a proposed Cargo workspace layout. Crates should stay focused. Names are illustrative.

| Crate | Responsibility | Key Contents |
|-------|----------------|--------------|
| `synaptic-core` | Domain models and pure logic | Package, Version, Dependency, Status enums; filter definitions; staging model; change plan types. No direct package-manager calls. |
| `synaptic-backend-api` | Abstract package backend interface | Traits defining the contract: list packages, query details, resolve dependencies, plan changes, apply changes, manage repositories, etc. This is the stable boundary. |
| `synaptic-backend-apt` | APT concrete backend | Implementation of the interface using `rust-apt`/`oma-apt`. |
| `synaptic-backend-rpm` (later) | RPM concrete backend | Future implementation of the same interface for RPM-based systems. |
| `synaptic-backend-arch` (later) | Arch/pacman concrete backend | Future implementation of the same interface for Arch Linux. |
| `synaptic-deps` | Dependency analysis | Building forward/reverse trees, “why installed”, impact analysis, broken package detection. Uses only the abstract interface + core models. |
| `synaptic-sources` | Repository management (higher level) | Orchestration of repository operations via the abstract interface. |
| `synaptic-app` | Application orchestration | Coordinates the above crates, owns long-running operations, progress reporting, privilege boundary. Selects and holds the active backend. |
| `synaptic-cli` (optional) | Headless / scripting interface | Useful for testing and later automation. |
| `src-tauri` (Tauri app) | Desktop shell + command layer | Tauri commands that expose backend functionality to the frontend; event emission for progress. |
| Frontend (separate) | UI | Components for list, filters, trees, staging review, settings. Communicates only via Tauri commands. |

**Dependency direction** (high-level):
```
frontend → src-tauri → synaptic-app → {synaptic-deps, synaptic-sources} → synaptic-backend-api ← concrete backends (apt, rpm, arch, ...)
                                      ↘ synaptic-core
```

`synaptic-core` and all higher layers (`synaptic-deps`, `synaptic-app`, frontend) must depend only on the abstract interface in `synaptic-backend-api`, never on a concrete backend. This is the key enabler for pluggable package-manager support.

---

## 5. Data Flow Examples (High-Level)

**Listing packages**:
1. Frontend requests filtered package list.
2. Backend loads or reuses cache via `synaptic-apt`.
3. Applies filters in `synaptic-core` / app layer.
4. Returns lightweight DTOs (name, version, status, size, short description).

**Dependency tree**:
1. Frontend requests tree for a package.
2. `synaptic-deps` queries the apt adapter and builds a structured tree.
3. Returns a serializable tree (with cycle detection and type annotations).

**Staging and apply**:
1. Frontend sends mark operations.
2. Backend updates an in-memory staging plan.
3. On Apply, backend creates a privileged operation, reports progress via events, and uses apt adapter + privilege helper to execute.

---

## 6. Cross-Cutting Concerns

- **Performance**: Cache loading and large list rendering are the main risks. Address with background work, incremental updates, and virtualization.
- **Error handling**: Structured errors that the frontend can present clearly. Distinguish user-correctable issues from system problems.
- **Testing strategy**: Unit tests on core logic; integration tests against real or fixture apt caches; comparison tests against CLI tools.
- **Security**: Minimize privileged surface. Prefer short-lived privileged operations. Audit any code that runs as root.
- **Extensibility**: Keep adapters behind traits where future multi-format support (Snap, Flatpak) might plug in.

---

## 7. Next Steps Toward a Specific Architecture Document

When ready to go deeper:
1. Review key Synaptic source areas (`rpackagelister`, filter logic, main window flow, sources handling) at a conceptual level.
2. Prototype the package list + dependency tree path end-to-end.
3. Freeze the crate boundaries and public command API.
4. Write a more detailed design document covering data models, command list, and error types.

---

*This framework is the starting point for structure and scope. It will be refined as implementation begins and real constraints are discovered.*
