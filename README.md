# AP Physics C — Interactive Reference (Bevy/WASM)

A Rust/Bevy application that ports the AP Physics C equation reference web demo into a native + WASM app. Built with `bevy_egui` for the UI.

---

## Features

- **Equation Reference** — all AP Physics C Mechanics + E&M equations, grouped by topic
- Search across formulas, descriptions, and variable definitions
- Tab filtering by topic (Kinematics, Force, Energy, Momentum, Rotation, Oscillations, Gravity, E&M Fields, Circuits, Magnetism, Induction)
- Click any card to expand variable legend
- Dark theme matching the original web demo palette
- **Main Menu** with stub buttons for future simulations

---

## Prerequisites

### Rust toolchain
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### For native (desktop) builds — nothing extra needed.

### For WASM builds
```bash
# Add WASM target
rustup target add wasm32-unknown-unknown

# Install trunk (WASM bundler)
cargo install trunk

# Install wasm-bindgen CLI (trunk needs this)
cargo install wasm-bindgen-cli
```

---

## Running Locally

### Native (fastest during development)
```bash
cargo run
```

Hot-reload with `cargo-watch` (optional):
```bash
cargo install cargo-watch
cargo watch -x run
```

### WASM dev server
```bash
trunk serve
# Open http://localhost:8080
```

---

## Building for Release

### Native binary
```bash
cargo build --release
# Binary at: target/release/physics-sims
```

### WASM (for web deployment)
```bash
trunk build --release
# Output at: dist/
```

---

## Deploying to GitHub Pages

1. Push this repo to GitHub.
2. Add this GitHub Actions workflow at `.github/workflows/deploy.yml`:

```yaml
name: Deploy to GitHub Pages
on:
  push:
    branches: [main]
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown
      - name: Install trunk
        run: cargo install trunk wasm-bindgen-cli
      - name: Build
        run: trunk build --release --public-url "/${{ github.event.repository.name }}/"
      - name: Deploy
        uses: peaceiris/actions-gh-pages@v3
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: dist
```

3. In your GitHub repo → Settings → Pages → set source to `gh-pages` branch.

---

## Project Structure

```
physics-sims/
├── Cargo.toml
├── Trunk.toml           # WASM build config
├── index.html           # WASM entry point
├── .cargo/config.toml   # WASM runner config
└── src/
    ├── main.rs          # App entry, plugins, window
    ├── state.rs         # AppState enum
    ├── menu.rs          # Main menu UI
    └── equations/
        ├── mod.rs       # Equations reference UI (egui)
        └── data.rs      # All AP Physics C equation data
```

---

## Adding Simulations

1. Add a new variant to `AppState` in `src/state.rs`
2. Create `src/simulations/my_sim.rs` with a `Plugin` impl
3. Register the plugin in `main.rs`
4. Add a menu button in `src/menu.rs` that transitions to the new state

The equation reference plugin (`src/equations/`) is a clean example to follow.
