# GlowTerm — Lessons Learned

_Updated after corrections to prevent recurring mistakes._

---

## wgpu 25 API changes
- `DeviceDescriptor` has a `trace: Trace` field (use `Trace::Off` to disable)
- `adapter.request_device()` takes only `&DeviceDescriptor` (no second `Option<&Path>` arg)
- `Instance::new()` takes `&InstanceDescriptor` (reference, not owned)

## glyphon version compatibility
- glyphon 0.7 → wgpu 23
- glyphon 0.8 → wgpu 24
- glyphon 0.9 → wgpu 25
- Always match glyphon version to wgpu version

## Rust toolchain on this machine
- Cargo not in bash PATH by default — use `export PATH="/c/Users/Victus/.cargo/bin:$PATH"`
- `tail`, `head` not available in this bash env — use grep/read tools instead
