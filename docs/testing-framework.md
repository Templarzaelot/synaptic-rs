# Testing Framework: Modern Synaptic (Rust + Tauri)

**Document purpose**  
Authoritative guidance for humans and AI agents on how testing must be performed. Covers backend, low-level package interaction, abstraction-layer contracts, frontend/GUI, and Oracle comparison against Synaptic and native tools.  
Designed so agents can autonomously write, run, and maintain tests with low risk of false positives or missed edge cases.

**Version**: 0.1 (initial)  
**Date**: 2026-12-20  
**Related**: Migration Manifest, Architecture Framework

---

## 1. Testing Principles

1. **Oracle over pure reimplementation** — Prefer comparing results against `apt`, `apt-cache`, `python-apt`, or a running Synaptic instance wherever behavior is defined by existing tools.
2. **Contract testing for the abstraction layer** — The `PackageBackend` trait is the critical boundary. Every concrete backend must pass the same contract tests.
3. **No false confidence** — Tests must fail on real defects. Avoid tests that only check happy paths, mock away the interesting logic, or assert on unstable strings.
4. **Edge cases are mandatory** — Package management is full of subtle states. Explicit edge-case coverage is required, not optional.
5. **Deterministic and isolated** — Tests must not depend on the host system’s actual package state unless they are explicitly marked as system-integration tests and run in controlled environments.
6. **New features require new oracles** — Features that do not exist in Synaptic (enhanced dependency trees, multi-ecosystem annotations, etc.) need their own clear success criteria and fixtures.
7. **Agents must cite verification** — When an agent claims a test passes, it must be able to point to the oracle, fixture, or assertion that makes the claim meaningful.

---

## 2. Testing Layers

| Layer | Scope | Primary Owner | Tools / Approach |
|-------|-------|---------------|------------------|
| Unit | Pure logic in `synaptic-core`, filters, staging model, tree building | Backend agents | Rust `#[test]`, property-based where useful |
| Contract / Abstraction | `PackageBackend` trait compliance | Backend agents | Shared test suite that any backend must pass |
| Integration (backend) | Real or fixture-backed backend operations | Backend agents | Controlled apt caches, chroots, or recorded fixtures |
| Oracle / Behavioral | Comparison against Synaptic / apt CLI | Backend + verification agents | Side-by-side runs, snapshot diffs |
| Component (frontend) | UI components in isolation | Frontend agents | Vitest / Testing Library or equivalent |
| E2E / GUI | Full user workflows | Frontend / GUI agents | Playwright or Tauri-aware E2E runner |
| System / Manual | Privilege, real installs, multi-distro | Human + occasional agent | Dedicated VMs or containers |

---

## 3. Backend Testing

### 3.1 Unit Tests (`synaptic-core` and pure logic)

Test pure functions and models with no I/O:

- Package status transitions
- Filter matching (name, section, status, origin, multi-criteria)
- Staging plan construction and conflict detection
- Dependency tree construction from already-resolved data
- “Why installed” and impact calculation logic
- Serialization of DTOs that cross the Tauri boundary

**Requirements**:
- Every public function in core must have tests covering normal, empty, and error cases.
- Use table-driven tests for filters and status logic.
- Prefer explicit fixtures over generated data when the domain is subtle.

### 3.2 Abstraction Layer / Contract Tests

The `PackageBackend` trait must have a **shared contract test suite**. Any concrete backend (APT now, RPM/Arch later) must pass it.

Minimum contract coverage:

- List packages (empty cache, large cache)
- Get package details by name (exists, does not exist, multiple versions)
- Query forward dependencies (Depends, Recommends, Suggests, Conflicts, Breaks)
- Query reverse dependencies
- Detect broken packages and report reasons
- Create a change plan (install, remove, upgrade, downgrade, purge)
- Validate a plan (conflicts, missing dependencies)
- Apply a plan (success and controlled failure)
- Repository listing and basic enable/disable (where supported)
- Status reporting after operations

**Rules for contract tests**:
- Tests receive a backend instance; they must not import concrete backend crates.
- Use a standard set of fixture packages so results are comparable across backends where semantics overlap.
- Fail clearly when a backend cannot support an operation (explicit `Unsupported` error, not silent wrong behavior).

### 3.3 Low-Level / Backend Integration Tests

For the APT backend (and future backends):

- Load a real or fixture apt cache
- Perform queries that match `apt-cache` output
- Stage and apply changes in a controlled environment (chroot, container, or mock root)
- Verify privilege boundary (operations that require root fail cleanly without it)
- Test progress reporting and cancellation where applicable

**Isolation requirement**:  
Default CI must not modify the host system. Use one of:
- Recorded fixtures + replay
- Disposable containers / chroots
- A dedicated test apt root

---

## 4. Oracle / Behavioral Testing Against Synaptic and apt

This is the primary defense against incorrect reimplementation of existing behavior.

### 4.1 Oracle Sources (in order of preference)

1. `apt-cache` and `apt` CLI (most precise, scriptable)
2. `python-apt` (convenient for structured data)
3. Synaptic itself (for GUI-equivalent workflows and staging behavior)
4. Recorded snapshots from a known-good system

### 4.2 What Must Be Compared

| Area | Oracle Command / Method | What to Assert |
|------|-------------------------|----------------|
| Package list | `apt-cache pkgnames`, `apt list` | Names, versions, install status |
| Package details | `apt-cache show <pkg>` | Version, description, size, depends, etc. |
| Dependencies | `apt-cache depends`, `apt-cache rdepends` | Exact dependency sets and types |
| Broken packages | `apt-get check`, Synaptic broken view | Same set of broken packages and reasons |
| Upgrade candidates | `apt list --upgradable` | Matching upgradable set |
| Staging plan | Synaptic mark + review, or apt simulation | Same planned actions |
| Sources | `apt-cache policy`, sources.list content | Matching enabled repositories |

### 4.3 Oracle Test Rules

- Always pin the comparison to a known fixture or a frozen container image so results are stable.
- Normalize output before comparison (sort lists, ignore timestamps, normalize whitespace).
- Fail on missing or extra items; do not only check “at least these packages exist”.
- For dependency trees, compare the flattened set of nodes and edge types, not just visual layout.
- Record the exact oracle command and fixture version in the test so agents can reproduce it.

### 4.4 Handling Differences

If the new implementation intentionally differs from Synaptic (e.g., better visualization, additional annotations):
- Document the difference in the test.
- Still assert that the underlying data matches the oracle.
- Add a separate assertion for the new behavior.

---

## 5. Frontend / GUI Testing

### 5.1 Component Tests

Test individual UI pieces with mocked backend responses:

- Package list rendering and virtualization
- Filter bar behavior
- Dependency tree expand/collapse and node rendering
- Staging bar updates
- Error and progress displays
- Keyboard navigation basics

**Rules**:
- Mock at the Tauri command boundary, not deep inside components.
- Assert on visible text, roles, and user-visible state — not internal component state.
- Cover empty, loading, error, and large-data states.

### 5.2 End-to-End / GUI Tests

Full workflows against a real or fixture backend:

- Launch app → see package list
- Search and filter → correct packages remain
- Open dependency tree → nodes match expected data
- Stage install/remove → staging bar updates
- Review staged changes
- (In controlled environment) Apply and verify result
- Repository view loads and reflects current sources

**GUI testing requirements**:
- Use stable selectors (data-testid or accessible roles). Avoid brittle CSS or text-only selectors where possible.
- Wait for explicit conditions (element visible, network idle, backend event) rather than fixed sleeps.
- Capture screenshots or traces on failure for agent debugging.
- Run against the same fixtures used by backend oracle tests so results are comparable.

### 5.3 Visual / Dependency Visualization Tests

- Assert structural correctness of trees (parent-child relationships, dependency types).
- Test large trees for performance and correct truncation/virtualization.
- Test edge cases: cycles (if represented), missing packages, virtual packages, multi-arch, Provides.
- Do not rely solely on pixel-perfect screenshot diffs for logic; combine with structural assertions.

---

## 6. Edge Cases and Tricky Scenarios (Mandatory Coverage)

Agents must include tests for these categories. Missing them is a defect in the test suite.

### Package States
- Not installed, installed, upgradable, broken, config-files-remaining, half-installed
- Held / locked packages
- Multi-arch (same package name, different architectures)
- Virtual packages and Provides
- Essential packages (removal should be heavily warned or blocked)

### Dependencies
- Deep dependency chains
- Circular dependencies (or apparent cycles via Provides)
- Recommends vs Depends vs Suggests vs Conflicts vs Breaks
- Packages that are only installed as dependencies (auto vs manual)
- Reverse dependencies that would break on removal
- Alternative dependencies (`|`)

### Operations
- Install a package that pulls many dependencies
- Remove a package that other packages depend on
- Upgrade vs dist-upgrade / full-upgrade differences
- Downgrade
- Purge vs remove
- Fixing a deliberately broken system
- Interrupted operations and recovery

### Data and Scale
- Empty package cache
- Very large package lists (tens of thousands)
- Packages with very long descriptions or many dependencies
- Unicode and special characters in package names/descriptions
- Rapid successive filter changes

### New Features (no Synaptic oracle)
- Enhanced “why installed” explanations
- Multi-ecosystem annotations (Python, npm-related packages)
- Interactive tree performance with large graphs
- Saved filters / custom views
- Clear impact preview before apply

---

## 7. Avoiding False Positives and Missed Bugs

| Risk | Mitigation |
|------|------------|
| Tests only check happy path | Require explicit edge-case sections in every major feature test file |
| Over-mocking | Contract and oracle tests must hit real or fixture backends |
| Flaky timing | No fixed sleeps; use condition waits. Isolate network and filesystem |
| Asserting on unstable output | Normalize and sort; compare structured data, not raw text when possible |
| Fixture drift | Pin fixture versions; store fixture generation commands |
| Green tests that don’t test the claim | Every test must have a comment or name that states the oracle or invariant |
| Missing negative cases | Explicitly test “package does not exist”, “operation not allowed”, “broken state” |
| GUI tests that pass on wrong data | Cross-check critical GUI flows against backend oracle results |

**Agent rule**: Before marking a testing task complete, the agent must list:
1. The oracle or invariant being checked
2. At least one edge case covered
3. How false positives are avoided for that test

---

## 8. Fixtures and Test Data

- Maintain a versioned set of fixture apt roots or recorded package databases.
- Include at least:
  - Minimal clean system
  - System with broken dependencies
  - System with held packages and complex dependency trees
  - Large synthetic package set for performance tests
- Document how to regenerate fixtures.
- Fixtures must be usable by both backend contract tests and frontend E2E tests.

---

## 9. CI and Agent Workflow

- Unit + contract tests run on every change.
- Oracle tests run on every change against pinned fixtures.
- Full GUI E2E runs on main branch and release candidates (or on demand).
- System-level tests that modify packages run only in disposable environments.
- Agents writing tests must run the relevant suite and report the exact command + result.
- Failing oracle tests block merges until the difference is understood and either fixed or explicitly documented as intentional.

---

## 10. Test Documentation Requirements

Every non-trivial test file or suite must contain:
- Purpose (what behavior is protected)
- Oracle used (if any)
- Fixture required
- Edge cases intentionally covered
- Known limitations

This documentation is for future agents as much as for humans.

---

## 11. Initial Test Backlog (Priority Order)

1. Contract test suite skeleton for `PackageBackend`
2. Oracle comparison for package listing and details against `apt-cache`
3. Oracle comparison for forward/reverse dependencies
4. Unit tests for filter and staging logic
5. Frontend component tests for package list and dependency tree
6. Basic E2E: launch → search → view tree → stage change
7. Broken-package detection oracle test
8. Edge-case expansion (multi-arch, virtual packages, held packages, etc.)

---

*This framework is mandatory reading for any agent tasked with writing or running tests. Update it when new edge-case categories or oracle methods are discovered.*
