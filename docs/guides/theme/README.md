# Theme and sizing

[SwagUI](../../../README.md)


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
