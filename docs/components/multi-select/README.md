# Multi-select

[SwagUI](../../../README.md)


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
