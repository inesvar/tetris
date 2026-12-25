---
name: tetris
description: >-
  Load this skill when writing, refactoring, debugging, testing, or reviewing
  code in this modular Tetris Rust workspace, including core_tetris,
  tetris_engine, render_tetris, ui_tetris, or tetris.
---

# Tetris project programming

Also load `programming` for the general workflow, communication, commit, and
difficulties-log rules.

## Project context

This is a long-lived project. Preserve the existing architecture and the
responsibilities of each crate:

- `core_tetris`: pure game logic. Keep it independent
  of OS interaction, wall-clock time, device input, and rendering. Document
  differences with the 2009 tetris guideline.
- `tetris_engine`: engine and input coordination.
- `render_tetris`: rendering types and Piston/OpenGL adapters.
- `ui_tetris`: UI components and interaction.
- `tetris`: application, event-loop, and local/remote wiring.

Unless the user explicitly requested it, do not move responsibilities between
crates, add a crate or dependency, change a public API, or start a broad
refactor. If one becomes necessary, explain the trade-offs and ask first.

## Cargo checks

After relevant changes, run:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace
```

## Commit example

For a focused rotation-rule test, use a commit subject such as
`core_tetris/tetromino: Test rotation at the grid boundary`.
