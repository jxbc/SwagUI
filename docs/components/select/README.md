# Select

[SwagUI](../../../README.md)


`SwagSelect` opens a scrollable dropdown above the page content.

| Property | Type | Default |
| --- | --- | --- |
| `label` | `string` | `""` |
| `compact` | `bool` | `false`; 36px height and 14px text when enabled |
| `rounded`, `leading-chevron` | `bool` | Follow `compact` |
| `jelly` | `bool` | `false` |
| `field-height` | `length` | 36px compact, otherwise theme control height |
| `font-size` | `length` | 14px compact, otherwise theme font size |
| `horizontal-padding` | `length` | 12px compact, otherwise 17px |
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
SwagSelect { compact: true; options: ["GPT 6.3 Astra (High)", "GPT 6.1 Sol (Extra High)"]; current-index: 0; }
SwagSelect { compact: true; jelly: true; options: ["Rust", "Slint"]; current-index: 0; }
```

Jelly selects accept `jelly-color`, `jelly-blur`, and `jelly-strength`. `SwagMultiSelect` inherits these properties.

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
