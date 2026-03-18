# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

GlowTerm is a GPU-accelerated terminal emulator built in Rust. It combines Alacritty-level performance with rich visual effects (animations, shaders, particles). The architecture is a 5-layer stack where data flows upward: PTY bytes → terminal parsing → GPU rendering → animations → UI compositing.

## Build & Development Commands

```bash
cargo build                          # Build all workspace crates
cargo build --release                # Release build
cargo run                            # Run the application
cargo test                           # Run all tests
cargo test -p glowterm-core          # Test a single crate
cargo test -p glowterm-core test_name # Run a single test
cargo clippy --workspace             # Lint all crates
cargo fmt --all                      # Format all code
cargo fmt --all -- --check           # Check formatting without modifying
```

## Architecture — 5-Layer Stack + NL Command Interpreter

```
L5    UI Layer (glowterm-ui)          — Tabs, splits, status bar, command palette. Uses winit.
L4    Animation Engine (glowterm-animations) — Cursor effects, particles, easing, transitions.
L3    GPU Renderer (glowterm-renderer) — wgpu pipeline, glyph atlas, WGSL post-processing shaders.
L2.5  NL Commands (glowterm-nlcmd)    — "create folder Shihab" → mkdir Shihab. Local pattern engine.
L2    Terminal Emulator (glowterm-core) — VT100/xterm parsing via vte, cell grid buffer, scrollback.
L1    PTY Backend (glowterm-pty)       — Shell process spawning, async I/O via tokio, ConPTY on Windows.
```

Each layer is an independent crate in `crates/`. Additional crates: `glowterm-config` (TOML + hot-reload) and `glowterm-nlcmd` (natural language → shell command translation).

## Workspace Layout

- `Cargo.toml` — Workspace root defining all member crates
- `crates/glowterm-{core,pty,renderer,animations,ui,config,nlcmd}/` — Layer crates
- `src/main.rs` — Application entry point and winit event loop
- `shaders/*.wgsl` — GPU shaders (glyph, background, bloom, crt, particles)
- `config/default.toml` — Default configuration file

## Key Technology Decisions

- **GPU**: `wgpu` with WGSL shaders — single codebase targets Vulkan/DX12/Metal
- **Font rendering**: `cosmic-text` for shaping, `ab_glyph` as fallback rasterizer
- **Terminal parsing**: `vte` crate (same as Alacritty) for VT100/xterm state machine
- **PTY**: `portable-pty` cross-platform + `windows-rs` for native ConPTY
- **Async**: `tokio` for non-blocking PTY I/O
- **Config**: `glowterm.toml` with `serde` deserialization and `notify` file watcher for hot-reload

## Performance Constraints

- Target 120+ FPS with <2ms input latency
- Glyph rendering via instanced draw calls (2-5 per frame)
- GPU texture atlas for glyphs (~2MB VRAM)
- Idle memory <50MB, startup <200ms

## Development Phases

The project follows a phased build order: Foundation (winit + wgpu + font rendering) → Terminal Core (PTY + VT parsing + grid) → Theming & Config → Animation Engine → Shader Effects → UI Features → Polish.

## Conventions

- Each layer crate should be independently testable
- Layers communicate through well-defined trait interfaces
- Shader files use WGSL format in `shaders/` directory
- Configuration uses TOML format with serde derives

## Workflow Orchestration

### 1. Plan Node Default
- Enter plan mode for ANY non-trivial task (3+ steps or architectural decisions)
- If something goes sideways, STOP and re-plan immediately – don't keep pushing
- Use plan mode for verification steps, not just building
- Write detailed specs upfront to reduce ambiguity

### 2. Subagent Strategy
- Use subagents liberally to keep main context window clean
- Offload research, exploration, and parallel analysis to subagents
- For complex problems, throw more compute at it via subagents
- One tack per subagent for focused execution

### 3. Self-Improvement Loop
- After ANY correction from the user: update `tasks/lessons.md` with the pattern
- Write rules for yourself that prevent the same mistake
- Ruthlessly iterate on these lessons until mistake rate drops
- Review lessons at session start for relevant project

### 4. Verification Before Done
- Never mark a task complete without proving it works
- Diff behavior between main and your changes when relevant
- Ask yourself: "Would a staff engineer approve this?"
- Run tests, check logs, demonstrate correctness

### 5. Demand Elegance (Balanced)
- For non-trivial changes: pause and ask "is there a more elegant way?"
- If a fix feels hacky: "Knowing everything I know now, implement the elegant solution"
- Skip this for simple, obvious fixes – don't over-engineer
- Challenge your own work before presenting it

### 6. Autonomous Bug Fixing
- When given a bug report: just fix it. Don't ask for hand-holding
- Point at logs, errors, failing tests – then resolve them
- Zero context switching required from the user
- Go fix failing CI tests without being told how

## Task Management

1. **Plan First**: Write plan to `tasks/todo.md` with checkable items
2. **Verify Plan**: Check in before starting implementation
3. **Track Progress**: Mark items complete as you go
4. **Explain Changes**: High-level summary at each step
5. **Document Results**: Add review section to `tasks/todo.md`
6. **Capture Lessons**: Update `tasks/lessons.md` after corrections

## Core Principles

- **Simplicity First**: Make every change as simple as possible. Impact minimal code.
- **No Laziness**: Find root causes. No temporary fixes. Senior developer standards.
- **Minimal Impact**: Changes should only touch what's necessary. Avoid introducing bugs.
