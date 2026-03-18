# GlowTerm — Comprehensive Project Blueprint

> GPU-accelerated terminal emulator in Rust — Alacritty's speed meets Hyper's aesthetics, with an animation engine and natural language command interpreter baked in.

---

## Table of Contents

1. [Vision](#vision)
2. [Core Architecture](#core-architecture)
3. [Layer Breakdown](#layer-breakdown)
   - [L1 — PTY Backend](#l1--pty-backend)
   - [L2 — Terminal Emulator](#l2--terminal-emulator)
   - [L2.5 — Natural Language Command Interpreter](#l25--natural-language-command-interpreter)
   - [L3 — GPU Renderer](#l3--gpu-renderer)
   - [L4 — Animation Engine](#l4--animation-engine)
   - [L5 — UI Layer](#l5--ui-layer)
4. [Technology Stack](#technology-stack)
5. [Configuration System](#configuration-system)
6. [Project Structure](#project-structure)
7. [Development Phases](#development-phases)
8. [Performance Targets](#performance-targets)
9. [Stretch Goals](#stretch-goals)
10. [Inspiration & References](#inspiration--references)

---

## Vision

A fully customizable, GPU-accelerated terminal emulator built in Rust where every pixel, animation, and interaction is under your control. Every layer is independently testable and replaceable — from the raw PTY bytes at the bottom to the composited UI chrome at the top.

---

## Core Architecture

The project is organized into five vertical layers plus a command intelligence layer, each owning a distinct concern:

```
┌─────────────────────────────────────┐
│  5. UI Layer                        │  Tabs, splits, status bar, widgets
├─────────────────────────────────────┤
│  4. Animation Engine                │  Effects, transitions, particles
├─────────────────────────────────────┤
│  3. GPU Renderer                    │  wgpu, glyph rasterization, shaders
├─────────────────────────────────────┤
│ 2.5 NL Command Interpreter         │  "create folder Shihab" → mkdir Shihab
├─────────────────────────────────────┤
│  2. Terminal Emulator               │  VT100/xterm parsing, grid buffer
├─────────────────────────────────────┤
│  1. PTY Backend                     │  Shell process, I/O, Windows ConPTY
└─────────────────────────────────────┘
```

Data flows upward: raw bytes from the PTY are parsed into grid mutations by the emulator, rendered to the GPU by the renderer, animated by the engine, and composited into the final UI by the top layer. In the downward direction, user input can optionally pass through the NL Command Interpreter — when toggled on, plain English is translated into shell commands before being sent to the PTY.

---

## Layer Breakdown

### L1 — PTY Backend

**Crates:** `portable-pty`, `windows-rs`, `tokio`

The lowest layer. Spawns and manages shell processes, forwards raw I/O, and handles resize events. Supports multiple concurrent PTY sessions — one per tab or split pane.

**v1 Features:**

- Spawn `bash`, `zsh`, `PowerShell`, `cmd` — cross-platform
- Async I/O via `tokio`; handle `SIGWINCH` (Unix) and ConPTY resize (Windows)
- Multiple concurrent sessions for tabs and splits
- Native Windows ConPTY support via `windows-rs`

**Stretch Goals:**

- SSH integration with session save/restore

---

### L2 — Terminal Emulator

**Crates:** `vte`, `unicode-width`, `glowterm-core`

Industry-standard VT100/xterm/ANSI escape sequence state machine. Maintains a 2D cell grid (character + fg/bg color + attributes). Handles selection and clipboard independently from rendering.

**v1 Features:**

- Full VT100/xterm/ANSI escape sequence parsing via `vte`
- Cell grid buffer: character, fg/bg color, bold/italic/underline/strikethrough
- Configurable scrollback buffer
- Selection, clipboard copy/paste, search in scrollback
- Unicode and wide character support (CJK, combining code points)

**Stretch Goals:**

- Sixel and Kitty image protocol

---

### L2.5 — Natural Language Command Interpreter

**Crate:** `glowterm-nlcmd`

A built-in command intelligence layer that lets users type plain English instead of memorizing shell syntax. This is **not** an AI chatbot — it's a local, offline pattern-matching engine that translates natural language into shell commands and shows the translation before executing. Think of it as autocorrect for the terminal.

**How it works:**

1. User presses `Ctrl+Space` to toggle **NL Mode** (a visual indicator appears in the status bar)
2. User types natural language: `create a folder here. Name: Shihab`
3. GlowTerm translates it: `→ mkdir Shihab`
4. User sees the translated command and presses `Enter` to confirm, or `Esc` to cancel
5. The confirmed command is sent to the PTY and executed normally

**v1 Features:**

- **Keybinding toggle**: `Ctrl+Space` switches between normal shell mode and NL mode
- **Local pattern engine**: Rule-based matcher — no internet, no API keys, instant, fully private
- **Confirm before execute**: Always shows the translated shell command and waits for `Enter`
- **Visual NL mode indicator**: Status bar shows `[NL]` when active, input line changes color/style
- **Cross-platform commands**: Generates correct commands for the detected shell (PowerShell, bash, cmd)

**Supported command categories (v1):**

| Natural Language | Shell Command |
|-----------------|---------------|
| "create a folder called Shihab" | `mkdir Shihab` |
| "delete the file test.txt" | `rm test.txt` |
| "go to Documents" | `cd ~/Documents` |
| "open folder Shihab" | `cd Shihab` (or `explorer Shihab` on Windows if context implies GUI) |
| "show all files here" | `ls -la` / `dir` |
| "find files named *.log" | `find . -name "*.log"` / `Get-ChildItem -Filter *.log` |
| "copy file.txt to backup/" | `cp file.txt backup/` |
| "rename old.txt to new.txt" | `mv old.txt new.txt` |
| "what's my current folder" | `pwd` |
| "show disk space" | `df -h` / `Get-PSDrive` |
| "search for 'TODO' in all rust files" | `grep -r "TODO" --include="*.rs"` |
| "compress the logs folder" | `tar -czf logs.tar.gz logs/` |
| "show running processes" | `ps aux` / `tasklist` |
| "kill process 1234" | `kill 1234` / `taskkill /PID 1234` |

**Pattern engine design:**

- Tokenizer splits input into intent + subject + modifiers
- Intent vocabulary: create, delete, remove, go, open, show, list, find, copy, move, rename, search, compress, kill, etc.
- Subject extraction: file names, folder names, paths (quoted or unquoted)
- Modifier handling: "here" → current directory, "all" → recursive flag, "called/named" → name parameter
- Shell-aware output: detects current shell (bash/zsh/PowerShell/cmd) and generates the correct syntax
- Fuzzy matching: tolerates typos and alternate phrasings ("make a dir" = "create a folder")

**Stretch Goals:**

- Command history learning: frequently used NL patterns get prioritized
- Multi-step commands: "create folder Projects and go into it" → `mkdir Projects && cd Projects`
- Undo support: "undo" reverses the last NL-translated command when possible
- Community pattern packs: downloadable rule sets for git, docker, npm, etc.

---

### L3 — GPU Renderer

**Crates:** `wgpu`, `cosmic-text`, `ab_glyph`, `glowterm-renderer`

Core rendering pipeline. Rasterizes font glyphs into a GPU texture atlas and draws thousands of glyphs in 1–2 instanced draw calls per frame. A post-processing pipeline runs WGSL shaders after the main pass.

**v1 Features:**

- Instanced glyph rendering: 2–5 draw calls per frame
- Glyph atlas: ~2 MB VRAM texture cache
- Post-processing shaders: bloom/glow, CRT scanlines, chromatic aberration, noise overlay
- Background rendering: static images, video decoded frames, animated gradients
- Target: 120+ FPS, <2ms input latency

**Shaders (WGSL):**

| Shader | File | Effect |
|--------|------|--------|
| Glyph | `glyph.wgsl` | Text rendering with instancing |
| Background | `background.wgsl` | Image/video/gradient compositing |
| Bloom | `bloom.wgsl` | Bloom/glow post-processing |
| CRT | `crt.wgsl` | Scanline effect |
| Particles | `particles.wgsl` | Particle system pass |

**Stretch Goals:**

- Multi-monitor GPU selection
- Recording terminal sessions as GIFs

---

### L4 — Animation Engine

**Crates:** `glowterm-animations`, `instant`

Frame-accurate animation system with its own timing loop. All effects are individually togglable and configurable via duration, intensity, and trigger settings. Provides an easing library and GPU-side shader uniforms for time-based effects.

**v1 Features:**

- Cursor styles: fade, pulse, rainbow cycle, bounce blink
- Text entry effects: fade-in, typewriter, slide-from-side
- Smooth scroll with cubic-bezier easing curves
- Tab switch transitions: slide, fade, flip
- Particle system: sparks on keypress — color, count, lifetime, and spread are all configurable

**Easing Functions:**

Linear, ease-in, ease-out, ease-in-out, bounce, elastic, cubic-bezier

**Stretch Goals:**

- Matrix rain, snow, and fire particle modes
- Glitch effects: random character scramble, RGB split, distortion

---

### L5 — UI Layer

**Crates:** `winit`, `glowterm-ui`

Top-level compositing layer. Owns all visual chrome: tab strip, split pane management, status bar widgets, command palette, and context menus. Communicates downward to spawn new PTY sessions for new tabs and splits.

**v1 Features:**

- Draggable, reorderable, closable tabs with icons
- Horizontal and vertical split panes with resizable dividers
- Status bar: git branch, CPU/RAM, clock, custom widgets
- Command palette with fuzzy search (Ctrl+Shift+P)
- Right-click context menus with configurable actions
- Notification toasts: in-terminal popups for events

**Stretch Goals:**

- Lua/WASM plugin system for custom widgets
- Starship-like custom prompt rendering with powerline glyphs

---

## Technology Stack

| Component | Crate / Tech | Layer | Rationale |
|-----------|-------------|-------|-----------|
| Windowing | `winit` | UI | Cross-platform window and event loop. Handles keyboard, mouse, and resize uniformly on Win/Mac/Linux. |
| GPU rendering | `wgpu` | Renderer | Vulkan/DX12/Metal/WebGPU backend in safe Rust. Write WGSL shaders once, run everywhere. |
| Font rasterization | `cosmic-text` | Renderer | Fast Unicode glyph shaping with complex script support. Feeds directly into the GPU atlas. |
| Fallback font | `ab_glyph` | Renderer | Lightweight rasterizer for simple cases. Faster startup before the full atlas warms up. |
| Terminal parsing | `vte` | Emulator | Industry-standard VT100/xterm state machine. Same crate used by Alacritty. Battle-tested. |
| PTY (cross-platform) | `portable-pty` | PTY | Abstracts Unix PTY and Windows ConPTY behind one API. Supports resize and multiple sessions. |
| PTY (Windows) | `windows-rs` | PTY | Raw ConPTY API access for full Windows terminal fidelity. Handles pseudoconsole lifecycle. |
| Async I/O | `tokio` | PTY | Drives async PTY reads/writes without blocking the render thread. Handles concurrent sessions. |
| Shader language | WGSL | Renderer | wgpu's native shader language. Compiled to SPIR-V/DXIL/MSL at runtime. Type-safe. |
| Config format | `toml` + `serde` | Config | Human-friendly, comment-supporting config files. serde derives zero-boilerplate deserialization. |
| Hot-reload | `notify` | Config | Cross-platform file system watcher. Triggers config re-parse on save — no restart needed. |
| Unicode | `unicode-width` | Emulator | Correct cell width for wide CJK chars and combining code points. Critical for grid alignment. |
| NL commands | `glowterm-nlcmd` | NL Interpreter | Local pattern-matching engine that translates plain English to shell commands. No network, no API keys. |

---

## Configuration System

A single `glowterm.toml` with hot-reload support. Changes apply instantly without restarting.

```toml
[window]
opacity        = 0.92
blur           = true
decorations    = "none"         # borderless window
startup_size   = "120x40"

[font]
family         = "JetBrains Mono"
size           = 14
bold_is_bright = true

[theme]
name           = "cyberpunk"
background     = "#0a0a1a"
foreground     = "#00ff88"
cursor         = "#ff00ff"
# full 16-color + extended palette

[background]
type           = "image"        # "solid" | "image" | "video" | "gradient"
path           = "~/.config/glowterm/bg.png"
opacity        = 0.15
blur_radius    = 20

[animations]
enabled            = true
cursor_style       = "pulse"    # "block" | "beam" | "underline" | "pulse" | "rainbow"
cursor_blink_speed = 600
text_entry         = "fade_in"  # "none" | "fade_in" | "typewriter" | "slide"
scroll             = "smooth"
tab_transition     = "slide"
keypress_particles = true
matrix_rain        = false

[animations.particles]
color       = "#00ff88"
count       = 8
lifetime_ms = 400
spread      = 30

[effects]
crt_scanlines        = false
bloom                = true
bloom_intensity      = 0.3
chromatic_aberration = false
noise                = 0.02

[keybindings]
copy             = "Ctrl+Shift+C"
paste            = "Ctrl+Shift+V"
new_tab          = "Ctrl+Shift+T"
split_horizontal = "Ctrl+Shift+H"
split_vertical   = "Ctrl+Shift+V"
command_palette  = "Ctrl+Shift+P"
nl_mode_toggle   = "Ctrl+Space"

[nl_commands]
enabled          = true
confirm_before_run = true           # show translated command and wait for Enter
indicator_color  = "#ff9900"        # status bar [NL] badge color

[status_bar]
enabled  = true
position = "bottom"
modules  = ["git_branch", "clock", "cpu", "ram"]
```

---

## Project Structure

```
glowterm/
├── Cargo.toml                   # Workspace root
├── crates/
│   ├── glowterm-core/           # Terminal emulation, grid, parsing
│   ├── glowterm-pty/            # PTY backend (ConPTY + Unix)
│   ├── glowterm-renderer/       # wgpu rendering, shaders, glyph atlas
│   ├── glowterm-animations/     # Animation engine, easing, particles
│   ├── glowterm-ui/             # Tabs, splits, status bar, widgets
│   ├── glowterm-config/         # TOML config parsing, hot-reload
│   └── glowterm-nlcmd/          # Natural language → shell command interpreter
├── src/
│   └── main.rs                  # App entry point, event loop
├── shaders/
│   ├── glyph.wgsl               # Text rendering shader
│   ├── background.wgsl          # Background effects
│   ├── bloom.wgsl               # Bloom post-processing
│   ├── crt.wgsl                 # CRT effect
│   └── particles.wgsl           # Particle system
├── assets/
│   └── fonts/                   # Bundled fallback fonts
└── config/
    └── default.toml             # Default configuration
```

---

## Development Phases

### Phase 1 — Foundation (Weeks 1–3)

**Milestone: A window that displays colored text via GPU**

- Window creation with `winit`
- Basic `wgpu` setup: surface, device, pipeline
- Font loading and glyph atlas generation
- Render static text on screen with color support

---

### Phase 2 — Terminal Core (Weeks 4–6)

**Milestone: A working terminal — run commands, see output**

- PTY spawning (ConPTY on Windows, `portable-pty` on Unix)
- VT escape sequence parsing with `vte`
- Cell grid buffer with colors and attributes
- Keyboard input forwarding to PTY
- Scrollback buffer implementation

---

### Phase 3 — Theming & Config (Weeks 7–8)

**Milestone: Fully themeable terminal**

- TOML config loading with `serde`
- Color scheme support (16-color + extended palette)
- Font configuration (family, size, weight)
- Window opacity and transparency
- Background image rendering
- Hot-reload on config file change via `notify`

---

### Phase 4 — Animation Engine (Weeks 9–11)

**Milestone: Animated, living terminal**

- Animation loop and frame timing system
- Cursor animations: blink, pulse, rainbow
- Smooth scrolling with easing curves
- Text entry effects: fade-in, typewriter
- Particle system: keypress sparks

---

### Phase 5 — Shader Effects (Weeks 12–13)

**Milestone: Cinematic visual effects**

- Post-processing render pipeline
- Bloom/glow shader
- CRT scanline shader
- Background blur (Gaussian)
- Chromatic aberration
- Noise/grain overlay

---

### Phase 6 — UI Features (Weeks 14–16)

**Milestone: Full-featured terminal UI**

- Tab system: draggable, reorderable, closable
- Split pane support: horizontal and vertical
- Status bar with git, CPU, RAM, clock modules
- Command palette with fuzzy search
- Right-click context menu

---

### Phase 6.5 — Natural Language Commands (Weeks 16–17)

**Milestone: Type English, run shell commands**

- NL mode toggle via `Ctrl+Space` with status bar indicator
- Pattern engine: tokenizer → intent/subject/modifier extraction
- Shell-aware output (bash/zsh/PowerShell/cmd detection)
- Confirm-before-execute UI: show translated command, wait for Enter
- v1 command vocabulary: file ops, navigation, search, process management
- Fuzzy matching for typos and alternate phrasings

---

### Phase 7 — Polish (Weeks 18–20)

**Milestone: Release-ready v1.0**

- Clipboard integration
- Selection rendering
- Search in scrollback buffer
- Performance profiling and optimization
- Windows installer packaging

---

## Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Frame rate | 120+ FPS | On mid-range GPU |
| Input latency | <2 ms | Keyboard to screen |
| Memory (idle) | <50 MB | Base shell session |
| Startup time | <200 ms | Cold launch to usable |
| Glyph cache | ~2 MB VRAM | GPU texture atlas |
| Draw calls/frame | 2–5 | Instanced rendering |

### Frame Budget Breakdown (120 FPS = ~8.3ms/frame)

| Subsystem | Share | Notes |
|-----------|-------|-------|
| GPU rendering | ~55% | Instanced glyph draw + post-FX shaders |
| Animation tick | ~10% | Easing + particle simulation |
| PTY I/O | ~12% | tokio async read/write loop |
| VT parsing | ~8% | vte state machine per byte |
| Config/UI/misc | ~5% | notify, config hot-reload, UI events |
| Idle headroom | ~10% | Buffer for spikes and future features |

---

## Stretch Goals (Post v1.0)

- **Plugin system** — Lua/WASM plugin API for custom status bar widgets and actions
- **Image protocols** — Sixel and Kitty image protocol for inline terminal images
- **SSH integration** — Native SSH with session save and restore
- **Ligature support** — Font ligature rendering in the glyph atlas
- **Multi-monitor GPU selection** — Choose rendering GPU per monitor
- **Session recording** — Export terminal sessions as animated GIFs
- **AI autocomplete overlay** — Inline completions rendered in the terminal
- **Matrix rain / snow / fire** — Additional particle system modes

---

## Inspiration & References

| Project | What to learn |
|---------|--------------|
| [Alacritty](https://github.com/alacritty/alacritty) | GPU rendering architecture, VT parsing with `vte` |
| [WezTerm](https://github.com/wez/wezterm) | Tabs, splits, Lua config system |
| [Hyper](https://github.com/vercel/hyper) | Visual customization philosophy |
| [cool-retro-term](https://github.com/Swordfish90/cool-retro-term) | CRT and retro shader effects |
| [Windows Terminal](https://github.com/microsoft/terminal) | ConPTY integration, XAML UI patterns |

---

*GlowTerm Blueprint — v1.0 planning document*
