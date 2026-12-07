# Textarea

[SwagUI](../../../README.md)


`SwagTextArea` inherits `SwagInput` with `multiline: true`. It wraps text, scrolls internally, and keeps the cursor in view while typing.

Use the same `label`, `text`, `placeholder`, `error`, `enabled`, and `read-only` properties. Set `field-height` to change its height. Handle `edited(text: string)` for changes; Enter inserts a line break.

```slint
import { SwagTextArea } from "@swagui";

export component TextareaExample inherits VerticalLayout {
    SwagTextArea {
        label: "Message";
        placeholder: "Write a message";
        field-height: 180px;
    }
}
```
