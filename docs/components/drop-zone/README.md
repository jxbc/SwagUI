# Drag and drop

[SwagUI](../../../README.md)


`SwagDropZone` accepts dragged files and opens the file picker when clicked or activated with Enter or Space.

| Property | Type | Default |
| --- | --- | --- |
| `files` | `[string]`, read/write | `[]` |
| `selection-label` | `string`, output | `""` |
| `multiple` | `bool` | `true` |
| `enabled` | `bool` | `true` |
| `has-drag` | `bool`, output | `false` |
| `height` | `length` | `164px` |

Event: `files-selected(paths: [string])`. Methods: `browse()`, `clear()`, `receive(paths: [string])`. With `multiple: false;`, only the first dropped file is selected.

```slint
import { SwagTheme, SwagFileButton, SwagDropZone } from "@swagui";

export component FileExample inherits Window {
    preferred-width: 640px;
    preferred-height: 340px;
    background: SwagTheme.background;
    callback files-picked([string]);

    VerticalLayout {
        padding: 24px;
        spacing: 16px;
        alignment: start;

        SwagFileButton {
            multiple: true;
            size: small;
            files-selected(paths) => { root.files-picked(paths); }
        }
        SwagDropZone {
            files-selected(paths) => { root.files-picked(paths); }
        }
    }
}
```
