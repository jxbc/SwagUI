# Switchers

[SwagUI](../../../README.md)


| Component | Style |
| --- | --- |
| `mi-switcher` | HyperOS |
| `android-switcher` | Android |
| `ios-switcher` | iOS |
| `switcher` | Swag |
| `liquid-switcher` | Frosted glass with elastic dragging |
| `jelly-switcher` | Liquid base with a translucent enlarged held thumb and spring release |

All five components share the same API.

| Property | Type | Default |
| --- | --- | --- |
| `scale` | `float` | `1` |
| `checked` | `bool`, read/write | `false` |
| `text` | `string` | `""` |
| `enabled` | `bool` | `true` |
| `has-focus` | `bool`, output | `false` |

`scale` is a `float`, defaults to `1`, and scales the track, thumb, label, spacing, borders, and Liquid deformation together. Use `0.75` for 75% size or `1.5` for 150%. Values below `0.1` use `0.1`.

Event: `toggled(checked: bool)`. Method: `activate()`. Tab focuses a switch; Space or Enter toggles it. Regular switches toggle on press.

`liquid-switcher` supports clicking and dragging in any direction. Its thumb stays anchored inside the track while its surface stretches with the drag. On press, the track compresses slightly and the thumb grows and immediately brightens beyond its normal On color. Both return smoothly after release. The translucent track and thumb use background blur and brighten when switched on. Release past the track midpoint to switch states; a shorter drag returns it to its previous side. Its read-only `dragging` property is `true` during a drag.

```slint
import { mi-switcher, android-switcher, ios-switcher, switcher, liquid-switcher } from "@swagui";

export component SwitcherExample inherits VerticalLayout {
    in-out property <bool> notifications: true;
    spacing: 12px;

    switcher {
        text: "Notifications";
        checked <=> root.notifications;
        toggled(checked) => { debug(checked); }
    }
    mi-switcher { text: "Wi-Fi"; checked: true; }
    android-switcher { text: "Bluetooth"; }
    ios-switcher { text: "Airplane mode"; }
    liquid-switcher { text: "Sync"; checked: true; scale: 0.8; }
}
```

[Jelly style](../../guides/jelly/README.md)
