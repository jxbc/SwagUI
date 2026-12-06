# SwagUI - Slint (Rust) UI Components

A Slint and Rust UI kit with customizable themes, the Onest typeface, 2622 MynaUI icons, and an interactive component gallery.

![SwagUI component gallery](docs/screenshots/swui1.png)
![SwagUI component gallery](docs/screenshots/swui2.png)
![SwagUI component gallery](docs/screenshots/swui3.png)
![SwagUI component gallery](docs/screenshots/swui4.png)
![SwagUI component gallery](docs/screenshots/swui5.png)
![SwagUI component gallery](docs/screenshots/swui6.png)
![SwagUI component gallery](docs/screenshots/swui7.png)

## Easy to use

Import your components, set their properties, and connect an action.

```slint
import { SwagButton, SwagInput, MynaIcons } from "@swagui";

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
| [Buttons](#buttons) | Nine styles, regular and small sizes, flexible widths, custom corner radius, icon buttons |
| [Tabs](#tabs) | Standard, motion, and frosted Liquid tabs |
| [Navigation bar](#navigation-bar) | Floating island with icons, optional labels, and dynamic items |
| [Collapse](#collapse) | Expandable content with animated height |
| [Inputs](#text-input) | Text, rounded fields, textarea, password reveal, dynamic search, key codes, phone masks |
| [Selection](#select) | Select, multi-select, checkboxes, radio groups |
| [Switchers](#switchers) | HyperOS, Android, iOS, Swag, draggable Liquid, animated states and keyboard controls |
| [Files](#file-picker) | Native file selection, drag and drop, single or multiple files |
| [Modals](#modals) | Regular and compact layouts, confirmation and danger actions |
| [Alerts](#alerts) | Neutral, info, success, warning, danger, dismissible notifications |
| [Code](#code) | Syntax highlighting, text selection, scrolling, one-click copying |
| [Typography](#typography) | H1–H6, body text, captions, theme scaling |
| [Sliders and numbers](#sliders) | Standard and Liquid sliders, numeric stepper |
| [Loading](#progress-and-loading) | Linear and circular progress bars, spinner, button loading state |
| [Labels](#badges-and-chips) | Badges, selectable and removable chips, tooltips |
| [Menus and overlays](#menus) | Actions, context menus, popover, drawer, bottom sheet |
| [Data views](#lists) | Virtualized lists, sortable tables, TreeView |
| [Date and time](#date-and-time) | Calendar and time pickers |
| [Theme](#theme-configuration) | Runtime colors, accent, light/dark mode, typography, radii |
| [Rendering](#rendering) | Viewport loading, offscreen unloading and configurable preload distance |
| [Animations and events](#independent-animations-and-events) | Optional observers, custom motion, pointer tracking, selection and viewport events |
| [Jelly](#jelly) | Cursor glow, elastic surfaces, click waves and spring release |
| [Layouts](#aligned-layouts) | Centered action rows, shared grid tracks and centered cells |
| [Form data](#form-data) | Named control values collected in one snapshot |
| [MynaUI icons](#mynaui-icons) | 2622 icons with a searchable gallery |

## Contents

- [Easy to use](#easy-to-use)
- [What's included](#whats-included)
- [Running and building](#running-and-building)
- [Project structure](#project-structure)
- [Using SwagUI in your project](#using-swagui-in-your-project)
- [Buttons](#buttons)
- [Customizing buttons](#customizing-buttons)
- [Tabs](#tabs)
- [Liquid tabs](#liquid-tabs)
- [Navigation bar](#navigation-bar)
- [Collapse](#collapse)
- [Text input](#text-input)
- [Password input](#password-input)
- [Select](#select)
- [Multi-select](#multi-select)
- [Checkboxes](#checkboxes)
- [Radio buttons](#radio-buttons)
- [Switchers](#switchers)
- [File picker](#file-picker)
- [Drag and drop](#drag-and-drop)
- [File handling](#file-handling)
- [Textarea](#textarea)
- [Dynamic search](#dynamic-search)
- [Key-code-input](#key-code-input)
- [Masked input](#masked-input)
- [Modals](#modals)
- [Alerts](#alerts)
- [Code](#code)
- [Typography](#typography)
- [MynaUI icons](#mynaui-icons)
- [Theme and sizing](#theme-and-sizing)
- [Connecting Slint and Rust](#connecting-slint-and-rust)
- [Scrolling and overlays](#scrolling-and-overlays)
- [Sliders](#sliders)
- [Number input](#number-input)
- [Progress and loading](#progress-and-loading)
- [Tooltip](#tooltip)
- [Badges and chips](#badges-and-chips)
- [Menus](#menus)
- [Popover](#popover)
- [Drawer and bottom sheet](#drawer-and-bottom-sheet)
- [Lists](#lists)
- [Tables](#tables)
- [TreeView](#treeview)
- [Date and time](#date-and-time)
- [Theme configuration](#theme-configuration)
- [Jelly](#jelly)
- [Rendering](#rendering)
- [Independent animations and events](#independent-animations-and-events)
- [Aligned layouts](#aligned-layouts)
- [Form data](#form-data)
- [Checks](#checks)
- [Resources and licenses](#resources-and-licenses)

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

The complete starter is in [examples/quickstart](examples/quickstart). For a new project, create these four files.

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

## Buttons

`SwagButton` supports text, an icon, or an icon on its own.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `text` | `string` | `""` | Label and accessible name |
| `icon` | `image` | Empty image | Icon before the label |
| `kind` | `ButtonKind` | `solid` | Visual style |
| `size` | `ButtonSize` | `regular` | `regular` or `small` |
| `enabled` | `bool` | `true` | Whether the button can be activated |
| `loading` | `bool` | `false` | Show a spinner and block activation |
| `tooltip` | `string` | `""` | Hover tooltip |
| `freeze-show-on-move` | `bool` | `SwagTheme.freeze-show-on-move` | Hide the tooltip while the pointer moves |
| `compact` | `bool` | `false` | Show only the icon |
| `flexible` | `bool` | `false`, `true` for Jelly | Content width with horizontal padding and the regular control height |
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
| `jelly` | Translucent gray surface with cursor glow and elastic feedback |

```slint
import { SwagButton, MynaIcons } from "@swagui";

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

Set `flexible: true;` for content-based width without the regular 140 px preferred minimum or layout stretching. Text buttons keep the regular 48 px height and 22 px side padding, including `ghost`. Small flexible buttons use 36 px height and 14 px padding. Override `horizontal-padding` as needed; `stretch: true` takes precedence over the content width.

```slint
SwagButton { text: "Save"; flexible: true; }
SwagButton { text: "Save changes"; icon: MynaIcons.check; flexible: true; horizontal-padding: 24px; }
```

Use `border-radius: 12px;` for less rounded buttons. Both sizes support every `kind`.

Enter and Space activate the button. Pointer clicks do not display the keyboard focus ring.

### Customizing buttons

All button variants, including icon buttons and `SwagFileButton`, can be customized on top of their existing style. Set `stretch: true;` to fill a grid cell or layout column, including small and ghost buttons.

Override `width`, `height`, `min-width`, `max-width`, `border-radius`, `background`, and `border-color`, or use the font, padding, and icon properties above.

```slint
import { SwagButton, MynaIcons } from "@swagui";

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

### Jelly

```slint
import { SwagButton, SwagInput, SwagCheckBox, jelly-tabs, jelly-switcher } from "@swagui";

SwagButton { text: "Save"; kind: jelly; }
SwagButton { text: "Continue"; kind: jelly; jelly-color: #638eff35; jelly-blur: 8px; }
SwagInput { label: "Project name"; jelly: true; }
SwagCheckBox { text: "Remember me"; jelly: true; }
jelly-tabs { tabs: ["Overview", "Activity", "Settings"]; }
jelly-switcher { text: "Sync"; }
```

Jelly buttons use flexible width by default. Buttons, inputs and checkboxes share a deformed outline, a cursor-following glow and a short wave from the press position. Inputs retain native editing, selection, password reveal and validation states. The input style is also inherited by `SwagTextArea` and `SwagMaskedInput`.

Jelly tabs and switchers use the Liquid interaction logic. While held, the thumb or indicator has 10% opacity, localized background blur and a size slightly larger than its track. Dragging preserves the existing elastic contour and release rules. Releasing a stretched control adds a short overshoot to its track and thumb. The idle switcher appearance matches Liquid.

| Property | Components | Default |
| --- | --- | --- |
| `jelly-color` | Button, input, checkbox | `SwagTheme.jelly-surface` |
| `jelly-blur` | Button, input, checkbox | `0px`; set a positive radius to enable |
| `jelly-blur` | Tabs, switcher | `SwagTheme.jelly-blur` (`8px`), applied while held |
| `jelly-strength` | All Jelly controls | `1`; use values from `0` to `2` |
| `jelly-hold-delay` | Switcher | `120ms` before gradual held expansion |
| `animated` | All Jelly controls | `true`; false makes state changes immediate and disables waves |

Use `jelly-color` for the deformed surface's fill. `SwagTheme.jelly-highlight` controls its glow color. `SwagTabs { jelly: true; }` is also supported; `jelly-tabs` and `jelly-switcher` are small variants of the existing Liquid components.

Short switcher taps hop to the other position without enlarging the thumb. Holding for 120ms starts gradual expansion. Buttons and fields indent locally under the click, then a damped wave travels through their outline. Waves stop after 760ms, and release motion settles within 720ms. Idle Jelly surfaces do not continuously request animation frames. Backdrop blur needs a supporting renderer; the gallery uses FemtoVG. Software-renderer snapshots verify shapes and interaction, but not backdrop blur.

## Tabs

`SwagTabs` selects a value. Your application provides the content for each tab.

| Property | Type | Default |
| --- | --- | --- |
| `tabs` | `[string]` | `["Overview", "Activity", "Settings"]` |
| `current-index` | `int`, read/write | `0` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |
| `scale` | `float` | `1` |

Event: `selected(index: int)`. Indices start at zero. Setting `current-index` programmatically changes the selection without emitting a user selection event.

```slint
import { SwagTheme, SwagTabs } from "@swagui";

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

### Liquid tabs

`liquid-tabs` uses a frosted track and an elastic sliding indicator. Pressing a tab slightly compresses the track and brightens the indicator. Drag the indicator freely along the bar; it follows the pointer continuously while the current content stays selected. Pulling vertically or past the ends elastically stretches it. Release to snap to the nearest tab and emit `selected(index)` once. A click also selects on release. Cancelling a gesture keeps the original selection. The read-only `dragging` property reports an active drag.

It shares `tabs`, `current-index`, `enabled`, `animated`, `scale`, and `selected(index: int)` with `SwagTabs`. `scale` changes the height, padding, label size, and deformation; `width` controls the overall width. Its minimum scale is `0.1`.

```slint
import { liquid-tabs } from "@swagui";

export component LiquidTabsExample inherits VerticalLayout {
    liquid-tabs {
        tabs: ["Wi-Fi", "Bluetooth", "Mobile"];
        current-index: 0;
        scale: 0.9;
        selected(index) => { debug(index); }
    }
}
```

## Navigation bar

`SwagNavigationBar` is a floating island. Add buttons through `items: [SwagNavigationItem]`; each item has `id: string`, `text: string`, `icon: image`, and `disabled: bool`. Items can be added or removed at runtime.

| Property | Type | Default |
| --- | --- | --- |
| `items` | `[SwagNavigationItem]` | `[]` |
| `current-index` | `int`, read/write | `0` |
| `show-labels` | `bool` | `true` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |
| `item-width` | `length` | `80px`, or `48px` without labels |
| `gap` | `length` | `0px`, or `6px` without labels |

Event: `selected(index: int, id: string)`. Method: `choose(index: int)`. Disabled items and invalid indices are ignored. Setting `current-index` directly does not emit `selected`. Tab moves between enabled buttons; Enter and Space activate them. Keep `text` for accessible names when labels are hidden.

Place the bar at the bottom of its parent, after the page content:

```slint
import { SwagNavigationBar, MynaIcons } from "@swagui";

export component NavigationExample inherits Window {
    width: 480px;
    height: 640px;
    callback navigate(string);

    SwagNavigationBar {
        x: (parent.width - self.width) / 2;
        y: parent.height - self.height - 20px;
        items: [
            { id: "home", text: "Home", icon: MynaIcons.home },
            { id: "search", text: "Search", icon: MynaIcons.search },
            { id: "settings", text: "Settings", icon: MynaIcons.cog }
        ];
        selected(index, id) => { root.navigate(id); }
    }
}
```

Set `show-labels: false;` for icons only. The bar is 72px high with labels or 56px without them. The selection indicator slides between items; set `animated: false;` to switch immediately. Handle `selected` to switch pages or open a `SwagMenu`.

## Collapse

`SwagCollapse` expands arbitrary child content.

| Property | Type | Default |
| --- | --- | --- |
| `title` | `string` | `""` |
| `icon` | `image` | Empty image |
| `expanded` | `bool`, read/write | `false` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |

Event: `toggled(expanded: bool)` whenever `expanded` changes. Method: `toggle()`. Click the header or use Enter and Space. Collapsed content is excluded from keyboard navigation.

```slint
import { SwagCollapse, SwagInput, MynaIcons } from "@swagui";

export component ProjectDetails inherits VerticalLayout {
    SwagCollapse {
        title: "Project";
        icon: MynaIcons.folder;
        expanded: true;
        SwagInput { label: "Name"; text: "SwagUI"; }
        SwagInput { label: "Website"; placeholder: "https://"; }
    }
}
```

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
| `rounded` | `bool` | `false` | Full rounding with a 10% opaque outline |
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
import { SwagInput, MynaIcons } from "@swagui";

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
import { SwagInput } from "@swagui";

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
import { SwagSelect } from "@swagui";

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

`SwagMultiSelect` uses the same dropdown and keeps it open while options are toggled.

| Property | Type | Default |
| --- | --- | --- |
| `selected-indices` | `[int]`, read/write | `[]` |
| `values` | `[string]`, output | Selected options |
| `show-badges` | `bool` | `false` |
| `placeholder` | `string` | `"Select options"` |

The `label`, `options`, `enabled`, `error`, `open`, and `has-focus` properties match `SwagSelect`. Handle `selection-changed(indices: [int])` for the updated selection. Use `choose(index)` to toggle an option.

```slint
import { SwagMultiSelect } from "@swagui";

export component MultiSelectExample inherits VerticalLayout {
    out property <[string]> technologies: technologies-select.values;

    technologies-select := SwagMultiSelect {
        label: "Technologies";
        options: ["Rust", "Slint", "TypeScript", "Python"];
        selected-indices: [0, 1];
    }
}
```

Set `show-badges: true;` to display selected options as badges inside the field. Badges wrap onto new lines when needed. The default displays a selection count.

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
import { SwagCheckBox } from "@swagui";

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
import { SwagRadioGroup } from "@swagui";

export component RadioExample inherits VerticalLayout {
    out property <string> plan: plan-select.value;

    plan-select := SwagRadioGroup {
        options: ["Personal", "Team", "Enterprise"];
        current-index: 1;
    }
}
```

For a custom layout, use `SwagRadioButton` with `text`, `checked`, and `enabled`. Its `toggled(true)` event requests selection; update your shared selection state in the handler.

## Switchers

| Component | Style |
| --- | --- |
| `mi-switcher` | HyperOS |
| `android-switcher` | Android |
| `ios-switcher` | iOS |
| `switcher` | Swag |
| `liquid-switcher` | Frosted glass with elastic dragging |
| `jelly-switcher` | Liquid base with a translucent enlarged held thumb and spring release |

All five components share the same API.

| Property | Type | Default |
| --- | --- | --- |
| `scale` | `float` | `1` |
| `checked` | `bool`, read/write | `false` |
| `text` | `string` | `""` |
| `enabled` | `bool` | `true` |
| `has-focus` | `bool`, output | `false` |

`scale` is a `float`, defaults to `1`, and scales the track, thumb, label, spacing, borders, and Liquid deformation together. Use `0.75` for 75% size or `1.5` for 150%. Values below `0.1` use `0.1`.

Event: `toggled(checked: bool)`. Method: `activate()`. Tab focuses a switch; Space or Enter toggles it. Regular switches toggle on press.

`liquid-switcher` supports clicking and dragging in any direction. Its thumb stays anchored inside the track while its surface stretches with the drag. On press, the track compresses slightly and the thumb grows and immediately brightens beyond its normal On color. Both return smoothly after release. The translucent track and thumb use background blur and brighten when switched on. Release past the track midpoint to switch states; a shorter drag returns it to its previous side. Its read-only `dragging` property is `true` during a drag.

```slint
import { mi-switcher, android-switcher, ios-switcher, switcher, liquid-switcher } from "@swagui";

export component SwitcherExample inherits VerticalLayout {
    in-out property <bool> notifications: true;
    spacing: 12px;

    switcher {
        text: "Notifications";
        checked <=> root.notifications;
        toggled(checked) => { debug(checked); }
    }
    mi-switcher { text: "Wi-Fi"; checked: true; }
    android-switcher { text: "Bluetooth"; }
    ios-switcher { text: "Airplane mode"; }
    liquid-switcher { text: "Sync"; checked: true; scale: 0.8; }
}
```

## File picker

`SwagFileButton` opens the system file picker. It supports every `SwagButton` style and customization property.

| Property | Type | Default |
| --- | --- | --- |
| `multiple` | `bool` | `false` |
| `files` | `[string]`, read/write | `[]` |
| `selection-label` | `string`, output | `""` |

`files-selected(paths: [string])` returns the selected paths. `browse()` opens the picker; `clear()` clears the selection. Cancel keeps the previous selection.

## Drag and drop

`SwagDropZone` accepts dragged files and opens the file picker when clicked or activated with Enter or Space.

| Property | Type | Default |
| --- | --- | --- |
| `files` | `[string]`, read/write | `[]` |
| `selection-label` | `string`, output | `""` |
| `multiple` | `bool` | `true` |
| `enabled` | `bool` | `true` |
| `has-drag` | `bool`, output | `false` |
| `height` | `length` | `164px` |

Event: `files-selected(paths: [string])`. Methods: `browse()`, `clear()`, `receive(paths: [string])`. With `multiple: false;`, only the first dropped file is selected.

```slint
import { SwagTheme, SwagFileButton, SwagDropZone } from "@swagui";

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

## File handling

Import `SwagFileButton` or `SwagDropZone` and handle `files-selected`. File selection and drag and drop are included by default.

For applications without file controls, omit their native integration:

```toml
swag-ui = { git = "https://github.com/jxbc/SwagUI", default-features = false }
```

## Textarea

`SwagTextArea` inherits `SwagInput` with `multiline: true`. It wraps text, scrolls internally, and keeps the cursor in view while typing.

Use the same `label`, `text`, `placeholder`, `error`, `enabled`, and `read-only` properties. Set `field-height` to change its height. Handle `edited(text: string)` for changes; Enter inserts a line break.

```slint
import { SwagTextArea } from "@swagui";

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
import { SwagTheme, SwagInput, SwagSearchPopup, MynaIcons } from "@swagui";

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

In Rust, handle `on_query_changed` and pass a string model to `set_matches`. See `search_suggestions()` and `main()` in `examples/gallery/src/main.rs` for a case-insensitive filtering example.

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
import { SwagKeyCodeInput, CodeInputMode } from "@swagui";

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
import { SwagMaskedInput } from "@swagui";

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

Use `value` for programmatic updates and submitted data, and `value-edited` for user changes. Do not replace the inherited `edited` or `key-pressed` handlers; the mask uses them.

| Mask | Display | `value` |
| --- | --- | --- |
| `XXX-XXX-XXX` | `123-456-789` | `123456789` |
| `XXX XXX XXX` | `123 456 789` | `123456789` |
| `(XXX) XXX-XXXX` | `(123) 456-7890` | `1234567890` |

The number of `X` characters sets the maximum length. Invalid characters and excess digits are discarded. Separators appear as the value fills in; Backspace and Delete work across separators.

Use `X` and nonnumeric separators. Fixed country-code digits in the mask are not supported; keep such prefixes separately. `complete` checks filled positions, not whether a phone number exists. An empty mask produces an empty value and `complete: false`.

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
import { SwagTheme, SwagButton, SwagModal } from "@swagui";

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
import { SwagAlert } from "@swagui";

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
import { SwagTheme, SwagCode } from "@swagui";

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

Language names are case-insensitive. Other values display plain code.

## Typography

`SwagText` inherits Slint's `Text` and applies the theme font, colors, and a text style.

| `kind: TextKind` | Size at the default theme font size | Weight |
| --- | --- | --- |
| `h1` | 40px | 700 |
| `h2` | 32px | 700 |
| `h3` | 28px | 600 |
| `h4` | 24px | 600 |
| `h5` | 20px | 600 |
| `h6` | 16px | 600 |
| `body` (default) | 15px | 400 |
| `caption` | 12px | 400 |

Sizes scale with `SwagTheme.font-size`. Captions use `SwagTheme.secondary`; other styles use `SwagTheme.foreground`. Text wraps by default. Override native `Text` properties such as `font-size`, `font-weight`, `color`, `horizontal-alignment`, `wrap`, and `overflow` as needed.

```slint
import { SwagText } from "@swagui";

export component Article inherits VerticalLayout {
    spacing: 12px;
    SwagText { kind: h1; text: "Project overview"; }
    SwagText { text: "Build your next interface."; }
    SwagText { kind: caption; text: "Updated today"; }
}
```

For sidebars and content columns, use Slint's `HorizontalLayout` or `GridLayout`. Set a fixed `width` on each sidebar and `horizontal-stretch: 1` on the content column.

## MynaUI icons

The kit includes 2622 SVG icons: 1311 outline and 1311 solid. Find their names in `ui/icons.slint` and the files in `assets/icons` and `assets/icons/solid`.

```slint
import { SwagButton, SwagInput, MynaIcons } from "@swagui";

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

Search icons by name at the bottom of the gallery, or use the arrows to browse pages. Select an icon to see `icon: MynaIcons.<name>;`. See `main()` and `filter_icons()` for a Rust example using `MynaIcons.all`.

To add another MynaUI icon:

1. Place the SVG in `assets/icons`, or in `assets/icons/solid` for a solid variant.
2. Add an image property to `MynaIcons`, following the existing entries.
3. Add `{ name, source }` to `MynaIcons.all` to include it in the gallery.

Source: [MynaUI Icons, commit db4c1b9](https://github.com/praveenjuge/mynaui-icons/tree/db4c1b94f9d76adb835bc1ca4626c94fa5d41ad7).

## Theme and sizing

Configure [SwagTheme tokens](#theme-configuration) from the application to customize the shared theme.

| Token | Value |
| --- | --- |
| `background` | `#0e0e10` |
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

Input fields use a 16 px radius, modals use 24 px, and standard buttons and tabs use half their height. Set `rounded: true;` on `SwagInput` or `SwagMaskedInput` for pill-shaped fields with a 90% transparent outline. Focus, hover, and error borders retain their state colors at 50% opacity. Customize fields with `field-height`, `horizontal-padding`, and `text-alignment`.

## Rendering

Lazy rendering is enabled by default. Configure each window through `SwagConfig`; set `lazy-rendering` to false for standard rendering:

| Property | Type | Default |
| --- | --- | --- |
| `lazy-rendering` | `bool` | `true` |
| `render-margin` | `length` | `200px` |

```rust
use slint::ComponentHandle;

let config = window.global::<swag_ui::SwagConfig>();
config.set_lazy_rendering(true);
config.set_render_margin(200.0);
```

Wrap scrollable sections in `SwagLazy` and create their content with `if section.active`. The condition releases the child components outside the viewport and preload margin, including their animations. The wrapper retains the measured height so unloading does not collapse the scroll content. Existing components outside `SwagLazy` keep their usual behavior.

```slint
import { SwagLazy, SwagButton } from "@swagui";

section := SwagLazy {
    estimated-height: 48px;
    if section.active: SwagButton {
        text: "Save changes";
        flexible: true;
    }
}
```

| `SwagLazy` property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `enabled` | `bool` | `SwagConfig.lazy-rendering` | Enable viewport loading |
| `preload` | `length` | `SwagConfig.render-margin` | Vertical preload margin |
| `estimated-height` | `length` | `0px` | Initial placeholder height |
| `keep-alive` | `bool` | `false` | Retain children after their first visit |
| `active` | `bool`, output | From viewport and configuration | Condition for creating children |

With `estimated-height: 0px`, content is created once to measure its height, then unloaded if offscreen. Supply an estimated height to defer that first creation until the section approaches the viewport; its measured size replaces the estimate. Automatically measured sections are measured again when their width changes.

Unloaded controls lose their local state. Bind values to a model or properties outside the conditional content, or set `keep-alive: true` for forms and controls that should retain their state and focus. The gallery unloads heavy previews and retains stateful sections after their first visit. Its Lazy rendering switch changes `SwagConfig.lazy-rendering` at runtime. Lists, tables and trees continue to use their existing `ListView` virtualization.

For message feeds and infinite scrolling, keep the loaded items, pagination cursor and loading flags outside row delegates. Use `ListView` for the rows and trigger pagination separately from their `init` callbacks. Keep the scrolling container alive to preserve its position while its rows are virtualized. Recycling a row should reuse the existing model data, without fetching the same message again.

## Connecting Slint and Rust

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

## Scrolling and overlays

To make your content scroll:

- Place the main content in one vertical layout inside `ScrollView`.
- Set `content-height` to at least the content's minimum height.
- Disable page-level horizontal scrolling when it is not needed.
- Place search suggestions and modals directly in the window, outside the scrolling content.

Example:

```slint
import { SwagTheme } from "@swagui";
import { ScrollView } from "std-widgets.slint";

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

## Sliders

`SwagSlider` and `liquid-slider` support pointer dragging, keyboard arrows, Home/End, and accessibility actions.

| Property | Default |
| --- | --- |
| `value` | `0`, read/write |
| `minimum`, `maximum` | `0`, `100` |
| `step` | `1`; use `0` for continuous movement |
| `enabled` | `true` |
| `label` | `""`, accessible name |
| `dragging`, `has-focus` | Read only |

Events: `edited(value: float)` during interaction and `accepted(value: float)` after release or a keyboard adjustment. Methods: `increment()`, `decrement()`. Programmatic value changes do not emit these events.

```slint
import { SwagSlider, liquid-slider } from "@swagui";

export component Sliders inherits VerticalLayout {
    in-out property <float> volume: 50;
    SwagSlider { label: "Volume"; value <=> root.volume; }
    liquid-slider { label: "Brightness"; value: 65; step: 0; }
}
```

## Number input

`SwagNumberInput` combines a numeric editor with decrease/increase buttons. It commits on Enter or focus loss and supports Up/Down. Invalid input restores the previous value; decimal commas are accepted.

| Property | Default |
| --- | --- |
| `value` | `0`, read/write |
| `minimum`, `maximum` | `0`, `100` |
| `step` | `1` |
| `decimals` | `0`, display precision from 0 to 8 |
| `enabled`, `read-only` | `true`, `false` |

Events: `edited(value: float)`, `accepted(value: float)` on Enter. Methods: `increment()`, `decrement()`.

```slint
import { SwagNumberInput } from "@swagui";

export component Quantity inherits VerticalLayout {
    SwagNumberInput { minimum: 0; maximum: 10; step: 0.5; decimals: 1; value: 2.5; }
}
```

## Progress and loading

`SwagProgress` takes `value`, `minimum` (0), `maximum` (100), `indeterminate` (false), and `tint` (the theme accent). Its default height is 6px.

`SwagCircularProgress` takes `value`, `minimum` (0), `maximum` (100), `tint`, and `stroke-width` (4px). Its default size is 48px. Set `width` and `height` to resize it.

`SwagSpinner` takes `running` (true), `tint`, and `stroke-width` (2px). Its default size is 24px. Bind `running` or `indeterminate` to the application's loading state.

Every `SwagButton` supports `loading: true`. While loading, a spinner replaces the content, the button keeps its size, and mouse and keyboard activation are blocked.

```slint
import { SwagButton, SwagProgress, SwagCircularProgress, SwagSpinner } from "@swagui";

export component Upload inherits VerticalLayout {
    in property <bool> busy: false;
    in property <float> progress: 0;
    callback upload;
    SwagProgress { value: root.progress; }
    SwagProgress { indeterminate: root.busy; }
    SwagCircularProgress { value: root.progress; }
    SwagSpinner { running: root.busy; }
    SwagButton { text: "Upload"; kind: blue; loading: root.busy; clicked => { root.upload(); } }
}
```

## Tooltip

Hover gallery examples to see the component name, import, key parameters, events, and methods. API hints include inherited members. Set `api-help: false` to hide a component's API hint, or `api-name` to describe the component opened by a trigger.

`SwagTheme.tooltip-delay` defaults to 500ms. Override `SwagButton.tooltip-delay` or `SwagApiHint.delay`; 0ms shows immediately. `freeze-show-on-move` defaults to `true`: movement hides the tooltip and restarts the delay. Set it to `false` on the host to show after the delay even while moving. Configure the policy globally with `SwagTheme.freeze-show-on-move`.

For a simple tooltip on any element, add `SwagTooltipArea { text: "Connected"; delay: 500ms; }` inside it. This host configures timing before the popup is created. `SwagTooltip` remains the visual content for custom native `Tooltip` layouts.

Set `tooltip` on `SwagButton`, including icon and file buttons:

```slint
import { SwagButton, MynaIcons } from "@swagui";

export component Help inherits HorizontalLayout {
    SwagButton { text: "Information"; icon: MynaIcons.info-circle; compact: true; tooltip: "Project information"; }
}
```

For other elements, add `Tooltip` after the content and place `SwagTooltip` in a layout:

```slint
import { SwagTooltip } from "@swagui";

export component Status inherits Rectangle {
    width: 32px; height: 32px;
    Tooltip { HorizontalLayout { SwagTooltip { text: "Connected"; } } }
}
```

For a detailed tooltip, use `title`, `text`, `usage`, `parameters`, `events`, and `methods`. Empty sections are hidden.

```slint
import { SwagTooltip } from "@swagui";

export component Help inherits Rectangle {
    width: 160px; height: 36px;
    Tooltip {
        HorizontalLayout {
            SwagTooltip {
                title: "SwagButton";
                usage: "SwagButton { text: \"Save\"; kind: blue; }";
                parameters: "enabled: bool\nloading: bool";
                events: "clicked()";
                methods: "focus-from-keyboard()";
            }
        }
    }
}
```

## Badges and chips

`SwagBadge` shows a `text` label using an `AlertKind`: `neutral`, `info`, `success`, `warning`, or `danger`. Set `dot: true` for a small status dot.

`SwagChip` takes `text`, `icon`, `selected` (read/write), `selectable` (true), `dismissible` (false), and `enabled` (true). Events: `clicked()`, `toggled(selected: bool)`, `dismissed()`. Remove dismissed chips from the application's model or conditional layout.

```slint
import { SwagBadge, SwagChip } from "@swagui";

export component Labels inherits HorizontalLayout {
    SwagBadge { text: "Online"; kind: success; }
    SwagChip { text: "Rust"; selected: true; }
}
```

## Menus

`SwagMenu.items` is a model of `SwagMenuItem` values:

| Field | Type | Default |
| --- | --- | --- |
| `id`, `text`, `shortcut` | `string` | `""` |
| `icon` | `image` | Empty image |
| `disabled`, `separator`, `destructive` | `bool` | `false` |

Place `SwagMenu` directly inside the window. `show-at(x, y)` opens it at window coordinates. `close()` dismisses it; `choose(index)` activates an enabled action. `open` is read only. Events: `triggered(index: int, id: string)`, `opened()`, `closed()`.

The menu supports Up/Down, Home/End, Enter/Space, Escape, and outside clicks. Separators and disabled items are skipped. `shortcut` displays a label; the application handles the actual shortcut. Customize `menu-width` (240px) and `popup-max-height` (360px).

```slint
import { SwagButton, SwagMenu } from "@swagui";

export component Actions inherits Window {
    SwagButton {
        text: "Actions";
        clicked => { menu.show-at(self.absolute-position.x, self.absolute-position.y + self.height + 8px); }
    }
    menu := SwagMenu {
        items: [{ id: "open", text: "Open" }, { separator: true }, { id: "delete", text: "Delete", destructive: true }];
        triggered(index, id) => { root.action(id); }
    }
    callback action(string);
}
```

`SwagContextMenu` wraps content and opens a styled `SwagMenu` on right-click, the Menu key, or Shift+F10. It supports the same items, icons, shortcuts, separators, and destructive actions. Properties: `enabled`, `menu-width`, `popup-max-height`, and read-only `open`. Methods: `show-at(x, y)` with local coordinates and `close()`. Events: `triggered(index, id)`, `opened()`, `closed()`. Left-clicks still reach the content.

```slint
import { SwagContextMenu } from "@swagui";

export component Files inherits Rectangle {
    SwagContextMenu {
        items: [{ id: "rename", text: "Rename" }, { id: "delete", text: "Delete", destructive: true }];
        Rectangle { background: #202024; }
    }
}
```

## Popover

`SwagPopover` displays child content in an anchored popup. Place it directly in the window and call `show-at(x, y)`. Escape, outside clicks, and `close()` dismiss it. Events: `opened()`, `closed()`. Properties: read-only `open`, `panel-width` (280px), `popup-max-height` (420px). Longer content scrolls.

```slint
import { SwagPopover, SwagInput } from "@swagui";

export component Editor inherits Window {
    details := SwagPopover {
        panel-width: 300px;
        SwagInput { label: "Project name"; }
    }
}
```

## Drawer and bottom sheet

Place `SwagDrawer` or `SwagBottomSheet` after the window's main content. Bind `open` to application state and put content inside. Both animate in and out and close with Escape, the close icon, or a backdrop click.

| Property | Default |
| --- | --- |
| `open` | `false`, read/write |
| `title` | `""` |
| `edge` | `right`; `left`, `right`, or `bottom` |
| `panel-extent` | `360px`, width for side drawers or height for sheets |
| `dismiss-on-backdrop` | `true` |

`SwagBottomSheet` sets `edge: bottom`. Events: `opened()`, `closed()` when `open` changes. Method: `close()`.

```slint
import { SwagDrawer, SwagInput } from "@swagui";

export component Details inherits Window {
    in-out property <bool> details-open: false;
    SwagDrawer { title: "Project"; open <=> root.details-open; SwagInput { label: "Name"; } }
}
```

## Lists

`SwagList` uses a virtualized view. `items` contains `SwagListItem` records with `id`, `title`, `description`, `icon`, `meta`, and `disabled`. Omitted fields use empty values or `false`.

Properties: `current-index` (read/write, initially -1), `row-height` (64px), `enabled`. Events: `selected(index, id)` and `activated(index, id)` on double-click or Enter. Method: `choose(index)`. Up/Down and Home/End skip disabled rows.

```slint
import { SwagList } from "@swagui";

export component Projects inherits VerticalLayout {
    SwagList { height: 240px; items: [{ id: "ui", title: "SwagUI", description: "Component library" }, { id: "home", title: "Swag Home" }]; }
}
```

## Tables

`SwagTable` takes `columns: [string]` and `rows: [SwagTableRow]`. Each row contains `id: string` and `cells: [string]`. Rows are virtualized.

| Property | Default |
| --- | --- |
| `current-index` | `-1`, read/write, index in the original `rows` model |
| `sort-column`, `sort-ascending` | `-1`, `true`, read/write |
| `sortable`, `sort-locally` | `true` |
| `row-height` | `44px` |
| `enabled` | `true` |

Click a header to sort. Numbers sort numerically before text; text is case-insensitive. Selection indices still refer to the original model after sorting. Set `sort-locally: false` to handle ordering in the application.

Events: `selected(index, id)`, `activated(index, id)`, `sort-changed(column, ascending)`, `row-right-clicked(index, id, position)`. The right-click event fires on right press, reports the source row and table-local position, and preserves the current selection. `row-order` exposes the displayed source indices. Methods: `choose(index)`, `sort-by(column, ascending)`. Up/Down and Home/End navigate visible order; Enter activates the selected row.

The table tracks row additions/removals, replaced rows and changes inside the sorted column's cell model. Mutate `VecModel` with its notifying methods, or emit the corresponding notifications from a custom model; the rows model does not need to be reassigned.

```slint
import { SwagTable } from "@swagui";

export component Projects inherits VerticalLayout {
    SwagTable {
        columns: ["Project", "Stars"];
        rows: [{ id: "ui", cells: ["SwagUI", "120"] }, { id: "home", cells: ["Swag Home", "24"] }];
    }
}
```

## TreeView

`SwagTreeView.nodes` is a flat model of `SwagTreeNode`: `id`, `parent-id`, `title`, `icon`, and `disabled`. Use unique, nonempty IDs. An empty `parent-id` makes a root node. Nodes with a missing parent are displayed at the root.

Properties: `current-id` and `expanded-ids` (read/write), `visible-count` (read only), `row-height` (40px), `enabled`. Methods: `expand(id)`, `collapse(id)`, `toggle(id)`.

Events: `selected(id)`, `activated(id)`, `expanded(id, open)`. Up/Down and Home/End navigate; Left/Right collapse, expand, or move between parent and child. Double-clicking a branch toggles it; Enter or double-clicking a leaf activates it.

```slint
import { SwagTreeView } from "@swagui";

export component Workspace inherits VerticalLayout {
    SwagTreeView {
        expanded-ids: ["src"];
        nodes: [{ id: "src", title: "src" }, { id: "lib", parent-id: "src", title: "lib.rs" }];
    }
}
```

## Date and time

`SwagDatePicker.value` is a read/write `SwagDate` with `year`, `month` (1–12), and `day`. It defaults to today's date. `minimum` and `maximum` limit selection and clamp the value; supported years are 1–9999.

Click to open the calendar. Use the header arrows or Page Up/Down for months, arrow keys for days, and Enter to select. Events: `selected(date: SwagDate)`, `opened()`, `closed()`. Methods: `show()`, `close()`, `choose(date)`.

`SwagTimePicker.value` is a read/write `SwagTime` with `hour` (0–23) and `minute` (0–59). It defaults to the current time. Set `minute-step` (default 1) for minute increments. Events: `selected(time: SwagTime)`, `opened()`, `closed()`. Methods: `show()`, `close()`, `confirm()`.

Both pickers support `enabled`, outside-click dismissal, and Escape. Set `size: small` for a compact 36px opening button; `size: regular` is the default. You can also set `width` and `height`.

```slint
import { SwagDatePicker, SwagTimePicker } from "@swagui";

export component Schedule inherits HorizontalLayout {
    SwagDatePicker { size: small; value: { year: 2026, month: 11, day: 29 }; }
    SwagTimePicker { size: small; value: { hour: 10, minute: 30 }; minute-step: 1; }
}
```

## Theme configuration

Set shared tokens from the application. Components react to changes at runtime.

| Token | Default |
| --- | --- |
| `light` | `false`, switches default light/dark colors |
| `accent`, `accent-foreground` | `#2563eb`, `#ffffff` |
| `selection`, `selection-foreground` | `#375fb0`, `#ffffff` |
| `background`, `surface`, `raised`, `border` | Application and component surfaces |
| `foreground`, `secondary`, `placeholder`, `danger` | Text and status colors |
| `radius` | `16px`, fields and panels |
| `control-radius` | `999px`, pill buttons; set a smaller value for rounded corners |
| `control-height` | `48px` |
| `font-family`, `font-size` | `"Onest"`, `15px` |
| `motion` | `160ms`; set `0ms` for immediate transitions using this token |
| `freeze-show-on-move` | `true`; hide tooltips while the pointer moves |

Explicit custom token values are retained when switching light/dark mode. Component properties can still override the shared defaults.

```slint
import { SwagTheme, SwagButton } from "@swagui";

export component AppWindow inherits Window {
    init => { SwagTheme.accent = #8864ee; SwagTheme.control-radius = 12px; }
    background: SwagTheme.background;
    default-font-family: SwagTheme.font-family;
    SwagButton { text: "Save"; kind: blue; }
}
```

From Rust:

```rust
let theme = window.global::<swag_ui::SwagTheme>();
theme.set_light(true);
theme.set_accent(slint::Color::from_rgb_u8(136, 100, 238));
```

## Aligned layouts

`SwagRow` aligns mixed-height controls vertically by their centers. It defaults to 12px spacing and content-sized children. Use inherited `alignment` to position the group:

```slint
import { SwagRow, SwagButton } from "@swagui";

export component Actions inherits SwagRow {
    alignment: end;
    SwagButton { text: "Cancel"; kind: ghost; }
    SwagButton { text: "Open file"; kind: blue; }
}
```

`SwagGrid` shares column tracks between `Row` elements. Wrap a grid item in `SwagCell` to center it within its cell, including controls with different fixed heights. `SwagGrid.gap` and `SwagRow.gap` default to 12px. The layouts add no background or border.

```slint
import { SwagGrid, SwagCell, SwagButton } from "@swagui";

export component Controls inherits SwagGrid {
    Row {
        SwagCell { SwagButton { text: "Small"; size: small; } }
        SwagCell { SwagButton { text: "Regular"; } }
    }
}
```

## Form data

Wrap a form in `FormData` and give controls a `name`. `collect()` returns a fresh `SwagFormData` snapshot; `submit()` also emits `submitted(data)`. The `data` property holds the last collected snapshot. Collection adds no visual styling or polling.

```slint
import { FormData, SwagFormData, SwagInput, switcher, SwagButton } from "@swagui";

export component Preferences inherits Rectangle {
    callback saved(SwagFormData);
    form := FormData {
        name: "connection";
        VerticalLayout {
            spacing: 12px;
            SwagInput { name: "host"; label: "Host"; }
            switcher { name: "proxy"; text: "Proxy"; }
            SwagButton { text: "Save"; clicked => { form.submit(); } }
        }
        submitted(data) => { root.saved(data); }
    }
}
```

The result contains the form's `name` and a `fields` model. Each `SwagFormValue` has `name`, `kind`, string `value`, typed `checked`/`number`/`values`, and `enabled`. Use the payload matching its kind: `checked` for booleans, `number` for numeric controls, `values` for multiple selections and files. Masked input returns its unformatted value; date/time values use `YYYY-MM-DD` and `HH:MM`.

Named inputs, textarea, passwords, masked/code inputs, checkboxes, radio groups, switchers, selects, sliders, numeric controls, date/time pickers, file controls and chips participate automatically. `SwagInput.input-id` is also accepted as a field name. Empty names are omitted. Disabled fields are included by default; set `include-disabled: false` to exclude them. Nested `FormData` containers collect separately. Repeated names remain separate records.

In Rust, use `data.field("host")` to retrieve the first matching field. For a custom control, place a nonvisual `FormField { name: "custom"; value: custom.value; }` inside its rectangle or directly inside `FormData`, beside its layout.

## Independent animations and events

`Animate` wraps any component or layout with independent opacity, translation, scale and rotation. `active` animates between `from` and `to`; `play()`, `reverse()` and `stop()` provide imperative control. Set `duration`, `easing` and optional `delay`, or use `progress` to drive custom properties. Built-in component transitions can be disabled with `animated: false`. Button hover, focus and press effects have separate switches, and inputs expose hover/focus switches and local color overrides.

```slint
import { Animate, SwagButton } from "@swagui";

export component Action inherits Rectangle {
    width: 180px; height: 48px;
    effect := Animate {
        pointer-enabled: true;
        active: self.has-hover;
        from: { opacity: 1, x: 0px, y: 0px, scale-x: 1, scale-y: 1, rotation: 0deg };
        to: { opacity: 1, x: 0px, y: -3px, scale-x: 1, scale-y: 1, rotation: 0deg };
        SwagButton { text: "Save"; hover-effect: false; }
    }
}
```

Use `SwagEvents` for observation without motion. `Animate` inherits the same event API. Wrap a button, form, list, table, or the window's content. Enable only the groups you use:

| Enable | Events |
| --- | --- |
| `pointer-enabled` | `hover(bool)`, `has-hover`, `pressed`, `pointer` |
| `clicks-enabled` | `clicked`, `doubleClick`, `tripleClick` and alias `trippleClick` |
| `move-enabled` | `move` and alias `moving` |
| `tracking-enabled` | `tracking-started`, `tracking`, `tracking-ended`, `tracking-cancelled` |
| `focus-enabled` | `focus-changed(bool)`, `has-focus` |
| `keycap-enabled` | `keycap(KeyEvent)` on focused descendants; `keycap-global` observes the window |
| `change-enabled` | `change(string)` with fresh input data and `change-source` |
| `selection-enabled` | `selection(SwagSelection)` with text, byte/character positions, direction and input geometry |
| `screen-enabled` | `onScreen(bool)`, `on-screen` |
| `lazy-screen-enabled` | `onLazyScreen(bool)`, `on-lazy-screen` |

All groups default to disabled. Observers preserve child input and scrolling. Geometry and text events use change tracking rather than polling. Pointer events share a hook that is installed on demand. Tracking includes press origin, current local/window position, deltas and normalized progress for drag effects.

Lazy visibility uses the clipped viewport, including nested scroll areas. Set `lazy-margin` in pixels and/or `lazy-percent` as a percentage of viewport height. `lazy-once: true` is the cheaper default for one-time loading. Use observers inside repeated rows; call `refresh()` after dynamically replacing an observed form's input descendants.

Set `debounce-delay` and call `submit()` for any repeated action; `debounce` runs after submissions stop. `cancel-debounce()` cancels it. `debounce-enabled: true` submits automatically for the enabled click, change and keycap groups. A zero delay runs immediately.

The shared `SwagTheme` now also contains colors for semantic states and platform switcher variants. Keep its setters in one application configuration function/file and apply them once per window. Explicit component color values take precedence over theme bindings.

See [SKILL.md](SKILL.md) for the complete event payloads, replacement effects, theme configuration and starting layouts.

## Checks

```sh
cargo fmt --all --check
cargo check --workspace --all-features --locked
cargo test --workspace --all-features --locked
```

## Resources and licenses

| Resource | License / source |
| --- | --- |
| Onest | SIL Open Font License 1.1, see `assets/fonts/OFL.txt` |
| MynaUI Icons | MIT, see `assets/icons/LICENSE` |
| Slint | [Slint licensing](https://slint.dev/license) |
