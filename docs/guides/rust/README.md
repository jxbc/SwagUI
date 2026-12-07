# Connecting Slint and Rust

[SwagUI](../../../README.md)


Use root component properties for data and callbacks for actions. Use `<=>` for two-way bindings.

```slint
import { SwagTheme, SwagInput, SwagButton } from "@swagui";

export component BridgeExample inherits Window {
    preferred-width: 480px;
    preferred-height: 260px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    in-out property <string> project-name;
    callback save-project(string);

    VerticalLayout {
        padding: 28px;
        spacing: 20px;
        alignment: start;

        SwagInput {
            label: "Project name";
            text <=> root.project-name;
        }

        SwagButton {
            text: "Save";
            kind: blue;
            clicked => { root.save-project(root.project-name); }
        }
    }
}
```

Rust for this root component:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let window = BridgeExample::new()?;
    window.set_project_name("My project".into());
    window.on_save_project(|name| {
        println!("Save: {name}");
    });
    window.run()
}
```

| Slint | Rust |
| --- | --- |
| `project-name` | `get_project_name()` / `set_project_name(...)` |
| `save-project(string)` | `on_save_project(...)` |
| `string` | `slint::SharedString` |
| `[string]` | `slint::ModelRc<slint::SharedString>` |
| `CodeInputMode.number` | `CodeInputMode::Number` |

A string model for search results:

```rust
let matches: Vec<slint::SharedString> = ["Save", "Search", "Settings"]
    .into_iter()
    .map(slint::SharedString::from)
    .collect();
let model: slint::ModelRc<slint::SharedString> =
    std::rc::Rc::new(slint::VecModel::from(matches)).into();
```

Pass `model` to the generated setter, such as `set_matches(model)`. Use `as_weak()` and `upgrade()` to access the window from a stored callback, as shown in `examples/gallery/src/main.rs`.
