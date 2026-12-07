# Lists

[SwagUI](../../../README.md)


`SwagList` uses a virtualized view. `items` contains `SwagListItem` records with `id`, `title`, `description`, `icon`, `meta`, and `disabled`. Omitted fields use empty values or `false`.

Properties: `current-index` (read/write, initially -1), `row-height` (64px), `enabled`. Events: `selected(index, id)` and `activated(index, id)` on double-click or Enter. Method: `choose(index)`. Up/Down and Home/End skip disabled rows.

```slint
import { SwagList } from "@swagui";

export component Projects inherits VerticalLayout {
    SwagList { height: 240px; items: [{ id: "ui", title: "SwagUI", description: "Component library" }, { id: "home", title: "Swag Home" }]; }
}
```
