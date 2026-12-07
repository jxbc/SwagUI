# Scrolling and overlays

[SwagUI](../../../README.md)


To make your content scroll:

- Place the main content in one vertical layout inside `ScrollView`.
- Set `content-height` to at least the content's minimum height.
- Disable page-level horizontal scrolling when it is not needed.
- Place search suggestions and modals directly in the window, outside the scrolling content.

Example:

```slint
import { SwagTheme } from "@swagui";
import { ScrollView } from "std-widgets.slint";

export component ScrollExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";

    ScrollView {
        horizontal-scrollbar-policy: always-off;
        vertical-scrollbar-policy: as-needed;
        content-width: self.visible-width;
        content-height: max(self.visible-height, content.min-height);

        content := VerticalLayout {
            padding: 28px;
            spacing: 16px;
            alignment: start;

            for index in 20: Text {
                text: "Item " + (index + 1);
                color: SwagTheme.foreground;
            }
        }
    }
}
```
