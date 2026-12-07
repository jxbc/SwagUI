# Form data

[SwagUI](../../../README.md)


Wrap a form in `FormData` and give controls a `name`. `collect()` returns a fresh `SwagFormData` snapshot; `submit()` also emits `submitted(data)`. The `data` property holds the last collected snapshot. Collection adds no visual styling or polling.

```slint
import { FormData, SwagFormData, SwagInput, switcher, SwagButton } from "@swagui";

export component Preferences inherits Rectangle {
    callback saved(SwagFormData);
    form := FormData {
        name: "connection";
        VerticalLayout {
            spacing: 12px;
            SwagInput { name: "host"; label: "Host"; }
            switcher { name: "proxy"; text: "Proxy"; }
            SwagButton { text: "Save"; clicked => { form.submit(); } }
        }
        submitted(data) => { root.saved(data); }
    }
}
```

The result contains the form's `name` and a `fields` model. Each `SwagFormValue` has `name`, `kind`, string `value`, typed `checked`/`number`/`values`, and `enabled`. Use the payload matching its kind: `checked` for booleans, `number` for numeric controls, `values` for multiple selections and files. Masked input returns its unformatted value; date/time values use `YYYY-MM-DD` and `HH:MM`.

Named inputs, textarea, passwords, masked/code inputs, checkboxes, radio groups, switchers, selects, sliders, numeric controls, date/time pickers, file controls and chips participate automatically. `SwagInput.input-id` is also accepted as a field name. Empty names are omitted. Disabled fields are included by default; set `include-disabled: false` to exclude them. Nested `FormData` containers collect separately. Repeated names remain separate records.

In Rust, use `data.field("host")` to retrieve the first matching field. For a custom control, place a nonvisual `FormField { name: "custom"; value: custom.value; }` inside its rectangle or directly inside `FormData`, beside its layout.
