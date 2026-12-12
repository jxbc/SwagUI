---
name: swagui
description: Build and extend Rust desktop interfaces with the SwagUI Slint component library, shared theme, independent animations and optional events. Use in this repository or applications importing @swagui.
---

# SwagUI

Read the application's existing `.slint` files and `build.rs` before changing its UI. The public API lives in [ui/swag.slint](ui/swag.slint), with examples and parameter tables in the [component documentation](README.md#components). The library initializes its Rust callbacks automatically. Keep Slint at the version pinned in `Cargo.toml` because the event and tooltip adapters use its internal item API.

## Start with an existing layout

Offer a suitable starting layout when the user has not chosen one. Use the shared layout that fits the task:

- Actions: `SwagRow`, with 12px spacing and vertical centering for mixed-height buttons. Set `alignment: end` for a trailing action group. It preserves each control's own size.
- Form: `VerticalLayout`, 16px spacing, 24px padding, fields stretching horizontally and actions in a `SwagRow`.
- Sidebar: `HorizontalLayout`, a fixed 240px navigation column and a stretching content area. Put page actions in its heading row.
- Settings: `SwagGrid` with a label column and a stretching control column. Put fixed-size controls in `SwagCell` when they should be centered in a cell.
- Cards: `SwagGrid` with explicit `Row` elements. It defaults to 12px spacing; `SwagCell` centers its content on both axes. Use `ListView` or `SwagList` for a large collection rather than instantiating every row.

These are starting values, not constraints. Preserve the application's existing responsive behavior, wording and proportions. Do not invent marketing copy or explanatory UI text. Reuse a component before creating another variant.

For action rows, use `SwagRow` before adding per-button `y` offsets. For grids, use shared column tracks and `SwagCell` rather than matching independent absolute positions. The layout components add no panel or background.

## Choose components

Import the needed names from `@swagui`.

| Need | Component and main API |
| --- | --- |
| Action | `SwagButton`: `text`, `icon`, `kind`, `size`, `flexible`, `enabled`, `loading`, `clicked` |
| Text | `SwagText`: `kind` (`h1`–`h6`, `body`, `caption`), native Text properties |
| Form | `SwagInput`, `SwagTextArea`, `SwagMaskedInput`: `text`, `label`, `error`, `edited(string)`, `accepted(string)` |
| Choice | `SwagSelect`, `SwagMultiSelect`, `SwagCheckBox`, `SwagRadioGroup`, switcher variants |
| Navigation | `SwagNavigationBar`, `SwagTabs`, `SwagCollapse` |
| Data | `SwagList`, `SwagTable`, `SwagTreeView`; use their models and existing selection callbacks |
| Overlay | `SwagModal`, `SwagPopover`, `SwagDrawer`, `SwagBottomSheet`, `SwagContextMenu` |
| Feedback | `SwagAlert`, `SwagBadge`, `SwagChip`, `SwagProgress`, `SwagCircularProgress`, `SwagSpinner` |
| Files | `SwagFileButton`, `SwagDropZone`; requires the default `files` feature |
| Form snapshot | `FormData`: `name`, `collect()`, `submit()`, `data`, `submitted(SwagFormData)` |
| Viewport loading | `SwagLazy`: `active`, `estimated-height`, `preload`, `keep-alive`; configure through `SwagConfig` |
| Jelly | `SwagButton { kind: jelly; }`, inputs/checkboxes with `jelly: true`, `jelly-tabs`, `jelly-switcher` |

Read the declaration for exact types and variant-specific parameters instead of guessing property names. `SwagApiHelp` provides optional API hints in the gallery. Applications normally leave it disabled.

## Collect a form

Wrap the existing form layout in `FormData` without changing its styles or spacing. Set the container's `name`, then set `name` on participating controls. Text input also accepts `input-id`. Call `collect()` to get a fresh `SwagFormData`, or `submit()` to emit `submitted(data)`. The `data` property stores the last snapshot. Collection happens on demand and requires no per-field event wiring.

The result has `name` and `fields: [SwagFormValue]`. A field has `name`, `kind`, string `value`, typed `checked`, `number`, `values`, and `enabled`. Use `checked` for checkbox/toggle values, `number` for numeric inputs/sliders, and `values` for multi-select/file fields. A masked input returns its canonical unformatted value; dates and times use `YYYY-MM-DD` and `HH:MM`. In Rust, `data.field("host")` returns the first matching field.

Empty field names are omitted, duplicates remain separate, and nested `FormData` containers collect separately. `include-disabled` defaults to true; set false to omit disabled controls. A code input and radio group contribute a single field through their first cell/option, and are omitted if they contain no cells/options.

For a custom control, add `FormField { name: "custom"; value: custom.value; }` inside its rectangle or beside the layout inside `FormData`. The marker is nonvisual; placing it beside the layout avoids an extra spacing slot. Standard SwagUI inputs, choices, switchers, selectors, numeric/date/time/file controls and named chips/buttons already expose the form properties.

## Mutable tables

`SwagTable` tracks changes to row count, row data and the sorted column's nested cells model. Use notifying `VecModel` methods, or notifications from a custom model. Do not reassign the rows model just to refresh sorting. Unsorted order needs only row-count tracking; avoid adding a polling refresh.

`row-order` returns displayed source indices. `row-right-clicked(index, id, position)` fires on right press with the source model index, row ID and table-local coordinates. It preserves selection so applications can decide how their context menu behaves. Keep source indices distinct from sorted display positions.

## Configure the theme once

Use `SwagTheme` as the single palette. Put application-specific `SwagTheme` setters in one existing initialization/configuration function. A Rust application can keep that function in a `theme.rs` file if it already separates configuration. Apply it once to each window's global theme; separate windows have separate globals.

`light`, `accent`, `accent-foreground`, `background`, `surface`, `raised`, `foreground`, `secondary`, `border`, `selection` and `selection-foreground` cover common colors. The same global also owns semantic button, alert, badge, switcher and disabled-state colors, typography, radii, `motion`, `tooltip-delay` and `freeze-show-on-move`.

Component color properties default to theme bindings. Explicit local values take precedence: for example `SwagButton { background: #8040c0; foreground: #ffffff; }`, `SwagInput { background: #181820; border-color: #8040c0; }` or `SwagText { color: #ffffff; }`. A later theme change does not overwrite those explicit values. Native colors on a container do not automatically recolor every child; use the component's exposed properties or the relevant theme tokens.

Do not copy the whole palette into every component. Do not change existing text or appearance while implementing unrelated behavior.

## Render scrollable content on demand

`SwagConfig.lazy-rendering` defaults to true and `render-margin` to 200px. Set these once per window in the application's existing configuration. `performance-mode: super-performance` works independently of the lazy flag and includes unloading, directed preload and preparation batches. Use Balanced with lazy rendering disabled for standard rendering.

By default, use `section := SwagLazy { if section.active: VerticalLayout { ... } }` around expensive scrollable sections. The conditional is required to create and release the children. The wrapper preserves measured height offscreen, including during resizing, and remeasures when loaded. Set `estimated-height` to skip initial creation; without it, content is measured once before unloading. Split expensive sections into row/group wrappers when finer unloading is needed. Preserve existing layout and externally referenced IDs.

Keep user data in models outside conditional children or use stable `state-key` values on editable controls. Do not use row indices as record keys. `SwagState` retains values independently of mounted controls; use `state_sender(&window)` for coalesced replaceable snapshots from workers. Keep messages and commands in ordered application queues. Use `keep-alive: true` only when the component itself or focus must survive. Keep existing `ListView` virtualization for large collections. See [rendering and state](docs/components/lazy/README.md) for queue limits and lifetime behavior.

For infinite scrolling and message feeds, retain loaded data, pagination cursors and loading flags outside row delegates. Virtualize rows through `ListView` and keep the scrolling container alive so its position is preserved. Trigger pagination separately from row initialization so recycling a visual row does not fetch its data again.

For content-width buttons use `SwagButton { flexible: true; }`. Regular text buttons keep 48px height and 22px side padding, including ghost; small buttons use 36px and 14px. `horizontal-padding` overrides the padding, and `stretch: true` allows filling the layout. Reuse this parameter instead of adding another button component.

## Jelly controls

Use the existing controls and their Jelly parameters rather than creating separate button, input or checkbox implementations. `SwagButton.kind: jelly` enables flexible width by default. `SwagInput.jelly` is inherited by textarea and masked inputs. `jelly-tabs` and `jelly-switcher` inherit their Liquid components and preserve selection, dragging, keyboard, cancellation and release behavior.

`jelly-color` sets the button/input/checkbox surface fill. `jelly-blur` defaults to 0px on those surfaces and to `SwagTheme.jelly-blur` (8px) on held tab indicators and switcher thumbs. Held indicators use 10% opacity, not 90% opacity. `jelly-strength` adjusts deformation; use values from 0 to 2. Preserve `animated: false`, disabled, read-only, focus and validation behavior.

Distinguish switcher taps from holding: taps hop across without enlarging the thumb; holding for `jelly-hold-delay` (120ms) starts gradual expansion. Buttons indent on click. Inputs bulge outward on hover and click, with a click wave; preserve dragging, release recoil and native selection. Jelly switchers respond to hover with a slight outward track deformation and an anchored elastic thumb.

Keep animation finite: pointer glow and deformation respond to state changes, the click wave stops after 760ms, and drag release settles within 980ms. Do not add an always-running timer or an unconditional `animation-tick()` binding. Keep backdrop blur localized and verify it with the FemtoVG preview rather than assuming a software snapshot proves blur.

## Animate any content

Wrap a component or an entire layout in `Animate`. It owns a separate transform and opacity layer; the child retains its own callbacks and layout. Define `from` and `to` using all `SwagMotion` fields: `opacity`, `x`, `y`, `scale-x`, `scale-y`, `rotation`. Scale 1 means unchanged. Set `duration`, `easing`, and optional `delay`.

```slint
import { Animate, SwagButton } from "@swagui";

export component SaveAction inherits Rectangle {
    width: 180px; height: 48px;
    effect := Animate {
        pointer-enabled: true;
        active: self.has-hover;
        from: { opacity: 1, x: 0px, y: 0px, scale-x: 1, scale-y: 1, rotation: 0deg };
        to: { opacity: 1, x: 0px, y: -2px, scale-x: 1.02, scale-y: 1.02, rotation: 0deg };
        SwagButton { text: "Save"; hover-effect: false; }
    }
}
```

Use `active` for a reversible state (hover, focus or pressed), or `play()`, `reverse()`, `stop()` for imperative control. `play()` restarts from 0. `stop()` freezes the current progress. `finished` signals completion. `progress` can drive custom child properties, such as a color mix or a reveal width. Native Slint `animate` remains available for other animatable properties.

`animated: false` disables a component's built-in transitions without disabling input or state changes. Buttons also expose `hover-effect`, `focus-effect`, `press-effect`; inputs expose `hover-effect` and `focus-effect`. Turn off the effect being replaced and bind `Animate.active` to the relevant state. `has-focus` and `pressed` are different states. Spinner/progress running modes are controlled by their existing `running`/`indeterminate` properties.

## Optional events

Use `SwagEvents` around a button, form, list, table, native component or whole window content. `Animate` inherits the same event API. An observer does not consume child clicks, text selection, keyboard shortcuts or scrolling. Give wrappers an explicit size or put their child in a layout so it provides layout constraints.

All subscription flags default to false. Enable only the groups required by a handler. `enabled: false` disconnects the observer. Pointer subscriptions share one window-event hook; geometry and input data use property-change trackers rather than polling timers. Debounce timers run only after `submit()` or an enabled automatic debounce trigger.

| Flag | Callbacks and state |
| --- | --- |
| `pointer-enabled` | `hover(bool)`, `has-hover`, `pressed`, `pointer` |
| `clicks-enabled` | `clicked(SwagPointer)`, `doubleClick`, `tripleClick`, alias `trippleClick` |
| `move-enabled` | `move(SwagPointer)`, alias `moving`; hover motion only |
| `tracking-enabled` | `tracking-started`, `tracking`, `tracking-ended`, `tracking-cancelled` |
| `focus-enabled` | `focus-changed(bool)`, `has-focus` for descendants |
| `keycap-enabled` | `keycap(KeyEvent)` for the focused descendant, including repeated keys; set `keycap-global: true` for window-wide observation |
| `change-enabled` | `change(string)` with current input text, including programmatic changes; `change-source` identifies the input |
| `selection-enabled` | `selection(SwagSelection)` including collapsed selections |
| `screen-enabled` | `onScreen(bool)`, `on-screen` |
| `lazy-screen-enabled` | `onLazyScreen(bool)`, `on-lazy-screen` |

The aliases are independent callbacks for the same event. Usually bind one spelling. Single clicks remain immediate; double and triple callbacks are additional notifications. `click-interval` defaults to 500ms and `click-distance` to 5px. A drag does not count as a click.

`SwagPointer` contains local `x/y`, `window-x/window-y`, `start-x/start-y`, `delta-x/delta-y`, clamped `progress-x/progress-y`, `pressed`, `button`, `modifiers`. Tracking continues outside the element while the pointer remains in the window and ends on release. Leaving the window or losing activation cancels it. Use the progress coordinates to draw a slider-like block while dragging over a button.

Selection offsets `start`, `end`, `anchor`, `cursor` are UTF-8 byte offsets, compatible with `SwagInput.set-selection`. `start-character/end-character` count Unicode scalar values, not grapheme clusters. The payload includes selected `text`, full `value`, direction, input `source`, input bounds, cursor/anchor coordinates and cursor height. `cursor-x/y` and `anchor-x/y` are relative to the wrapper; `window-cursor-x/y` are window coordinates. Read its geometry when positioning a formatting toolbar. Never split text at an arbitrary byte offset. Set `SwagInput.input-id` to distinguish fields. Source uses that ID, falling back to its label.

Choose lazy detection relative to the clipped viewport, which works for nested scroll areas and avoids maintaining a second grid index. `lazy-margin: 120px` adds a vertical preload margin. `lazy-percent: 25` adds 25% of viewport height. Margins add together. `lazy-once: true` is the cheaper default for loading an item once; set false for enter/leave notifications. Screen visibility is geometric intersection, not proof that another overlay has not covered the element.

Place observers inside repeated rows for dynamic collections. If an existing form observer gains or replaces input descendants, call `refresh()` after the update has reached the item tree to rebuild its input watchers.

For debounce, call `submit()` on each relevant action and handle `debounce`. `debounce-delay` defaults to 300ms. Repeated submissions replace the pending call. Zero delay executes immediately. `cancel-debounce()` cancels it. Alternatively set `debounce-enabled: true` to submit automatically on the enabled click, change and keycap events; still enable the event groups needed by the use case. Read the latest bound data in the callback.

## Tooltips

`SwagTheme.tooltip-delay` defaults to 500ms. Override `SwagButton.tooltip-delay` or put `SwagTooltipArea { text: "..."; delay: 0ms; }` inside another element for immediate display. For API hints use `SwagApiHint.delay`.

`freeze-show-on-move` defaults to true: movement restarts the delay and hides an already visible tooltip. Set false to show after the delay even while the pointer keeps moving. Configure the policy globally or per host. `SwagTooltip` is the visual content of a native `Tooltip`; configure timing on the host before the popup exists.

## Validate changes

Use `cargo check --workspace --all-features --locked --offline`, `cargo test --workspace --all-features --locked --offline`, `cargo fmt --all --check` and `git diff --check` as appropriate. Respect user limits on builds or testing. The gallery's software-renderer probes cover input, pointer interactions, themes and overlays. Keep new checks behavioral rather than matching source strings. Windows gallery builds need the existing 8 MiB main-thread stack setting in `examples/gallery/build.rs`.
