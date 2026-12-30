# OpenStreetmeet desktop app

The app that organizers use to run a streetlifting competition on Windows,
macOS and Linux. It is built with [Tauri](https://tauri.app): the UI is written
in Svelte, and the competition rules come from the `osm_domain` crate.

## Prerequisites

- [Rust](https://rustup.rs). `rustup` installs the version set in
  `rust-toolchain.toml` the first time you build.
- [Node](https://nodejs.org), in the version set in `.node-version`.
- [pnpm](https://pnpm.io/installation) 12.
- The system libraries that Tauri needs. On Debian and Ubuntu:

  ```sh
  sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

  For Windows, macOS and other Linux distributions, follow the
  [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

## Run the app

Run these commands from `apps/desktop`:

```sh
pnpm install
pnpm tauri dev
```

The first build takes a few minutes. After that, the UI reloads when you save a
file, and the app restarts when you change Rust code.

## Check your changes

```sh
pnpm format
pnpm lint
pnpm check
pnpm test
```

If you changed Rust code, run these too:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Build the installers

```sh
pnpm tauri build
```

Tauri builds the installers for the system you are on and writes them to
`target/release/bundle`, at the root of the repository.

Each pull request that touches the app also builds them for every system. To try
one, open the "Installers CI" run of the pull request and download it from the
"Artifacts" section within 7 days. The installers are not signed yet, so Windows
and macOS warn you before opening them.

## Find your way around

- `src`: the UI. `src/lib/commands.ts` has a typed function for each Rust
  command.
- `src-tauri/src/commands.rs`: the Rust commands that the UI calls, and how to
  add one.
- `src-tauri/tauri.conf.json`: the window and installer settings.
  `src-tauri/tauri.linux.conf.json` changes some of them for Linux.
- `../../crates/osm_domain`: the domain logic.
