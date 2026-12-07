# TreeView

[SwagUI](../../../README.md)


`SwagTreeView.nodes` is a flat model of `SwagTreeNode`: `id`, `parent-id`, `title`, `icon`, and `disabled`. Use unique, nonempty IDs. An empty `parent-id` makes a root node. Nodes with a missing parent are displayed at the root.

Properties: `current-id` and `expanded-ids` (read/write), `visible-count` (read only), `row-height` (40px), `enabled`. Methods: `expand(id)`, `collapse(id)`, `toggle(id)`.

Events: `selected(id)`, `activated(id)`, `expanded(id, open)`. Up/Down and Home/End navigate; Left/Right collapse, expand, or move between parent and child. Double-clicking a branch toggles it; Enter or double-clicking a leaf activates it.

```slint
import { SwagTreeView } from "@swagui";

export component Workspace inherits VerticalLayout {
    SwagTreeView {
        expanded-ids: ["src"];
        nodes: [{ id: "src", title: "src" }, { id: "lib", parent-id: "src", title: "lib.rs" }];
    }
}
```
