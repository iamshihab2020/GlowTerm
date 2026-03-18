# GlowTerm — Task Tracker

## Phase 1 — Foundation (Window + GPU + Font Rendering) ✅

- [x] Initialize Cargo workspace with all 7 crates
- [x] Set up winit window creation with ApplicationHandler event loop
- [x] wgpu setup: instance, adapter, device, queue, surface, config
- [x] Font loading + glyph atlas via glyphon (cosmic-text + swash)
- [x] Render colored text on screen ("Hello from GlowTerm!" in #00ff88)
- [x] Write glyph.wgsl shader (placeholder for future custom effects)
- [x] config/default.toml with placeholder settings
- [x] Continuous redraw loop, resize handling, DPI-aware

## Phase 2 — Terminal Core

- [ ] PTY spawning (ConPTY on Windows, portable-pty on Unix)
- [ ] VT escape sequence parsing with vte
- [ ] Cell grid buffer (char + fg/bg + attributes)
- [ ] Keyboard input forwarding to PTY
- [ ] Scrollback buffer

## Phase 3 — Theming & Config

- [ ] TOML config loading with serde
- [ ] Color scheme support
- [ ] Font configuration
- [ ] Window opacity/transparency
- [ ] Background image rendering
- [ ] Hot-reload via notify

## Phase 4 — Animation Engine

- [ ] Animation loop and frame timing
- [ ] Cursor animations (blink, pulse, rainbow)
- [ ] Smooth scrolling with easing
- [ ] Text entry effects
- [ ] Particle system (keypress sparks)

## Phase 5 — Shader Effects

- [ ] Post-processing render pipeline
- [ ] Bloom/glow shader
- [ ] CRT scanline shader
- [ ] Background blur
- [ ] Chromatic aberration
- [ ] Noise/grain overlay

## Phase 6 — UI Features

- [ ] Tab system (draggable, reorderable, closable)
- [ ] Split pane support
- [ ] Status bar (git, CPU, RAM, clock)
- [ ] Command palette with fuzzy search
- [ ] Right-click context menu

## Phase 7 — Polish

- [ ] Clipboard integration
- [ ] Selection rendering
- [ ] Search in scrollback
- [ ] Performance profiling and optimization
- [ ] Windows installer packaging

---

## Review / Notes

### Phase 1 Review
- **Crate versions**: wgpu 25.0, glyphon 0.9.0, winit 0.30.13
- **wgpu 25 API changes**: `DeviceDescriptor` requires `trace: Trace::Off` field, `request_device` takes 1 arg (no separate trace param)
- All checks pass: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt`
- Window opens with dark background (#0a0a1a) and green text (#00ff88) via GPU
