# Menus

[SwagUI](../../../README.md)

`SwagSideMenu` displays compact navigation with expanding submenus. Set `jelly: true` for elastic surfaces.

| Property | Type | Default |
| --- | --- | --- |
| `items` | `[SwagMenuGroup]` | `[]` |
| `current-id`, `expanded-id` | `string`, read/write | `""` |
| `enabled`, `animated` | `bool` | `true` |
| `jelly` | `bool` | `false` |

`SwagMenuGroup`: `id`, `text`, `icon`, `disabled`, `items: [SwagMenuItem]`. Groups have one level of submenu items. Events: `selected(id)`, `toggled(expanded-id)`. `choose(group-index, child-index)` activates a child; use `-1` for the group. Disabled entries do not activate.

```slint
import { SwagSideMenu, MynaIcons } from "@swagui";

SwagSideMenu {
    width: 180px;
    expanded-id: "basketball";
    current-id: "nba";
    items: [
        { id: "football", text: "Футбол", icon: MynaIcons.flag },
        { id: "basketball", text: "Баскетбол", icon: MynaIcons.activity, items: [{ id: "nba", text: "NBA" }, { id: "euroleague", text: "Евролига" }] }
    ];
}
```


`SwagMenu.items` is a model of `SwagMenuItem` values:

| Field | Type | Default |
| --- | --- | --- |
| `id`, `text`, `shortcut` | `string` | `""` |
| `icon` | `image` | Empty image |
| `disabled`, `separator`, `destructive` | `bool` | `false` |

Place `SwagMenu` directly inside the window. `show-at(x, y)` opens it at window coordinates. `close()` dismisses it; `choose(index)` activates an enabled action. `open` is read only. Events: `triggered(index: int, id: string)`, `opened()`, `closed()`.

The menu supports Up/Down, Home/End, Enter/Space, Escape, and outside clicks. Separators and disabled items are skipped. `shortcut` displays a label; the application handles the actual shortcut. Customize `menu-width` (240px) and `popup-max-height` (360px).

```slint
import { SwagButton, SwagMenu } from "@swagui";

export component Actions inherits Window {
    SwagButton {
        text: "Actions";
        clicked => { menu.show-at(self.absolute-position.x, self.absolute-position.y + self.height + 8px); }
    }
    menu := SwagMenu {
        items: [{ id: "open", text: "Open" }, { separator: true }, { id: "delete", text: "Delete", destructive: true }];
        triggered(index, id) => { root.action(id); }
    }
    callback action(string);
}
```

`SwagContextMenu` wraps content and opens a styled `SwagMenu` on right-click, the Menu key, or Shift+F10. It supports the same items, icons, shortcuts, separators, and destructive actions. Properties: `enabled`, `menu-width`, `popup-max-height`, and read-only `open`. Methods: `show-at(x, y)` with local coordinates and `close()`. Events: `triggered(index, id)`, `opened()`, `closed()`. Left-clicks still reach the content.

```slint
import { SwagContextMenu } from "@swagui";

export component Files inherits Rectangle {
    SwagContextMenu {
        items: [{ id: "rename", text: "Rename" }, { id: "delete", text: "Delete", destructive: true }];
        Rectangle { background: #202024; }
    }
}
```
