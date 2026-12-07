# Checkboxes

[SwagUI](../../../README.md)


`SwagCheckBox` toggles a boolean value.

| Property | Type | Default |
| --- | --- | --- |
| `text` | `string` | `""` |
| `checked` | `bool`, read/write | `false` |
| `enabled` | `bool` | `true` |
| `has-focus` | `bool`, output | `false` |

Event: `toggled(checked: bool)`. Method: `activate()`. Space and Enter toggle the focused checkbox.

```slint
import { SwagCheckBox } from "@swagui";

export component CheckboxExample inherits VerticalLayout {
    in-out property <bool> remember-me: true;

    SwagCheckBox {
        text: "Remember me";
        checked <=> root.remember-me;
    }
}
```

[Jelly style](../../guides/jelly/README.md)
