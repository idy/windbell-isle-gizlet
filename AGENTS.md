# Windbell Isle

See [README.md](README.md) for toolchains, controls, packages and the rendering budget.

- Keep desktop, handheld and web on the same simulation. Use Gizlet device-input and respect the launcher environment.
- Preserve the Store identity and existing saves. Keep the six routes playable without optional shards.
- Run `./scripts/dev.sh test`, `cargo fmt --check` and Clippy before committing. Validate packages and browser play after changing the assets, packaging or rendering.
- Compare native captures at 640×480 and 1024×768 and a wide desktop size. Keep GPU setup after window creation and release resources before closing the window.
- A push to main triggers a development release. A matching version tag on main publishes a stable build. Update screenshots from the native capture mode and record asset sources in assets/ASSETS.md.
