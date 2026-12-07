# Navigation bar

[SwagUI](../../../README.md)


`SwagNavigationBar` is a floating island. Add buttons through `items: [SwagNavigationItem]`; each item has `id: string`, `text: string`, `icon: image`, and `disabled: bool`. Items can be added or removed at runtime.

| Property | Type | Default |
| --- | --- | --- |
| `items` | `[SwagNavigationItem]` | `[]` |
| `current-index` | `int`, read/write | `0` |
| `show-labels` | `bool` | `true` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |
| `item-width` | `length` | `80px`, or `48px` without labels |
| `gap` | `length` | `0px`, or `6px` without labels |

Event: `selected(index: int, id: string)`. Method: `choose(index: int)`. Disabled items and invalid indices are ignored. Setting `current-index` directly does not emit `selected`. Tab moves between enabled buttons; Enter and Space activate them. Keep `text` for accessible names when labels are hidden.

Place the bar at the bottom of its parent, after the page content:

```slint
import { SwagNavigationBar, MynaIcons } from "@swagui";

export component NavigationExample inherits Window {
    width: 480px;
    height: 640px;
    callback navigate(string);

    SwagNavigationBar {
        x: (parent.width - self.width) / 2;
        y: parent.height - self.height - 20px;
        items: [
            { id: "home", text: "Home", icon: MynaIcons.home },
            { id: "search", text: "Search", icon: MynaIcons.search },
            { id: "settings", text: "Settings", icon: MynaIcons.cog }
        ];
        selected(index, id) => { root.navigate(id); }
    }
}
```

Set `show-labels: false;` for icons only. The bar is 72px high with labels or 56px without them. The selection indicator slides between items; set `animated: false;` to switch immediately. Handle `selected` to switch pages or open a `SwagMenu`.
