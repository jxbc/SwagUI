# Sliders

[SwagUI](../../../README.md)


`SwagSlider` and `liquid-slider` support pointer dragging, keyboard arrows, Home/End, and accessibility actions.

| Property | Default |
| --- | --- |
| `value` | `0`, read/write |
| `minimum`, `maximum` | `0`, `100` |
| `step` | `1`; use `0` for continuous movement |
| `enabled` | `true` |
| `label` | `""`, accessible name |
| `dragging`, `has-focus` | Read only |

Events: `edited(value: float)` during interaction and `accepted(value: float)` after release or a keyboard adjustment. Methods: `increment()`, `decrement()`. Programmatic value changes do not emit these events.

```slint
import { SwagSlider, liquid-slider } from "@swagui";

export component Sliders inherits VerticalLayout {
    in-out property <float> volume: 50;
    SwagSlider { label: "Volume"; value <=> root.volume; }
    liquid-slider { label: "Brightness"; value: 65; step: 0; }
}
```
