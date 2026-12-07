# Radio buttons

[SwagUI](../../../README.md)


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
