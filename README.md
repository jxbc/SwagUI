# SwagUI - Slint (Rust) UI Components

A Slint and Rust UI kit with a dark theme, the Onest typeface, 160 MynaUI icons, and an interactive component gallery.

![SwagUI component gallery](docs/screenshots/swag-ui.png)

## Easy to use

Import your components, set their properties, and connect an action.

```slint
import { SwagButton, SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component ProjectForm inherits VerticalLayout {
    callback submitted(string);
    spacing: 16px;

    name := SwagInput {
        label: "Project name";
        placeholder: "Untitled";
    }

    SwagButton {
        text: "Create project";
        icon: MynaIcons.plus;
        kind: blue;
        clicked => { root.submitted(name.text); }
    }
}
```

[Get started](#using-swagui-in-your-project)

## What's included

| Components | Features |
| --- | --- |
| [Buttons](#buttons) | Eight styles, regular and small sizes, custom corner radius, icon buttons |
| [Inputs](#text-input) | Text, textarea, password reveal, dynamic search, key codes, phone masks |
| [Selection](#select) | Select, multi-select, checkboxes, radio groups |
| [Files](#file-picker) | Native file selection, drag and drop, single or multiple files |
| [Modals](#modals) | Regular and compact layouts, confirmation and danger actions |
| [Alerts](#alerts) | Neutral, info, success, warning, danger, dismissible notifications |
| [Code](#code) | Syntax highlighting, text selection, scrolling, one-click copying |
| [MynaUI icons](#mynaui-icons) | 160 icons with a searchable gallery |

## Contents

- [Easy to use](#easy-to-use)
- [What's included](#whats-included)
- [Running and building](#running-and-building)
- [Project structure](#project-structure)
- [Using SwagUI in your project](#using-swagui-in-your-project)
- [Buttons](#buttons)
- [Customizing buttons](#customizing-buttons)
- [Tabs](#tabs)
- [Text input](#text-input)
- [Password input](#password-input)
- [Select](#select)
- [Multi-select](#multi-select)
- [Checkboxes](#checkboxes)
- [Radio buttons](#radio-buttons)
- [File picker](#file-picker)
- [Drag and drop](#drag-and-drop)
- [Setting up file selection](#setting-up-file-selection)
- [Textarea](#textarea)
- [Dynamic search](#dynamic-search)
- [Key-code-input](#key-code-input)
- [Masked input](#masked-input)
- [Setting up InputLogic](#setting-up-inputlogic)
- [Modals](#modals)
- [Alerts](#alerts)
- [Code](#code)
- [MynaUI icons](#mynaui-icons)
- [Theme and sizing](#theme-and-sizing)
- [Connecting Slint and Rust](#connecting-slint-and-rust)
- [Scrolling and overlays](#scrolling-and-overlays)
- [Checks](#checks)
- [Resources and licenses](#resources-and-licenses)

## Running and building

Requirements:

- Rust 1.95 or later and Cargo.
- On Windows with MSVC: Visual Studio Build Tools with C++ tools and the Windows SDK.
- Platform dependencies listed in the [Slint setup guide](https://docs.slint.dev/latest/docs/slint/guide/getting-started/).

```sh
cargo run --locked
```

Build a release:

```sh
cargo build --release --locked
```

On Windows, the executable is `target/release/swag-ui.exe`. Add `--offline` to build using cached dependencies.

## Project structure

```text
SwagUI/
  assets/
    fonts/
      Onest.ttf
      OFL.txt
    icons/
      solid/
      LICENSE
      ...svg
  src/
    main.rs
  ui/
    app-window.slint
    icons.slint
    swag.slint
  .gitignore
  build.rs
  Cargo.lock
  Cargo.toml
  README.md
```

| File | Purpose |
| --- | --- |
| `ui/swag.slint` | Shared theme, components, `InputLogic`, and `CodeLogic` |
| `ui/icons.slint` | Named `MynaIcons` images and the `MynaIcons.all` model |
| `ui/app-window.slint` | Component gallery and usage examples |
| `src/main.rs` | Application entry point, input handlers, syntax highlighting, search, and tests |
| `build.rs` | Slint build configuration |
| `Cargo.lock` | Dependency lockfile |

## Using SwagUI in your project

1. Copy `ui/swag.slint`, `ui/icons.slint`, and the `assets` directory. Keep `ui` and `assets` next to each other.
2. Add the dependencies from `Cargo.toml` and the build configuration from `build.rs`.
3. Create your window and import the components you need.
4. For `SwagKeyCodeInput`, `SwagMaskedInput`, and `SwagMultiSelect`, also [set up InputLogic](#setting-up-inputlogic).
5. For `SwagFileButton` and `SwagDropZone`, [set up file selection](#setting-up-file-selection).

Dependencies:

```toml
[dependencies]
slint = { version = "=1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg", "accessibility", "compat-1-18"] }

[build-dependencies]
slint-build = "=1.19.1"
```

`build.rs`:

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/app-window.slint", config)
        .expect("Failed to compile Slint UI");
}
```

Minimal `ui/app-window.slint`:

```slint
import { SwagTheme, SwagButton, SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component AppWindow inherits Window {
    title: "My app";
    preferred-width: 480px;
    preferred-height: 240px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    default-font-size: SwagTheme.font-size;

    VerticalLayout {
        padding: 28px;
        spacing: 20px;
        alignment: start;

        SwagInput {
            label: "Project name";
            placeholder: "Untitled";
        }

        SwagButton {
            text: "Create project";
            icon: MynaIcons.plus;
            kind: blue;
        }
    }
}
```

Minimal `src/main.rs` for this window:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    AppWindow::new()?.run()
}
```

Slint import paths in these examples assume the files are inside `ui`. Adjust the paths if you use a different directory.
Examples that inherit `VerticalLayout` or `HorizontalLayout` are reusable child components. Import them into your `Window`. Use a root component that inherits `Window` to launch a standalone application, as shown above.

## Buttons

`SwagButton` supports text, an icon, or an icon on its own.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `text` | `string` | `""` | Label and accessible name |
| `icon` | `image` | Empty image | Icon before the label |
| `kind` | `ButtonKind` | `solid` | Visual style |
| `size` | `ButtonSize` | `regular` | `regular` or `small` |
| `enabled` | `bool` | `true` | Whether the button can be activated |
| `compact` | `bool` | `false` | Show only the icon |
| `stretch` | `bool` | `false` | Allow any size or style to fill its layout column |
| `font-family` | `string` | `"Onest"` | Label font |
| `font-size` | `length` | `15px`, small `14px` | Label size |
| `foreground` | `color` | From kind and enabled state | Label and icon color |
| `icon-size` | `length` | From size and compact mode | Icon size |
| `icon-spacing` | `length` | `9px`, small `6px` | Gap between icon and label |
| `horizontal-padding` | `length` | From size and kind | Left and right padding |
| `border-radius` | `length` | Half the height, `10px` for ghost | Corner radius |
| `has-focus` | `bool`, output | — | Whether the button has focus |
| `pressed` | `bool`, output | — | Whether it is pressed with a pointer or keyboard |

Event: `clicked()`.

Use `focus-from-keyboard()` to focus the button with a visible keyboard focus ring. Use `focus()` to focus it without the ring.

| `ButtonKind` | Appearance |
| --- | --- |
| `solid` | Light fill with dark text |
| `soft` | Light gray fill |
| `muted` | Muted gray fill |
| `glass` | Translucent gradient |
| `success` | Green fill with a gradient border |
| `danger` | Red fill with a gradient border |
| `blue` | Blue `#2563eb` fill with a gradient border |
| `ghost` | Transparent background with a smooth hover fill |

```slint
import { SwagButton } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component ButtonExamples inherits HorizontalLayout {
    spacing: 12px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: success;
    }

    SwagButton {
        text: "Delete";
        kind: danger;
    }

    SwagButton {
        text: "Like";
        icon: MynaIcons.heart;
        compact: true;
        size: small;
        kind: muted;
    }

    SwagButton {
        text: "Close";
        icon: MynaIcons.x;
        compact: true;
        kind: ghost;
    }
}
```

The default height is 48 px. Use `size: small;` for 36 px buttons with 14 px horizontal padding and content-based width. Icon-only small buttons are 36 × 36 px. Icons are 19 px alongside text and 22 px in `compact` mode, or 17 px and 20 px with `small`. `ghost` uses 6 px padding, or 4 px with `small`. Set `text` on icon-only buttons to provide an accessible name.

Use `border-radius: 12px;` for less rounded buttons. Both sizes support every `kind`.

Enter and Space activate the button. Pointer clicks do not display the keyboard focus ring.

### Customizing buttons

All button variants, including icon buttons and `SwagFileButton`, can be customized on top of their existing style. Set `stretch: true;` to fill a grid cell or layout column, including small and ghost buttons.

Override `width`, `height`, `min-width`, `max-width`, `border-radius`, `background`, and `border-color`, or use the font, padding, and icon properties above.

```slint
import { SwagButton } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component CustomButtonExample inherits VerticalLayout {
    SwagButton {
        text: "Save changes";
        icon: MynaIcons.check;
        kind: blue;
        size: small;
        stretch: true;
        height: 56px;
        font-size: 18px;
        icon-size: 24px;
        icon-spacing: 12px;
        horizontal-padding: 28px;
        border-radius: 12px;
        background: #4361ee;
        foreground: #ffffff;
    }
}
```

## Tabs

`SwagTabs` selects a value. Your application provides the content for each tab.

| Property | Type | Default |
| --- | --- | --- |
| `tabs` | `[string]` | `["Overview", "Activity", "Settings"]` |
| `current-index` | `int`, read/write | `0` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |

Event: `selected(index: int)`. Indices start at zero. Setting `current-index` programmatically changes the selection without emitting a user selection event.

```slint
import { SwagTheme, SwagTabs } from "swag.slint";

export component TabExample inherits VerticalLayout {
    spacing: 16px;

    navigation := SwagTabs {
        tabs: ["Overview", "Activity", "Settings"];
        animated: true;
    }

    Text {
        text: navigation.tabs[navigation.current-index];
        color: SwagTheme.foreground;
    }
}
```

Tabs have equal widths, and the indicator follows size changes. Left and Right switch tabs; Home and End select the first and last tab.

## Text input

`SwagInput` is the base text field. Set `text` to update it programmatically; handle `edited` for user input.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Label above the field |
| `placeholder` | `string` | `""` | Text shown when empty |
| `text` | `string`, read/write | `""` | Current content |
| `enabled` | `bool` | `true` | Whether the field is enabled |
| `read-only` | `bool` | `false` | Prevent editing |
| `type` | `InputType` | `text` | `text`, `password`, `number`, `decimal`, or `search` |
| `with-eye-hide` | `bool` | `false` | Show a reveal button for passwords |
| `error` | `string` | `""` | Error message and red border |
| `icon` | `image` | Empty image | Leading icon |
| `multiline` | `bool` | `false` | Enable multiple lines |
| `field-height` | `length` | 48 px, or 144 px for multiline | Input area height |
| `horizontal-padding` | `length` | `17px` | Horizontal padding |
| `text-alignment` | `TextHorizontalAlignment` | `left` | Horizontal text alignment |
| `suggestions` | `[string]` | `[]` | Filtered search suggestions |

Output properties:

| Property | Type | Value |
| --- | --- | --- |
| `has-focus` | `bool` | Whether the field has focus |
| `cursor-offset` | `int` | Cursor position as a UTF-8 byte offset |
| `suggestion-index` | `int` | Selected suggestion; `-1` means no selection |
| `show-suggestions` | `bool` | Whether suggestions should be shown |
| `suggestions-x` | `length` | Field X position in window coordinates |
| `suggestions-y` | `length` | Position below the field with an 8 px gap |
| `suggestions-width` | `length` | Field width |

Events and methods:

| API | Purpose |
| --- | --- |
| `edited(text: string)` | User changed the text |
| `accepted(text: string)` | Enter pressed in a single-line field |
| `key-pressed(event: KeyEvent) -> EventResult` | Custom key handling; return `accept` to stop default handling |
| `suggestion-selected(text: string)` | A suggestion was selected |
| `select-all()` | Select all text |
| `set-selection(anchor: int, cursor: int)` | Set the selection using UTF-8 byte offsets |
| `dismiss-suggestions()` | Close suggestions |
| `select-suggestion(index: int)` | Apply a suggestion and emit its selection event |

```slint
import { SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component InputExamples inherits VerticalLayout {
    spacing: 20px;

    SwagInput {
        label: "Search";
        placeholder: "Search anything";
        icon: MynaIcons.search;
    }

    SwagInput {
        label: "Project name";
        text: "SwagUI";
    }

    SwagInput {
        label: "Email";
        text: "hello@";
        error: "Enter a valid email";
    }
}
```

Set `error` from your application's validation logic. The base input does not validate email addresses or other formats.

## Password input

Use `type: password;` to mask the value. Add `with-eye-hide: true;` for a show/hide icon. Read the original value from `text`.

```slint
import { SwagInput } from "swag.slint";

export component PasswordExample inherits VerticalLayout {
    SwagInput {
        label: "Password";
        placeholder: "Enter password";
        type: password;
        with-eye-hide: true;
    }
}
```

## Select

`SwagSelect` opens a scrollable dropdown above the page content.

| Property | Type | Default |
| --- | --- | --- |
| `label` | `string` | `""` |
| `placeholder` | `string` | `"Select an option"` |
| `options` | `[string]` | `[]` |
| `current-index` | `int`, read/write | `-1` |
| `value` | `string`, output | Selected option or `""` |
| `enabled` | `bool` | `true` |
| `error` | `string` | `""` |
| `open` | `bool`, output | `false` |
| `has-focus` | `bool`, output | `false` |

Event: `selected(index: int)`. Methods: `show()`, `close()`, `choose(index: int)`.

```slint
import { SwagSelect } from "swag.slint";

export component SelectExample inherits VerticalLayout {
    out property <string> role: role-select.value;

    role-select := SwagSelect {
        label: "Role";
        options: ["Designer", "Developer", "Product manager"];
        current-index: 1;
    }
}
```

Enter, Space, or an arrow key opens the dropdown. Arrows, Home, and End move through options; Enter or Space selects. Escape or a click outside closes it.

## Multi-select

`SwagMultiSelect` uses the same dropdown and keeps it open while options are toggled. [Set up InputLogic](#setting-up-inputlogic) before using it.

| Property | Type | Default |
| --- | --- | --- |
| `selected-indices` | `[int]`, read/write | `[]` |
| `values` | `[string]`, output | Selected options |
| `placeholder` | `string` | `"Select options"` |

The `label`, `options`, `enabled`, `error`, `open`, and `has-focus` properties match `SwagSelect`. Handle `selection-changed(indices: [int])` for the updated selection. Use `choose(index)` to toggle an option.

```slint
import { SwagMultiSelect } from "swag.slint";
export { InputLogic, CodeInputMode, CodeEdit, MaskEdit } from "swag.slint";

export component MultiSelectExample inherits VerticalLayout {
    out property <[string]> technologies: technologies-select.values;

    technologies-select := SwagMultiSelect {
        label: "Technologies";
        options: ["Rust", "Slint", "TypeScript", "Python"];
        selected-indices: [0, 1];
    }
}
```

Set `selected-indices: [];` to start with no selection. Assign an empty model at runtime to clear the selection.

## Checkboxes

`SwagCheckBox` toggles a boolean value.

| Property | Type | Default |
| --- | --- | --- |
| `text` | `string` | `""` |
| `checked` | `bool`, read/write | `false` |
| `enabled` | `bool` | `true` |
| `has-focus` | `bool`, output | `false` |

Event: `toggled(checked: bool)`. Method: `activate()`. Space and Enter toggle the focused checkbox.

```slint
import { SwagCheckBox } from "swag.slint";

export component CheckboxExample inherits VerticalLayout {
    in-out property <bool> remember-me: true;

    SwagCheckBox {
        text: "Remember me";
        checked <=> root.remember-me;
    }
}
```

## Radio buttons

`SwagRadioGroup` keeps one option selected.

| Property | Type | Default |
| --- | --- | --- |
| `options` | `[string]` | `[]` |
| `current-index` | `int`, read/write | `0` |
| `value` | `string`, output | Selected option or `""` |
| `enabled` | `bool` | `true` |

Event: `selected(index: int)`. Arrows, Home, and End change the selection. Set `current-index: -1;` to start without a selection.

```slint
import { SwagRadioGroup } from "swag.slint";

export component RadioExample inherits VerticalLayout {
    out property <string> plan: plan-select.value;

    plan-select := SwagRadioGroup {
        options: ["Personal", "Team", "Enterprise"];
        current-index: 1;
    }
}
```

For a custom layout, use `SwagRadioButton` with `text`, `checked`, and `enabled`. Its `toggled(true)` event requests selection; update your shared selection state in the handler.

## File picker

`SwagFileButton` opens the system file picker. It supports every `SwagButton` style and customization property.

| Property | Type | Default |
| --- | --- | --- |
| `multiple` | `bool` | `false` |
| `files` | `[string]`, read/write | `[]` |

`files-selected(paths: [string])` returns the selected paths. `browse()` opens the picker; `clear()` clears the selection. Cancel keeps the previous selection.

## Drag and drop

`SwagDropZone` accepts dragged files and opens the file picker when clicked or activated with Enter or Space.

| Property | Type | Default |
| --- | --- | --- |
| `files` | `[string]`, read/write | `[]` |
| `multiple` | `bool` | `true` |
| `enabled` | `bool` | `true` |
| `has-drag` | `bool`, output | `false` |
| `height` | `length` | `164px` |

Event: `files-selected(paths: [string])`. Methods: `browse()`, `clear()`, `receive(paths: [string])`. With `multiple: false;`, only the first dropped file is selected.

```slint
import { SwagTheme, SwagFileButton, SwagDropZone } from "swag.slint";
export { FileLogic } from "swag.slint";

export component FileExample inherits Window {
    preferred-width: 640px;
    preferred-height: 340px;
    background: SwagTheme.background;
    callback files-picked([string]);

    VerticalLayout {
        padding: 24px;
        spacing: 16px;
        alignment: start;

        SwagFileButton {
            multiple: true;
            size: small;
            files-selected(paths) => { root.files-picked(paths); }
        }
        SwagDropZone {
            files-selected(paths) => { root.files-picked(paths); }
        }
    }
}
```

## Setting up file selection

Add these dependencies for the file controls:

```toml
[dependencies]
slint = { version = "=1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg", "accessibility", "raw-window-handle-06", "unstable-winit-030", "compat-1-18"] }
rfd = "=0.17.2"

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "=0.61.2", features = ["Win32_Foundation", "Win32_UI_WindowsAndMessaging"] }
```

Export `FileLogic` from your root `.slint` file, as above. Copy `file_model()`, `file_label()`, `file_drag_position()`, `initialize_file_drop()`, and `initialize_file_logic()` from `src/main.rs`. Replace `AppWindow` in the initializers with your root component name.

```rust
use slint::Model;

let window = FileExample::new()?;
initialize_file_logic(&window);
window.run()
```

The gallery already initializes file selection. Components return paths; handle `files-selected` to read or process the files in your application.

## Textarea

`SwagTextArea` inherits `SwagInput` with `multiline: true`. It wraps text, scrolls internally, and keeps the cursor in view while typing.

Use the same `label`, `text`, `placeholder`, `error`, `enabled`, and `read-only` properties. Set `field-height` to change its height. Handle `edited(text: string)` for changes; Enter inserts a line break.

```slint
import { SwagTextArea } from "swag.slint";

export component TextareaExample inherits VerticalLayout {
    SwagTextArea {
        label: "Message";
        placeholder: "Write a message";
        field-height: 180px;
    }
}
```

## Dynamic search

Combine `SwagInput` with `SwagSearchPopup`. Filter your data and pass the results through `suggestions`.

`SwagSearchPopup` properties:

| Property | Type | Purpose |
| --- | --- | --- |
| `open` | `bool` | Show the list |
| `suggestions` | `[string]` | All matching results |
| `current-index` | `int` | Selected row; defaults to `-1` |
| `anchor-x` | `length` | `input.suggestions-x` |
| `anchor-y` | `length` | `input.suggestions-y` |
| `anchor-width` | `length` | `input.suggestions-width` |

Event: `selected(index: int)`. Forward it to `input.select-suggestion(index)`.

```slint
import { SwagTheme, SwagInput, SwagSearchPopup } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component SearchExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    in property <[string]> matches;
    callback query-changed(string);

    VerticalLayout {
        padding: 28px;
        alignment: start;

        search := SwagInput {
            label: "Dynamic search";
            placeholder: "Search components";
            icon: MynaIcons.search;
            suggestions: root.matches;
            edited(query) => { root.query-changed(query); }
        }
    }

    SwagSearchPopup {
        open: search.show-suggestions;
        suggestions: root.matches;
        current-index: search.suggestion-index;
        anchor-x: search.suggestions-x;
        anchor-y: search.suggestions-y;
        anchor-width: search.suggestions-width;
        selected(index) => { search.select-suggestion(index); }
    }
}
```

Place `SwagSearchPopup` directly inside the window, after the main content and outside `ScrollView` or other layouts. It overlays the page without moving the grid. Up to five rows are visible at once; additional results scroll within the list. If there is not enough space below the field, the list opens above it.

The list fades and slides in and out. Up and Down change the selection and keep it visible, Enter selects, and Escape closes the list. Selecting a result updates `text` and emits `suggestion-selected`. Clearing the query or moving focus away closes suggestions.

In Rust, handle `on_query_changed` and pass a string model to `set_matches`. See `search_suggestions()` and `main()` in `src/main.rs` for a case-insensitive filtering example.

## Key-code-input

`SwagKeyCodeInput` creates separate input cells and collects their values.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Group label |
| `count` | `int` | `3` | Number of cells |
| `mode` | `CodeInputMode` | `number` | Allowed characters |
| `enabled` | `bool` | `true` | Whether the group is enabled |
| `value` | `string`, output | `""` | Combined cell values |
| `cells` | `[string]`, output | — | Individual values, including empty cells |
| `complete` | `bool`, output | `false` | Whether every cell is filled |

| Mode | Allowed characters |
| --- | --- |
| `CodeInputMode.number` | Digits 0–9 |
| `CodeInputMode.text` | Letters, including Cyrillic |
| `CodeInputMode.key` | Any printable characters, including spaces |

Events:

- `edited(value: string)` — the combined value changed.
- `completed(value: string)` — the value changed and every cell is filled.

```slint
import { SwagKeyCodeInput, CodeInputMode } from "swag.slint";

export { InputLogic, CodeInputMode, CodeEdit, MaskEdit } from "swag.slint";

export component CodeExample inherits VerticalLayout {
    out property <string> code: code-input.value;
    out property <bool> code-complete: code-input.complete;
    callback code-ready(string);

    code-input := SwagKeyCodeInput {
        label: "Key code";
        count: 3;
        mode: CodeInputMode.number;
        completed(value) => { root.code-ready(value); }
    }
}
```

[Set up InputLogic](#setting-up-inputlogic) to enable filtering and value collection.

Typing advances to the next cell. Pasting distributes allowed characters from the current cell onward and discards overflow. Backspace in an empty cell clears the previous cell and moves focus back. Left and Right move between cells.

There is no fixed limit on `count`; long groups scroll horizontally. Changing the mode filters existing values, and reducing `count` trims the group. With zero cells, `complete` remains `false`.

`value` does not preserve empty cell positions: `["1", "", "3"]` produces `"13"`. Use `cells` and `complete` when positions matter. Each cell holds one Unicode code point; a combined emoji may span multiple cells.

## Masked input

`SwagMaskedInput` inherits `SwagInput` and keeps raw digits separate from formatted text.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `mask` | `string` | `"XXX-XXX-XXX"` | Each `X` is a digit position |
| `value` | `string`, read/write | `""` | Raw digits without separators |
| `text` | `string` | — | Formatted display value |
| `complete` | `bool`, output | `false` | Whether every `X` is filled |
| `placeholder` | `string` | The mask | Text shown when empty |

The base input's `label`, `enabled`, `read-only`, `error`, `icon`, and sizing properties are also available.

| Event | Purpose |
| --- | --- |
| `value-edited(value: string)` | User changed the raw digits |
| `completed(value: string)` | The value changed and the mask is complete |

```slint
import { SwagMaskedInput } from "swag.slint";

export { InputLogic, CodeInputMode, CodeEdit, MaskEdit } from "swag.slint";

export component MaskExample inherits VerticalLayout {
    in-out property <string> phone;
    out property <bool> phone-complete: phone-input.complete;

    phone-input := SwagMaskedInput {
        label: "Phone number";
        mask: "XXX XXX XXXX";
        value <=> root.phone;
    }
}
```

[Set up InputLogic](#setting-up-inputlogic). Use `value` for programmatic updates and submitted data, and `value-edited` for user changes. Do not replace the inherited `edited` or `key-pressed` handlers; the mask uses them.

| Mask | Display | `value` |
| --- | --- | --- |
| `XXX-XXX-XXX` | `123-456-789` | `123456789` |
| `XXX XXX XXX` | `123 456 789` | `123456789` |
| `(XXX) XXX-XXXX` | `(123) 456-7890` | `1234567890` |

The number of `X` characters sets the maximum length. Invalid characters and excess digits are discarded. Separators appear as the value fills in; Backspace and Delete work across separators.

Use `X` and nonnumeric separators. Fixed country-code digits in the mask are not supported; keep such prefixes separately. `complete` checks filled positions, not whether a phone number exists. An empty mask produces an empty value and `complete: false`.

## Setting up InputLogic

The gallery already initializes `InputLogic`. When using code inputs, masked inputs, or multi-selects in another application:

1. Export the types from your root `.slint` file, as shown in the examples above.
2. Copy `code_character_allowed()`, `edit_code()`, `edit_mask()`, `toggle_selection()`, and `initialize_input_logic()` from `src/main.rs`.
3. Replace `AppWindow` in the `initialize_input_logic()` signature with your generated root component's name.
4. Initialize the handlers after creating the window and before calling `run()`.

```rust
use slint::Model;

let window = AppWindow::new()?;
initialize_input_logic(&window);
window.run()
```

## Modals

`SwagModal` displays a dialog with a title, an optional message, and actions over a dimmed backdrop.

| Property | Type | Default |
| --- | --- | --- |
| `open` | `bool`, read/write | `false` |
| `size` | `ButtonSize` | `regular` |
| `title` | `string` | `""` |
| `message` | `string` | `""` |
| `confirm-text` | `string` | `"Continue"` |
| `cancel-text` | `string` | `"Cancel"` |
| `confirm-icon` | `image` | Empty image |
| `cancel-icon` | `image` | Empty image |
| `confirm-kind` | `ButtonKind` | `solid` |
| `dismiss-on-backdrop` | `bool` | `true` |

- `confirmed()` — the user confirmed the action.
- `closed()` — the modal closed for any reason.
- `close()` — close the modal programmatically.

```slint
import { SwagTheme, SwagButton, SwagModal } from "swag.slint";

export component ModalExample inherits Window {
    preferred-width: 640px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    callback delete-requested;

    VerticalLayout {
        padding: 28px;
        alignment: start;

        opener := SwagButton {
            text: "Delete project";
            kind: danger;
            clicked => { confirmation.open = true; }
        }
    }

    confirmation := SwagModal {
        title: "Delete project?";
        message: "This action cannot be undone.";
        confirm-text: "Delete";
        cancel-text: "Cancel";
        confirm-kind: danger;
        confirmed => { root.delete-requested(); }
        closed => { opener.focus(); }
    }
}
```

Place the modal after the main window content, outside scrolling containers and layouts. If using search suggestions, place the modal after `SwagSearchPopup` so it appears above it.

Use `size: regular;` for 48 px buttons, 28 px padding, and 24 px spacing. Use `size: small;` for 36 px buttons, 20 px padding, and 18 px spacing. Set `confirm-icon` and `cancel-icon` to add action icons.

Set `cancel-text: ""` to hide Cancel. The close icon uses `ghost` styling and follows the modal size. Escape closes the modal; Tab and Shift+Tab cycle through its buttons. Set `dismiss-on-backdrop: false` to prevent backdrop clicks from closing it; Escape and the close icon remain available.

Use `closed` to restore focus to the opener, as shown above.

## Alerts

`SwagAlert` displays an inline notification.

| Property | Type | Default |
| --- | --- | --- |
| `title` | `string` | `""` |
| `message` | `string` | `""` |
| `kind` | `AlertKind` | `neutral` |
| `icon` | `image` | Matches `kind` |
| `dismissible` | `bool` | `false` |

Kinds: `neutral`, `info`, `success`, `warning`, `danger`.

Handle `dismissed()` to remove a dismissible alert.

```slint
import { SwagAlert } from "swag.slint";

export component AlertExamples inherits VerticalLayout {
    in-out property <bool> show-update: true;
    spacing: 12px;

    SwagAlert {
        title: "Changes saved";
        kind: success;
    }

    if root.show-update: SwagAlert {
        title: "Update available";
        message: "Version 2.0 is ready to install.";
        kind: info;
        dismissible: true;
        dismissed => { root.show-update = false; }
    }
}
```

## Code

`SwagCode` displays selectable code with horizontal and vertical scrolling and a copy button.

| Property | Type | Default |
| --- | --- | --- |
| `code` | `string` | `""` |
| `language` | `string` | `"text"` |
| `title` | `string` | `""`, uses `language` |
| `viewport-height` | `length` | `220px` |
| `show-copy` | `bool` | `true` |

Use `copy()` to copy the entire snippet. `copied()` fires after copying.

```slint
import { SwagTheme, SwagCode } from "swag.slint";
export { CodeLogic } from "swag.slint";

export component CodeExample inherits Window {
    preferred-width: 640px;
    preferred-height: 360px;
    background: SwagTheme.background;

    VerticalLayout {
        padding: 24px;
        alignment: start;

        SwagCode {
            title: "main.rs";
            language: "rust";
            viewport-height: 200px;
            code: "fn main() {\n    println!(\"Hello, SwagUI!\");\n}";
        }
    }
}
```

For syntax highlighting, copy `code_language()`, `code_tokens()`, `highlight_code()`, and `initialize_code_logic()` from `src/main.rs`. Replace `AppWindow` in the initializer with your root component name, then initialize it before `run()`:

```rust
let window = CodeExample::new()?;
initialize_code_logic(&window);
window.run()
```

Set `language` to one of these values:

| Language | Values |
| --- | --- |
| Rust | `rust`, `rs` |
| Slint | `slint` |
| JSON | `json` |
| CSS | `css` |
| HTML | `html`, `htm` |
| JavaScript | `javascript`, `js` |
| TypeScript | `typescript`, `ts` |
| JSX and TSX | `jsx`, `tsx` |
| C++ | `cpp`, `c++`, `cxx` |
| Go | `go`, `golang` |

HTML `<style>` and `<script>` blocks use CSS and JavaScript highlighting. JSX and TSX support tags, attributes, and embedded expressions.

Language names are case-insensitive. Other values display plain code. Without initialization, code remains selectable and copyable without highlighting.

## MynaUI icons

The kit includes 160 SVG icons: 128 outline and 32 solid. Find their names in `ui/icons.slint` and the files in `assets/icons` and `assets/icons/solid`.

```slint
import { SwagButton, SwagInput } from "swag.slint";
import { MynaIcons } from "icons.slint";

export component IconExamples inherits HorizontalLayout {
    spacing: 16px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: blue;
    }

    SwagButton {
        text: "Home";
        icon: MynaIcons.home-solid;
        compact: true;
        kind: muted;
    }

    SwagInput {
        placeholder: "Search";
        icon: MynaIcons.search;
    }

    Image {
        source: MynaIcons.heart;
        width: 24px;
        height: 24px;
        colorize: #ffffff;
    }
}
```

| API | Purpose |
| --- | --- |
| `MynaIcons.home` | Outline icon |
| `MynaIcons.home-solid` | Solid variant |
| `MynaIcons.arrow-right` | Hyphenated names are preserved |
| `MynaIcons.all` | `[MynaIcon]` model containing all included icons |
| `MynaIcon.name` | Icon name |
| `MynaIcon.source` | Image for `Image.source` or an `icon` property |

For a standalone `Image`, set `width`, `height`, and `colorize`. Buttons and inputs apply their own icon sizing and color.

Search icons by name at the bottom of the gallery. Select an icon to see `icon: MynaIcons.<name>;`. See `main()` and `filter_icons()` for a Rust example using `MynaIcons.all`.

To add another MynaUI icon:

1. Place the SVG in `assets/icons`, or in `assets/icons/solid` for a solid variant.
2. Add an image property to `MynaIcons`, following the existing entries.
3. Add `{ name, source }` to `MynaIcons.all` to include it in the gallery.

Source: [MynaUI Icons, commit db4c1b9](https://github.com/praveenjuge/mynaui-icons/tree/db4c1b94f9d76adb835bc1ca4626c94fa5d41ad7).

## Theme and sizing

Edit `SwagTheme` in `ui/swag.slint` to customize the shared theme.

| Token | Value |
| --- | --- |
| `background` | `#050505` |
| `surface` | `#141414` |
| `raised` | `#292727` |
| `border` | `#343232` |
| `hover` | `#ffffff16` |
| `input-hover-border` | `#5c5555` |
| `input-focus-border` | `#817979` |
| `foreground` | `#f7f7f7` |
| `secondary` | `#a6a3a3` |
| `placeholder` | `#858181` |
| `focus` | `#c8c4c4` |
| `danger` | `#ed8989` |
| `control-height` | `48px` |
| `font-size` | `15px` |
| `motion` | `160ms` |

Set `default-font-family: "Onest"` on your root window. Set a color such as `SwagTheme.foreground` for your application's text.

Input fields use a 16 px radius, modals use 24 px, and standard buttons and tabs use half their height. Customize fields with `field-height`, `horizontal-padding`, and `text-alignment`.

## Connecting Slint and Rust

Use root component properties for data and callbacks for actions. Use `<=>` for two-way bindings.

```slint
import { SwagTheme, SwagInput, SwagButton } from "swag.slint";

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

Pass `model` to the generated setter, such as `set_matches(model)`. Use `as_weak()` and `upgrade()` to access the window from a stored callback, as shown in `src/main.rs`.

## Scrolling and overlays

To make your content scroll:

- Place the main content in one vertical layout inside `ScrollView`.
- Set `content-height` to at least the content's minimum height.
- Disable page-level horizontal scrolling when it is not needed.
- Place search suggestions and modals directly in the window, outside the scrolling content.

Example:

```slint
import { ScrollView } from "std-widgets.slint";
import { SwagTheme } from "swag.slint";

export component ScrollExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";

    ScrollView {
        horizontal-scrollbar-policy: always-off;
        vertical-scrollbar-policy: as-needed;
        content-width: self.visible-width;
        content-height: max(self.visible-height, content.min-height);

        content := VerticalLayout {
            padding: 28px;
            spacing: 16px;
            alignment: start;

            for index in 20: Text {
                text: "Item " + (index + 1);
                color: SwagTheme.foreground;
            }
        }
    }
}
```

## Checks

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
```

## Resources and licenses

| Resource | License / source |
| --- | --- |
| Onest | SIL Open Font License 1.1, see `assets/fonts/OFL.txt` |
| MynaUI Icons | MIT, see `assets/icons/LICENSE` |
| Slint | [Slint licensing](https://slint.dev/license) |
