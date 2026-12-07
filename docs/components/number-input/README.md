# Number input

[SwagUI](../../../README.md)


`SwagNumberInput` combines a numeric editor with decrease/increase buttons. It commits on Enter or focus loss and supports Up/Down. Invalid input restores the previous value; decimal commas are accepted.

| Property | Default |
| --- | --- |
| `value` | `0`, read/write |
| `minimum`, `maximum` | `0`, `100` |
| `step` | `1` |
| `decimals` | `0`, display precision from 0 to 8 |
| `enabled`, `read-only` | `true`, `false` |

Events: `edited(value: float)`, `accepted(value: float)` on Enter. Methods: `increment()`, `decrement()`.

```slint
import { SwagNumberInput } from "@swagui";

export component Quantity inherits VerticalLayout {
    SwagNumberInput { minimum: 0; maximum: 10; step: 0.5; decimals: 1; value: 2.5; }
}
```
