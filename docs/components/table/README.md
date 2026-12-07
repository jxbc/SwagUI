# Tables

[SwagUI](../../../README.md)


`SwagTable` takes `columns: [string]` and `rows: [SwagTableRow]`. Each row contains `id: string` and `cells: [string]`. Rows are virtualized.

| Property | Default |
| --- | --- |
| `current-index` | `-1`, read/write, index in the original `rows` model |
| `sort-column`, `sort-ascending` | `-1`, `true`, read/write |
| `sortable`, `sort-locally` | `true` |
| `row-height` | `44px` |
| `enabled` | `true` |

Click a header to sort. Numbers sort numerically before text; text is case-insensitive. Selection indices still refer to the original model after sorting. Set `sort-locally: false` to handle ordering in the application.

Events: `selected(index, id)`, `activated(index, id)`, `sort-changed(column, ascending)`, `row-right-clicked(index, id, position)`. The right-click event fires on right press, reports the source row and table-local position, and preserves the current selection. `row-order` exposes the displayed source indices. Methods: `choose(index)`, `sort-by(column, ascending)`. Up/Down and Home/End navigate visible order; Enter activates the selected row.

The table tracks row additions/removals, replaced rows and changes inside the sorted column's cell model. Mutate `VecModel` with its notifying methods, or emit the corresponding notifications from a custom model; the rows model does not need to be reassigned.

```slint
import { SwagTable } from "@swagui";

export component Projects inherits VerticalLayout {
    SwagTable {
        columns: ["Project", "Stars"];
        rows: [{ id: "ui", cells: ["SwagUI", "120"] }, { id: "home", cells: ["Swag Home", "24"] }];
    }
}
```
