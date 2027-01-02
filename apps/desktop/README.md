# OpenStreetmeet desktop

Run a Streetlifting competition on Windows, macOS and Linux. Built with
[Tauri](https://tauri.app) and [Svelte](https://svelte.dev).

## Development

Install [Rust](https://rustup.rs), [Node](https://nodejs.org) 26,
[pnpm](https://pnpm.io/installation) 12 and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Then, from
`apps/desktop`:

```sh
pnpm install
pnpm tauri dev    # start the app
pnpm test         # run the UI tests
pnpm tauri build  # build the installers for your system
```

## License

[AGPL-3.0-or-later](../../LICENSE)
