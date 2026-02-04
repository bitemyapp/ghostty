Below is a concrete, phased plan tailored to this repo’s structure (notably src/terminal, src/renderer, src/font, src/termio, src/apprt, include/ghostty.h, and test/). It keeps behavior identical unless performance or correctness
demonstrably improves, and it assumes we’ll do an incremental, test‑verified port rather than a big‑bang rewrite.

Assumptions

- Core behavior parity is enforced by existing and new tests, with any intentional behavior change documented as a performance/correctness fix.
- We preserve the existing C embedding API in include/ghostty.h, even if its implementation moves to Rust.
- “Entire project in Rust” applies to the shared core and platform integrations; platform UI constraints (SwiftUI on macOS, GTK on Linux) may require non‑Rust glue.

Decisions (2026-02-04)

- Keep the existing GUI code for now (SwiftUI on macOS, GTK on Linux). We will only replace the shared core with Rust and re-evaluate a full Rust UI rewrite later.
- Incremental coexistence is allowed, with Rust and Zig living in separate sub-directories during the port.
- Linux/GTK is the first-class platform during the port.

Plan

1. Phase 0: Scope, acceptance criteria, and invariants
    - Define “functionally identical” in concrete terms: terminal state snapshots, output timing tolerance, rendering output diffs, keybindings, config behavior, and CLI output.
    - Enumerate allowed improvements: measurable performance wins, correctness bug fixes, security hardening.
    - Decide whether native UIs remain (SwiftUI, GTK) with Rust core or are fully replaced.
2. Phase 1: Inventory and baseline harness
    - Map Zig modules to Rust crate targets using src/terminal, src/renderer, src/font, src/termio, src/apprt, src/config, src/cli.
    - Build baseline conformance and regression harness from test/ and existing xterm audit data.
    - Add “golden transcript” tests: feed byte streams into both Zig and Rust and compare terminal state dumps.
3. Phase 2: Rust workspace scaffold and build system
    - Create a Cargo workspace with crates roughly aligned to the current structure:
        - ghostty-vt (terminal parser/state) from src/terminal and src/lib_vt.zig
        - ghostty-renderer from src/renderer
        - ghostty-font from src/font
        - ghostty-io from src/termio and src/pty.zig
        - ghostty-config from src/config
        - ghostty-platform from src/apprt
        - ghostty-cli from src/cli and src/main_ghostty.zig
        - ghostty-ffi for the C API defined in include/ghostty.h
    - Add CI targets for macOS, Linux, and wasm (for libghostty-vt).
    - Generate headers with cbindgen and enforce ABI layout with #[repr(C)] and layout tests.
4. Phase 3: Port libghostty-vt first
    - Implement parser and terminal state in Rust, targeting no_std where necessary for wasm.
    - Run differential tests against Zig: same inputs, same state dumps.
    - Expose the C API for libghostty-vt, keeping symbols/structures compatible with include/ghostty.h.
5. Phase 4: Port terminal core and IO
    - Port src/termio, src/pty.zig, terminal state machines, scrollback, selection, search, tabs.
    - Keep the IO threading model and behavior, only changing internals when there’s a clear win.
    - Add performance baselines and microbenchmarks to guard regressions.
6. Phase 5: Port rendering
    - Preserve the multi‑backend model: Metal, OpenGL, WebGL (src/renderer/Metal.zig, OpenGL.zig, WebGL.zig).
    - Keep shader code and atlas behavior, replacing Zig glue with Rust (e.g., metal-rs, glow).
    - Validate rendering parity via image tests and timing metrics.
7. Phase 6: Port font stack and shaping
    - Port the font discovery and shaping pipeline in src/font.
    - Preserve platform‑native font discovery (CoreText on macOS, Fontconfig/Freetype on Linux).
    - Validate glyph metrics, ligatures, and fallback behavior with existing and new tests.
8. Phase 7: Platform integrations and apps
    - macOS: keep SwiftUI app, swap in Rust core via C API, preserve existing UX.
    - Linux/GTK: re‑implement the GTK app in Rust (gtk4-rs) or keep a C/GTK thin layer over the Rust core.
    - Ensure feature parity in windowing, tabs, splits, clipboard, IME, and settings.
9. Phase 8: De‑Zig and packaging
    - Replace Zig build outputs with Cargo builds.
    - Update nix, flatpak, snap, pkg packaging.
    - Remove Zig toolchain dependency after parity and performance goals are met.
10. Phase 9: Performance and correctness improvements (post‑parity)

- Parser SIMD, reduced allocations, tighter hot paths in rendering/IO.
- Harden input parsing and sandboxed features for correctness/security.
- Document each intentional deviation and provide measurable benefit.

Parallelizable tracks

- ghostty-vt port and ABI‑compatible C API can proceed while renderer and font stack porting start in parallel.
- Platform app integration can start once ghostty-ffi and a stable ghostty-vt exist.

Key risks and mitigations

- GPU backend complexity: mitigate with staged rendering parity tests and fallback paths.
- Font/shaping subtlety: mitigate with deterministic snapshot tests and font fixtures.
- IO timing behavior: mitigate with jitter benchmarks and replay traces.
