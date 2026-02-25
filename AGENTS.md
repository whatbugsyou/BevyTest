# AGENTS.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Project overview
- This is a single-binary Rust Bevy app (`bevy_test`) that simulates a Red-vs-Blue tile capture arena with an in-game settings/stats panel.
- The crate uses Bevy `0.15` with `dynamic_linking` enabled in `Cargo.toml`.

## Common commands
- Run the app:
  - `cargo run`
- Build (debug / release):
  - `cargo build`
  - `cargo build --release`
- Fast compile check:
  - `cargo check`
- Format:
  - `cargo fmt`
  - Check only: `cargo fmt -- --check`
- Lint:
  - `cargo clippy --all-targets --all-features`
  - Treat warnings as errors when needed: `cargo clippy --all-targets --all-features -- -D warnings`
- Tests:
  - Run all tests: `cargo test`
  - Run a single test by name: `cargo test <test_name>`
  - Run tests in one file target: `cargo test --test <test_target>`

## High-level architecture
- Entry point: `src/main.rs`
  - Registers resources, startup systems, and update systems.
  - Critical ordering:
    - `bullet_tile_collision.after(move_bullets)`
    - `update_setting_value_text.after(handle_setting_buttons)`

- Data model split:
  - `src/components.rs`: ECS components + domain enums (`Team`, `Bullet`, `Tile`, UI marker components, setting button/value components, fragment component, camera marker).
  - `src/resources.rs`: global state/resources (`SpawnTimer`, `TileGrid`, `TileMaterials`, `FireSettings` and adjustment rules).
  - `src/constants.rs`: arena geometry, bullet behavior constants, grid sizing, and fragment animation constants.

- Systems by responsibility:
  - `src/systems/setup.rs`
    - Spawns camera, tile grid, shared materials/resources, and right-side UI panel.
    - Initializes tile ownership by diagonal split.
  - `src/systems/bullet.rs`
    - `spawn_bullets`: timer-driven bullet emission for both teams using current `FireSettings`.
    - `move_bullets`: integrates velocity and bounces off arena bounds.
    - `bullet_tile_collision`: maps bullet world position to grid index, flips tile ownership/material, despawns bullet, spawns shatter fragments.
    - `animate_fragments`: lifetime-based movement and shrink/despawn.
  - `src/systems/ui.rs`
    - Handles button interactions to mutate `FireSettings`.
    - Refreshes per-team setting text and runtime stats text.
    - Keeps camera horizontally aligned with current window width (`sync_camera_with_window`) so arena + right panel stay framed.

## Important implementation details
- Coordinate system conversion is central to collision correctness:
  - Rendering/simulation uses Bevy world space (Y-up).
  - Tile lookup converts to screen-like arena coordinates (Y-down) before computing `(row, col)`.
- Tile storage uses a flat entity array (`TileGrid`) indexed by `row * TILE_COLS + col`; keep this mapping consistent if grid dimensions or coordinate math change.
- Tile recoloring relies on shared material handles in `TileMaterials` for fast team color swaps.
- `FireSettings` defines min/max clamped tuning ranges for bullets-per-shot and bullet speed; UI buttons mutate these through resource methods, not direct field writes.
