# Drawer and bottom sheet

[SwagUI](../../../README.md)


Place `SwagDrawer` or `SwagBottomSheet` after the window's main content. Bind `open` to application state and put content inside. Both animate in and out and close with Escape, the close icon, or a backdrop click.

| Property | Default |
| --- | --- |
| `open` | `false`, read/write |
| `title` | `""` |
| `edge` | `right`; `left`, `right`, or `bottom` |
| `panel-extent` | `360px`, width for side drawers or height for sheets |
| `panel-width` | Window width for bottom sheets, otherwise `panel-extent`; fitted to the window |
| `fit-content` | `true` for bottom sheets, `false` for side drawers |
| `flush` | `true`; attach to the edge without a border or corner radius |
| `edge-gap` | `0px` when flush, otherwise `12px` |
| `outline-color` | Theme border; 45% of its opacity for bottom sheets |
| `animated` | `true` |
| `dismiss-on-backdrop` | `true` |

`SwagBottomSheet` sets `edge: bottom`. Events: `opened()`, `closed()` when `open` changes. Method: `close()`.

Sheets fit their content and scroll when it exceeds the available height. Set `fit-content: false` to use `panel-extent` as a fixed height. Read-only `panel-height`, `actual-panel-width`, and `panel-y` expose the panel geometry.

```slint
SwagBottomSheet { title: "Playback"; panel-width: 480px; SwagInput { compact: true; placeholder: "Search"; } }
```

Set `flush: false` for a floating panel with rounded corners and a border.

Bottom sheets with a custom `panel-width` stay centered against the bottom edge.

```slint
import { SwagDrawer, SwagInput } from "@swagui";

export component Details inherits Window {
    in-out property <bool> details-open: false;
    SwagDrawer { title: "Project"; open <=> root.details-open; SwagInput { label: "Name"; } }
}
```
