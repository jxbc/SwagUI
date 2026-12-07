# Masked input

[SwagUI](../../../README.md)


`SwagMaskedInput` inherits `SwagInput` and keeps raw digits separate from formatted text.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `mask` | `string` | `"XXX-XXX-XXX"` | Each `X` is a digit position |
| `value` | `string`, read/write | `""` | Raw digits without separators |
| `text` | `string` | — | Formatted display value |
| `complete` | `bool`, output | `false` | Whether every `X` is filled |
| `placeholder` | `string` | The mask | Text shown when empty |

The base input's `label`, `enabled`, `read-only`, `error`, `icon`, and sizing properties are also available.

| Event | Purpose |
| --- | --- |
| `value-edited(value: string)` | User changed the raw digits |
| `completed(value: string)` | The value changed and the mask is complete |

```slint
import { SwagMaskedInput } from "@swagui";

export component MaskExample inherits VerticalLayout {
    in-out property <string> phone;
    out property <bool> phone-complete: phone-input.complete;

    phone-input := SwagMaskedInput {
        label: "Phone number";
        mask: "XXX XXX XXXX";
        value <=> root.phone;
    }
}
```

Use `value` for programmatic updates and submitted data, and `value-edited` for user changes. Do not replace the inherited `edited` or `key-pressed` handlers; the mask uses them.

| Mask | Display | `value` |
| --- | --- | --- |
| `XXX-XXX-XXX` | `123-456-789` | `123456789` |
| `XXX XXX XXX` | `123 456 789` | `123456789` |
| `(XXX) XXX-XXXX` | `(123) 456-7890` | `1234567890` |

The number of `X` characters sets the maximum length. Invalid characters and excess digits are discarded. Separators appear as the value fills in; Backspace and Delete work across separators.

Use `X` and nonnumeric separators. Fixed country-code digits in the mask are not supported; keep such prefixes separately. `complete` checks filled positions, not whether a phone number exists. An empty mask produces an empty value and `complete: false`.
