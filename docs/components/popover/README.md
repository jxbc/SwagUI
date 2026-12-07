# Popover

[SwagUI](../../../README.md)


`SwagPopover` displays child content in an anchored popup. Place it directly in the window and call `show-at(x, y)`. Escape, outside clicks, and `close()` dismiss it. Events: `opened()`, `closed()`. Properties: read-only `open`, `panel-width` (280px), `popup-max-height` (420px). Longer content scrolls.

```slint
import { SwagPopover, SwagInput } from "@swagui";

export component Editor inherits Window {
    details := SwagPopover {
        panel-width: 300px;
        SwagInput { label: "Project name"; }
    }
}
```
