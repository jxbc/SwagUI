# Tooltip

[SwagUI](../../../README.md)


Hover gallery examples to see the component name, import, key parameters, events, and methods. API hints include inherited members. Set `api-help: false` to hide a component's API hint, or `api-name` to describe the component opened by a trigger.

`SwagTheme.tooltip-delay` defaults to 500ms. Override `SwagButton.tooltip-delay` or `SwagApiHint.delay`; 0ms shows immediately. `freeze-show-on-move` defaults to `true`: movement hides the tooltip and restarts the delay. Set it to `false` on the host to show after the delay even while moving. Configure the policy globally with `SwagTheme.freeze-show-on-move`.

For a simple tooltip on any element, add `SwagTooltipArea { text: "Connected"; delay: 500ms; }` inside it. This host configures timing before the popup is created. `SwagTooltip` remains the visual content for custom native `Tooltip` layouts.

Set `tooltip` on `SwagButton`, including icon and file buttons:

```slint
import { SwagButton, MynaIcons } from "@swagui";

export component Help inherits HorizontalLayout {
    SwagButton { text: "Information"; icon: MynaIcons.info-circle; compact: true; tooltip: "Project information"; }
}
```

For other elements, add `Tooltip` after the content and place `SwagTooltip` in a layout:

```slint
import { SwagTooltip } from "@swagui";

export component Status inherits Rectangle {
    width: 32px; height: 32px;
    Tooltip { HorizontalLayout { SwagTooltip { text: "Connected"; } } }
}
```

For a detailed tooltip, use `title`, `text`, `usage`, `parameters`, `events`, and `methods`. Empty sections are hidden.

```slint
import { SwagTooltip } from "@swagui";

export component Help inherits Rectangle {
    width: 160px; height: 36px;
    Tooltip {
        HorizontalLayout {
            SwagTooltip {
                title: "SwagButton";
                usage: "SwagButton { text: \"Save\"; kind: blue; }";
                parameters: "enabled: bool\nloading: bool";
                events: "clicked()";
                methods: "focus-from-keyboard()";
            }
        }
    }
}
```
