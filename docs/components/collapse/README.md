# Collapse

[SwagUI](../../../README.md)


`SwagCollapse` expands arbitrary child content.

| Property | Type | Default |
| --- | --- | --- |
| `title` | `string` | `""` |
| `icon` | `image` | Empty image |
| `expanded` | `bool`, read/write | `false` |
| `enabled` | `bool` | `true` |
| `animated` | `bool` | `true` |

Event: `toggled(expanded: bool)` whenever `expanded` changes. Method: `toggle()`. Click the header or use Enter and Space. Collapsed content is excluded from keyboard navigation.

```slint
import { SwagCollapse, SwagInput, MynaIcons } from "@swagui";

export component ProjectDetails inherits VerticalLayout {
    SwagCollapse {
        title: "Project";
        icon: MynaIcons.folder;
        expanded: true;
        SwagInput { label: "Name"; text: "SwagUI"; }
        SwagInput { label: "Website"; placeholder: "https://"; }
    }
}
```
