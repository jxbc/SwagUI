# Aligned layouts

[SwagUI](../../../README.md)


`SwagRow` aligns mixed-height controls vertically by their centers. It defaults to 12px spacing and content-sized children. Use inherited `alignment` to position the group:

```slint
import { SwagRow, SwagButton } from "@swagui";

export component Actions inherits SwagRow {
    alignment: end;
    SwagButton { text: "Cancel"; kind: ghost; }
    SwagButton { text: "Open file"; kind: blue; }
}
```

`SwagGrid` shares column tracks between `Row` elements. Wrap a grid item in `SwagCell` to center it within its cell, including controls with different fixed heights. `SwagGrid.gap` and `SwagRow.gap` default to 12px. The layouts add no background or border.

```slint
import { SwagGrid, SwagCell, SwagButton } from "@swagui";

export component Controls inherits SwagGrid {
    Row {
        SwagCell { SwagButton { text: "Small"; size: small; } }
        SwagCell { SwagButton { text: "Regular"; } }
    }
}
```
