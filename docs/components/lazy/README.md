# Rendering

[SwagUI](../../../README.md)


Lazy rendering is enabled by default. Configure each window through `SwagConfig`; use `balanced` with `lazy-rendering: false` for standard rendering:

| Property | Type | Default |
| --- | --- | --- |
| `performance-mode` | `PerformanceMode` | `balanced` |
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
| `enabled` | `bool` | Lazy rendering or Super performance | Enable viewport loading |
| `preload` | `length` | `SwagConfig.render-margin` | Vertical preload margin |
| `retain-margin` | `length` | `SwagConfig.render-retain-margin` | Extra unload margin after loading |
| `adaptive-preload` | `bool` | Super performance enabled | Predict scroll direction and stagger offscreen preparation |
| `estimated-height` | `length` | `0px` | Initial placeholder height |
| `keep-alive` | `bool` | `false` | Retain children after their first visit |
| `active` | `bool`, output | From viewport and configuration | Condition for creating children |

With `estimated-height: 0px`, content is created once to measure its height, then unloaded if offscreen. Supply an estimated height to defer that first creation until the section approaches the viewport; its measured size replaces the estimate. Offscreen sections retain their last measured height during resizing and are measured again when loaded. Initial estimates are approximate; the measured height replaces them when the section enters the preload region.

Bind values to a model outside the conditional content or use `state-key` to preserve editable values while unloading controls. Use `keep-alive: true` when the actual component must survive. The gallery supplies initial height estimates and state keys for its editable controls. All gallery sections use the default `keep-alive: false` to exercise unloading and recreation when scrolling. Its Lazy rendering switch changes `SwagConfig.lazy-rendering` at runtime. Lists, tables and trees continue to use their existing `ListView` virtualization.

For message feeds and infinite scrolling, keep the loaded items, pagination cursor and loading flags outside row delegates. Use `ListView` for the rows and trigger pagination separately from their `init` callbacks. Keep the scrolling container alive to preserve its position while its rows are virtualized. Recycling a row should reuse the existing model data, without fetching the same message again.

A loaded section remains active until it leaves `preload + retain-margin`, preventing repeated creation around the loading boundary. Set `retain-margin: 0px` for a single load/unload threshold. This buffer does not retain sections permanently.

## Super performance

```rust
config.set_performance_mode(swag_ui::PerformanceMode::SuperPerformance);
```

Super performance works by itself, including when the Lazy rendering switch is off. It unloads offscreen `SwagLazy` content, predicts scrolling, staggers preparation, reuses rendered sections, and releases offscreen chart geometry. Both switches remain independent; Super performance does not change `lazy-rendering`. The preload and retention defaults remain `200px` and `100px`. Explicit margins and `keep-alive` keep their configured values. A section can opt out of unloading with `enabled: false`, out of prediction and staggering with `adaptive-preload: false`, and out of layer caching with `cache-rendering-hint: false`.

The patched FemtoVG renderer shares an 8 MiB budget for hinted layer textures within each window. It evicts older layers that have not been used by the current frame and renders directly when the budget cannot fit another layer. Offscreen layers are released, active backdrop blur bypasses layer caching, and sides larger than 4096 physical pixels render directly. The budget excludes window framebuffers, font/image textures, mandatory compositing targets and driver allocations. Caching trades bounded GPU memory for less repeated drawing; it does not guarantee a smaller total application working set. Other renderers apply their own caching behavior. Downstream workspaces must enable the [renderer patch](../../guides/jelly/README.md#renderer-patch) to receive these FemtoVG changes.

The renderer also caches fitted paths and rectangle geometry. The Jelly fill, stroke and backdrop mask reuse fitted contour geometry until its inputs change. This renderer optimization applies in both performance modes.

Prediction adds up to `600px` in the direction of movement, then removes that extra lead after scrolling has been idle for `120ms`. Visible sections activate immediately. Offscreen preparation admits at most two activations in each `16ms` interval, nearest first; queued sections that move out of range are skipped. This limits activation batches, not the duration of an individual component constructor. Use row/group boundaries for expensive sections. The gallery virtualizes 28 additional rows in Super performance; their state keys remain stable when unloaded.

Charts use immutable numeric snapshots with point objects computed on demand. Labels, exact values, selection and peaks are preserved. Jelly, blur and animation settings remain independent. Set `PerformanceMode::Balanced` to restore the normal defaults. The gallery has a Super performance switch in its header.

## State without mounted controls

`state-key` stores editable values in `SwagState`, independently of the component lifetime. Keys must be unique within a window and stable when rows move; use a record ID rather than its list index. State remains in memory until removed or the window is destroyed. It is not saved across application restarts.

```slint
import { SwagLazy, SwagInput } from "@swagui";

section := SwagLazy {
    estimated-height: 48px;
    if section.active: SwagInput {
        state-key: "project.name";
        text: "SwagUI";
    }
}
```

| Components | `SwagFormValue` fields |
| --- | --- |
| `SwagInput`, `SwagTextArea` | `value`: text |
| `SwagMaskedInput` | `value`: unformatted text |
| `SwagKeyCodeInput` | `values`: code cells |
| Checkboxes, radio buttons, switchers, `SwagChip`, `SwagCollapse` | `checked`: checked, selected or expanded |
| `SwagTabs`, `SwagRadioGroup` | `number`: current index |
| `SwagSelect`, `SwagMultiSelect` | `values`: selected option strings |
| `SwagSlider`, `SwagNumberInput` | `number`: numeric value |
| `SwagDatePicker` | `values`: year, month and day as strings |
| `SwagTimePicker` | `number`: minutes since midnight |

Use either `state-key` or an external two-way binding as the source of the editable value. Focus, pointer gestures and open popups are not restored. Large datasets, pagination and background tasks belong in the application model, outside the conditional component.

| `SwagState` operation | Purpose |
| --- | --- |
| `contains(key)` | Check whether a value exists |
| `get(key)` | Read a `SwagFormValue` |
| `set(key, value)` | Replace one value |
| `update(values)` | Update entries using each value's `name` as its key |
| `remove(key)` | Release one saved value |
| `clear()` | Release all saved values |

Each key has its own change notification. Updating an unmounted control stores its latest value without recreating it. Repeated updates replace the previous value rather than accumulating a queue of snapshots. Equal values, including equal option lists from different models, do not notify subscribers. Lists are saved as independent snapshots. Active controls observe their own keys; unrelated updates do not invalidate them.

From a worker, deliver data through Slint's event loop. Construct Slint values inside the callback:

```rust
use slint::ComponentHandle;

let weak = window.as_weak();
std::thread::spawn(move || {
    let name = String::from("SwagUI");
    weak.upgrade_in_event_loop(move |window| {
        window.global::<swag_ui::SwagState>().invoke_set(
            "project.name".into(),
            swag_ui::SwagFormValue {
                value: name.into(),
                ..Default::default()
            },
        );
    }).unwrap();
});
```

Keep one application task for a data source rather than starting a task from every recreated row. State updates do not run component click or text-edit callbacks. Models used by charts and virtualized lists remain the application source of truth.

## Coalesced worker updates

Create one sender per window and clone it into workers:

```rust
let sender = swag_ui::state_sender(&window);
std::thread::spawn(move || {
    sender.send(swag_ui::SwagStateUpdate {
        key: "project.name".into(),
        value: String::from("SwagUI"),
        ..Default::default()
    }).unwrap();
});
```

`SwagStateUpdate` has `key: String`, `value: String`, `checked: bool`, `number: f32` and `values: Vec<String>`. It represents a complete replaceable value, with the same value-field mapping as the table above. Repeated keys keep the latest pending snapshot. A burst schedules one event-loop delivery and flushes after `16ms`; Slint values are constructed on the UI thread. Foreground `SwagState.set/update` remain immediate.

The queue accepts at most 4096 distinct keys and 4 MiB of pending payload and string/vector capacity, excluding map bookkeeping. Replacing an existing key does not consume another slot. `send()` returns `SwagStateSendError` for an empty key, a full queue, a closed receiver or an unavailable event loop. Pending data is discarded when its receiving window disappears. Keep authoritative data outside this delivery queue and handle send errors.

Use this sender for replaceable state snapshots. Preserve messages, transactions and commands in an ordered application queue; they must not be reduced to the last event for a key.
