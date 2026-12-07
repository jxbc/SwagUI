# Tabs

[SwagUI](../../../README.md)


`SwagTabs` selects a value. Your application provides the content for each tab.

| Property | Type | Default |
| --- | --- | --- |
| `tabs` | `[string]` | `["Overview", "Activity", "Settings"]` |
| `current-index` | `int`, read/write | `0` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |
| `scale` | `float` | `1` |

Event: `selected(index: int)`. Indices start at zero. Setting `current-index` programmatically changes the selection without emitting a user selection event.

```slint
import { SwagTheme, SwagTabs } from "@swagui";

export component TabExample inherits VerticalLayout {
    spacing: 16px;

    navigation := SwagTabs {
        tabs: ["Overview", "Activity", "Settings"];
        animated: true;
    }

    Text {
        text: navigation.tabs[navigation.current-index];
        color: SwagTheme.foreground;
    }
}
```

Tabs have equal widths, and the indicator follows size changes. Left and Right switch tabs; Home and End select the first and last tab.

### Liquid tabs

`liquid-tabs` uses a frosted track and an elastic sliding indicator. Pressing a tab slightly compresses the track and brightens the indicator. Drag the indicator freely along the bar; it follows the pointer continuously while the current content stays selected. Pulling vertically or past the ends elastically stretches it. Release to snap to the nearest tab and emit `selected(index)` once. A click also selects on release. Cancelling a gesture keeps the original selection. The read-only `dragging` property reports an active drag.

It shares `tabs`, `current-index`, `enabled`, `animated`, `scale`, and `selected(index: int)` with `SwagTabs`. `scale` changes the height, padding, label size, and deformation; `width` controls the overall width. Its minimum scale is `0.1`.

```slint
import { liquid-tabs } from "@swagui";

export component LiquidTabsExample inherits VerticalLayout {
    liquid-tabs {
        tabs: ["Wi-Fi", "Bluetooth", "Mobile"];
        current-index: 0;
        scale: 0.9;
        selected(index) => { debug(index); }
    }
}
```

[Jelly style](../../guides/jelly/README.md)
