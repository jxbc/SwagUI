# Jelly

[SwagUI](../../../README.md)

![Jelly controls](../../screenshots/swag-ui.png)


```slint
import { SwagButton, SwagInput, SwagCheckBox, jelly-tabs, jelly-switcher } from "@swagui";

SwagButton { text: "Save"; kind: jelly; }
SwagButton { text: "Save"; kind: solid; jelly: true; }
SwagButton { text: "Continue"; kind: blue; jelly: true; size: small; }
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

Buttons with `jelly: true` use their `kind` color by default. The glow preserves the surface opacity and mixes in white. `SwagSelect` also accepts the Jelly surface properties; combine `compact: true` and `jelly: true` for a small rounded selector. `SwagInput` supports the same combination. `SwagSideMenu { jelly: true; }` enables Jelly on its rows and submenu items.

Short switcher taps hop to the other position without enlarging the thumb. Holding for 120ms starts gradual expansion. Buttons indent locally under the click, then a damped wave travels through their outline. Inputs bulge outward under the cursor and on click, with a click wave; dragging and release recoil remain enabled. Jelly switchers deform slightly toward the cursor on hover. A quick second press strengthens the effect. Holding and dragging stretches the surface; release recoil follows the pull strength. Input text selection remains native. Waves stop after 760ms, and drag release settles within 980ms. Hover glow fades at the last pointer position. With the bundled FemtoVG patch, blur uses the same fitted Path as the fill and outline, including hover, click waves, dragging and recoil. Idle Jelly surfaces do not continuously request animation frames. Backdrop blur needs a supporting renderer; the gallery uses FemtoVG. Software-renderer snapshots verify shapes and interaction, but not backdrop blur.

## Renderer patch

The gallery and quickstart use the bundled FemtoVG patch automatically. For another application, clone SwagUI next to it (or copy the renderer directory into that workspace). Enable Slint’s `renderer-femtovg` feature and add this to the application’s workspace-root `Cargo.toml` (adjust the path):

```toml
[patch.crates-io]
i-slint-renderer-femtovg = { path = "../SwagUI/vendor/i-slint-renderer-femtovg" }
```

Cargo patches are not inherited from library dependencies. Without this patch, stock Slint uses a rounded rectangular blur mask. Software rendering does not support backdrop blur.
