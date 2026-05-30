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

## Deploying to Vercel (build in CI, keep your domain)

Vercel's build environment has no Rust/Trunk, so GitHub Actions builds the WASM
bundle and ships the finished files to your existing Vercel project with
`vercel deploy --prebuilt`. The workflow lives at
`.github/workflows/deploy-vercel.yml`; your Vercel project and custom domain are
untouched.

**One-time setup:**

1. Link the repo to your Vercel project once, locally, to get its IDs:
   ```sh
   npm i -g vercel
   vercel link          # pick the existing project
   cat .vercel/project.json   # shows "orgId" and "projectId"
   ```
   (You can delete the local `.vercel/` afterward — it's gitignored.)
2. Create a token at **vercel.com → Account Settings → Tokens**.
3. In GitHub → repo **Settings → Secrets and variables → Actions**, add:
   - `VERCEL_TOKEN` — the token from step 2
   - `VERCEL_ORG_ID` — `orgId` from step 1
   - `VERCEL_PROJECT_ID` — `projectId` from step 1

**Turn off Vercel's own build** (important): your project may be connected to
the GitHub repo with auto-deploy. Vercel would then *also* try to build on every
push — and fail, since it has no Rust. In Vercel → Project → **Settings → Git**,
set the **Ignored Build Step** command to `exit 0`. That skips Vercel's builder,
so the only thing that deploys is this workflow's `vercel deploy --prebuilt`.

Push to `main` (or run the workflow manually from the Actions tab) and it builds
+ deploys to production. Because CI rebuilds `dist/` every time, `dist/` is
gitignored and never committed.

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

---

## Equation Rendering (LaTeX → SVG)

Each `Equation` in `src/equations/data.rs` has a `latex:` field. These are
pre-rendered to SVG by MathJax, embedded into the binary by `build.rs`, and
rasterized at runtime with resvg (`src/equations/eqsvg.rs`). Equations with an
empty `latex:` fall back to the Unicode `formula:` text.

**To regenerate after editing any `latex:` field:**

```sh
cd tools
npm install        # first time only
npm run gen        # writes assets/eq/<hash>.svg, then just rebuild the app
```

`tools/gen_svg.mjs` parses `data.rs`, renders each LaTeX string, and names the
file by an FNV-1a hash of the LaTeX (matched at runtime in `eqsvg.rs`). The
generated SVGs in `assets/eq/` are committed, so a plain `cargo`/`trunk` build
needs no Node. Preview helpers: `cargo run --example eq_png -- <svg>` and
`cargo run --example eq_montage -- assets/eq/*.svg`.
