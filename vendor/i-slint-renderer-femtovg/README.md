
# Slint FemtoVG Renderer

This crate renders Slint GUIs on the GPU with FemtoVG, through OpenGL,
or through WGPU with Metal, Vulkan, and Direct3D.
Built for WebAssembly, it renders in the browser through WebGL.
It's portable and easier to compile than the Skia renderer,
so the `slint` crate enables it by default with the `renderer-femtovg` feature.

**NOTE**: This library is an **internal** crate of the [Slint project](https://slint.dev).
This crate should **not be used directly** by applications using Slint.
You should use the `slint` crate instead.

**WARNING**: This crate does not follow the semver convention for versioning and can
only be used with `version = "=x.y.z"` in Cargo.toml.

## SwagUI contour blur patch

Pinned to Slint 1.19.1. A blur Rectangle immediately followed by a Path with `clip: true` uses that Path as its backdrop mask. Both drawing and masking share the fitted path conversion, including the viewbox, stroke inset, fill rule and geometry offset. Other backdrop blurs retain rounded rectangle masks.

Renderer changes are in `itemrenderer.rs` and `lib.rs`. Upstream licenses are preserved in `LICENSES/`.

Cached layers skip subtrees with active nested backdrop blur. Offscreen cached layers are released. Hinted layers share an 8 MiB per-window budget; older layers unused by the current frame can be evicted. Layers that exceed the budget or 4096 pixels per side render directly. Mandatory compositing targets, framebuffers, font/image textures and driver allocations are outside this cache budget.

Fitted Path and rectangle geometry are cached separately from textures and invalidated through Slint property dependencies. Drawing and the contour blur mask share the fitted path cache. Geometry is released when its component is destroyed and invalidated when the scale factor changes.

`cache_statistics(&slint_window)` returns the last rendered frame's reserved hinted-layer bytes, eviction count and cumulative geometry preparation count. These are renderer diagnostics, not process or total GPU memory measurements.
