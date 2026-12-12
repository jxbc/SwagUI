# Independent animations and events

[SwagUI](../../../README.md)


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

`lazy-adaptive: true` predicts scroll direction and staggers offscreen activation. Visible items activate immediately. It defaults to `false` on `SwagEvents`; `SwagLazy` enables it in Super performance.

Set `debounce-delay` and call `submit()` for any repeated action; `debounce` runs after submissions stop. `cancel-debounce()` cancels it. `debounce-enabled: true` submits automatically for the enabled click, change and keycap groups. A zero delay runs immediately.

The shared `SwagTheme` now also contains colors for semantic states and platform switcher variants. Keep its setters in one application configuration function/file and apply them once per window. Explicit component color values take precedence over theme bindings.

See [SKILL.md](../../../SKILL.md) for the complete event payloads, replacement effects, theme configuration and starting layouts.
