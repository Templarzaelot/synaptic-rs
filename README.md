# Synaptic

A modern Debian/Ubuntu package manager. Milestone M0 launches a Tauri window and lists package names and versions from the APT cache. The UI is SvelteKit (SPA) inside Tauri 2.

The low-level package manager sits behind the `PackageBackend` trait. The APT implementation uses `rust-apt`. Higher layers do not depend on it.

## Prerequisites

Install these inside Ubuntu 24.04 (a native machine or WSL2), not on Windows. `rust-apt` links `libapt-pkg` and does not build on Windows.

Windows 10 has no WSLg. To see the window from WSL2, run an X server on Windows (VcXsrv or equivalent) and export `DISPLAY` in the Ubuntu shell. `cargo test` does not need a display.

```bash
sudo apt update
sudo apt install -y \
  build-essential pkg-config curl wget file patchelf \
  libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev \
  libapt-pkg-dev

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Install Node.js 22 LTS, then enable pnpm:

```bash
corepack enable
corepack prepare pnpm@latest --activate
```

`libapt-pkg-dev` is what `rust-apt` links. `build-essential` supplies `g++` for its `cxx` bridge. The WebKit and GTK packages are the Tauri 2 Linux prerequisites (`libwebkit2gtk-4.1-dev` on Ubuntu 24.04).

## Develop

```bash
pnpm install
pnpm build
cargo test --workspace
cargo test -p synaptic-backend-apt -- --ignored
pnpm tauri dev
```

`pnpm build` writes `build/`, which the Tauri crate expects before `cargo test --workspace`.

`cargo test --workspace` skips the host APT cache test. The ignored test reads the system cache and checks that the list is non-empty, sorted, and contains `apt`.

## Spot-check

With the window open, the row named `apt` should show the candidate version printed by:

```bash
apt-cache policy apt
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). The APT backend links `libapt-pkg` through `rust-apt`, which uses the same license.
