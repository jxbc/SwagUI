# Select

[SwagUI](../../../README.md)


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
