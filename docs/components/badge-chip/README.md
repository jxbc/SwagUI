# Badges and chips

[SwagUI](../../../README.md)


`SwagBadge` shows a `text` label using an `AlertKind`: `neutral`, `info`, `success`, `warning`, or `danger`. Set `dot: true` for a small status dot.

`SwagChip` takes `text`, `icon`, `selected` (read/write), `selectable` (true), `dismissible` (false), and `enabled` (true). Events: `clicked()`, `toggled(selected: bool)`, `dismissed()`. Remove dismissed chips from the application's model or conditional layout.

```slint
import { SwagBadge, SwagChip } from "@swagui";

export component Labels inherits HorizontalLayout {
    SwagBadge { text: "Online"; kind: success; }
    SwagChip { text: "Rust"; selected: true; }
}
```
