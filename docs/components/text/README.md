# Typography

[SwagUI](../../../README.md)


`SwagText` inherits Slint's `Text` and applies the theme font, colors, and a text style.

| `kind: TextKind` | Size at the default theme font size | Weight |
| --- | --- | --- |
| `h1` | 40px | 700 |
| `h2` | 32px | 700 |
| `h3` | 28px | 600 |
| `h4` | 24px | 600 |
| `h5` | 20px | 600 |
| `h6` | 16px | 600 |
| `body` (default) | 15px | 400 |
| `caption` | 12px | 400 |

Sizes scale with `SwagTheme.font-size`. Captions use `SwagTheme.secondary`; other styles use `SwagTheme.foreground`. Text wraps by default. Override native `Text` properties such as `font-size`, `font-weight`, `color`, `horizontal-alignment`, `wrap`, and `overflow` as needed.

```slint
import { SwagText } from "@swagui";

export component Article inherits VerticalLayout {
    spacing: 12px;
    SwagText { kind: h1; text: "Project overview"; }
    SwagText { text: "Build your next interface."; }
    SwagText { kind: caption; text: "Updated today"; }
}
```

For sidebars and content columns, use Slint's `HorizontalLayout` or `GridLayout`. Set a fixed `width` on each sidebar and `horizontal-stretch: 1` on the content column.
