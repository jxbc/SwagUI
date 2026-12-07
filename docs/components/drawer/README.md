# Drawer and bottom sheet

[SwagUI](../../../README.md)


Place `SwagDrawer` or `SwagBottomSheet` after the window's main content. Bind `open` to application state and put content inside. Both animate in and out and close with Escape, the close icon, or a backdrop click.

| Property | Default |
| --- | --- |
| `open` | `false`, read/write |
| `title` | `""` |
| `edge` | `right`; `left`, `right`, or `bottom` |
| `panel-extent` | `360px`, width for side drawers or height for sheets |
| `dismiss-on-backdrop` | `true` |

`SwagBottomSheet` sets `edge: bottom`. Events: `opened()`, `closed()` when `open` changes. Method: `close()`.

```slint
import { SwagDrawer, SwagInput } from "@swagui";

export component Details inherits Window {
    in-out property <bool> details-open: false;
    SwagDrawer { title: "Project"; open <=> root.details-open; SwagInput { label: "Name"; } }
}
```
