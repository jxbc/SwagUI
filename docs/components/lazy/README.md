# Rendering

[SwagUI](../../../README.md)


Lazy rendering is enabled by default. Configure each window through `SwagConfig`; set `lazy-rendering` to false for standard rendering:

| Property | Type | Default |
| --- | --- | --- |
| `lazy-rendering` | `bool` | `true` |
| `render-margin` | `length` | `200px` |
| `render-retain-margin` | `length` | `100px` |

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
| `retain-margin` | `length` | `SwagConfig.render-retain-margin` | Extra unload margin after loading |
| `estimated-height` | `length` | `0px` | Initial placeholder height |
| `keep-alive` | `bool` | `false` | Retain children after their first visit |
| `active` | `bool`, output | From viewport and configuration | Condition for creating children |

With `estimated-height: 0px`, content is created once to measure its height, then unloaded if offscreen. Supply an estimated height to defer that first creation until the section approaches the viewport; its measured size replaces the estimate. Offscreen sections retain their last measured height during resizing and are measured again when loaded. Initial estimates are approximate; the measured height replaces them when the section enters the preload region.

Unloaded controls lose their local state. Bind values to a model or properties outside the conditional content, or set `keep-alive: true` for forms and controls that should retain their state and focus. The gallery supplies initial height estimates. All gallery sections use the default `keep-alive: false` to exercise unloading and recreation when scrolling. Demo values stored inside unloaded sections reset. Its Lazy rendering switch changes `SwagConfig.lazy-rendering` at runtime. Lists, tables and trees continue to use their existing `ListView` virtualization.

For message feeds and infinite scrolling, keep the loaded items, pagination cursor and loading flags outside row delegates. Use `ListView` for the rows and trigger pagination separately from their `init` callbacks. Keep the scrolling container alive to preserve its position while its rows are virtualized. Recycling a row should reuse the existing model data, without fetching the same message again.

A loaded section remains active until it leaves `preload + retain-margin`, preventing repeated creation around the loading boundary. Set `retain-margin: 0px` for a single load/unload threshold. This buffer does not retain sections permanently.
