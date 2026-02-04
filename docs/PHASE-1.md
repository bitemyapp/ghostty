Review Summary

- Core terminal logic lives under src/terminal with the public VT surface in src/lib_vt.zig. The VT API also exports a small C ABI set (OSC/SGR/key/paste) and has wasm-specific exports. src/lib_vt.zig and src/terminal/c/main.zig
  are the cleanest “first port” surfaces.
- The embedding C API is defined in include/ghostty.h and exported from src/main_c.zig. It already exposes app/surface/config/runtime callbacks, which is exactly the boundary we can target for a Rust core while keeping the
  current UI.
- The app/IO/rendering chain is: src/App.zig → src/Surface.zig → src/termio/Termio.zig (PTY + stream parser + terminal state) → src/renderer/Thread.zig and src/renderer.zig (backend-selected renderer). This is the high‑coupling
  area we should defer until VT parity exists.
- GTK UI is implemented in src/apprt/gtk with a small, clear API surface in src/apprt/gtk.zig and src/apprt/gtk/App.zig. Keeping it intact implies the Rust core should look like the existing C embedding API.
- Acceptance tests live in test/ and are screenshot-based; they’re good for renderer parity but too heavy for early VT iteration.

How We Should Get Started

1. Stand up a Rust workspace focused on VT + C ABI
    - Create rust/ as the new root for Rust with a workspace and an initial ghostty-vt crate.
    - Target parity with the VT public API in src/lib_vt.zig, including the C ABI from src/terminal/c/main.zig.
    - Keep include/ghostty.h as the source of truth for types and symbol names; Rust should implement the same functions and layouts.
2. Port the smallest C ABI surface first (fast feedback)
    - Start with OSC, SGR, key event/encode, paste safety, and color getters from src/terminal/c/.
    - These are isolated, have existing Zig tests, and will validate our Rust FFI layout early.
    - Deliverable: a Rust cdylib or staticlib that exports the same symbols as the Zig VT C API.
3. Build a differential VT harness before touching IO/rendering
    - Add a small harness that feeds byte streams into both Zig VT and Rust VT and compares a deterministic terminal state dump.
    - This lives outside the heavy test/ suite and will be our primary parity gate.
4. Only after VT parity, expand to terminal state + IO
    - Port the core terminal state machine in src/terminal/Terminal.zig next, then src/termio/Termio.zig.
    - This is where the threading and mailbox behavior tie into renderer and runtime; having VT parity first reduces risk and gives us confidence.
5. GTK-first integration plan (when ready)
    - Once Rust exposes the embedding C API from include/ghostty.h, wire the GTK runtime to it in a thin Zig shim rather than rewriting GTK.
    - This keeps src/apprt/gtk intact and lets Linux/GTK be the first platform to use the Rust core.
