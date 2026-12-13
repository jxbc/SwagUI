# Date and time

[SwagUI](../../../README.md)


`SwagDatePicker.value` is a read/write `SwagDate` with `year`, `month` (1–12), and `day`. It defaults to today's date. `minimum` and `maximum` limit selection and clamp the value; supported years are 1–9999.

| Parameter | Default | Purpose |
| --- | --- | --- |
| `highlight-today` | `false` | Outline today's date. |
| `disable-past` | `false` | Disable dates before today and clamp past values to today or `minimum`, whichever is later. |

Today uses the local system date and refreshes when opening the calendar or choosing a date. `maximum` still limits selection.

Click to open the calendar. Use the header arrows or Page Up/Down for months, arrow keys for days, and Enter to select. Events: `selected(date: SwagDate)`, `opened()`, `closed()`. Methods: `show()`, `close()`, `choose(date)`.

`SwagTimePicker.value` is a read/write `SwagTime` with `hour` (0–23) and `minute` (0–59). It defaults to the current time. Set `minute-step` (default 1) for minute increments. Events: `selected(time: SwagTime)`, `opened()`, `closed()`. Methods: `show()`, `close()`, `confirm()`.

Both pickers support `enabled`, outside-click dismissal, and Escape. Set `size: small` for a compact 36px opening button; `size: regular` is the default. You can also set `width` and `height`.

```slint
import { SwagDatePicker, SwagTimePicker } from "@swagui";

export component Schedule inherits HorizontalLayout {
    SwagDatePicker { size: small; highlight-today: true; disable-past: true; }
    SwagTimePicker { size: small; value: { hour: 10, minute: 30 }; minute-step: 1; }
}
```
