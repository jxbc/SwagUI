# Getting started

[SwagUI](../../README.md)

## Running and building

Requirements:

- Rust 1.95 or later and Cargo.
- On Windows with MSVC: Visual Studio Build Tools with C++ tools and the Windows SDK.
- Platform dependencies listed in the [Slint setup guide](https://docs.slint.dev/latest/docs/slint/guide/getting-started/).

Run the component gallery:

```sh
cargo run --locked
```

Expand the window to at least 1360 × 680 to show the phone preview with Swag Home and Settings. Rooms and Scenes switch content in place. Settings sections enter from the right; going back brings the previous screen over from the left. Settings → Performance → Blur switches between blurred wallpaper and a solid background.

Run the minimal example:

```sh
cargo run --locked -p swag-ui-quickstart
```

Build the gallery for release:

```sh
cargo build --release --locked -p swag-ui-gallery
```

On Windows, the executable is `target/release/swag-ui.exe`.

## Project structure

```text
SwagUI/
  Cargo.toml
  build.rs
  src/lib.rs
  ui/
    swag.slint
    icons.slint
  assets/
    fonts/
    icons/
  examples/
    quickstart/
    gallery/
      assets/
      src/main.rs
      ui/app-window.slint
      build.rs
      Cargo.toml
```

| Path | Purpose |
| --- | --- |
| `src/lib.rs` | Reusable input handlers, code highlighting, and optional file selection |
| `ui/swag.slint` | Public components, theme, and shared types |
| `ui/icons.slint` | MynaUI icons |
| `examples/quickstart` | Minimal application using SwagUI |
| `examples/gallery` | Component gallery and phone preview |

## Using SwagUI in your project

The complete starter is in [examples/quickstart](../../examples/quickstart). For a new project, create these four files.

`Cargo.toml`:

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
swag-ui = { git = "https://github.com/jxbc/SwagUI" }
slint = { version = "=1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg", "compat-1-18"] }

[build-dependencies]
slint-build = { version = "=1.19.1", features = ["experimental-module-builds"] }
```

For Jelly contour blur in a separate application, also connect the [FemtoVG renderer patch](../guides/jelly/README.md#renderer-patch).

`build.rs`:

```rust
fn main() {
    slint_build::compile("ui/app-window.slint").expect("Failed to compile app UI");
}
```

`ui/app-window.slint`:

```slint
import { SwagTheme, SwagButton, SwagInput, SwagMaskedInput, SwagKeyCodeInput } from "@swagui";

export component AppWindow inherits Window {
    title: "SwagUI";
    preferred-width: 480px;
    preferred-height: 420px;
    background: SwagTheme.background;
    default-font-family: SwagTheme.font-family;
    default-font-size: SwagTheme.font-size;
    private property <string> project;

    VerticalLayout {
        padding: 28px;
        spacing: 16px;
        alignment: start;
        name := SwagInput { label: "Project name"; placeholder: "Untitled"; }
        SwagMaskedInput { label: "Phone"; mask: "XXX-XXX-XXX"; }
        SwagKeyCodeInput { count: 3; mode: number; }
        SwagButton {
            text: "Create project";
            kind: blue;
            clicked => { root.project = name.text; }
        }
        Text { text: root.project; color: SwagTheme.foreground; }
    }
}
```

`src/main.rs`:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    AppWindow::new()?.run()
}
```

Run with `cargo run --release`.

Import components and icons from `@swagui`. Group SwagUI imports in one statement per Slint file.
