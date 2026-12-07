# Code

[SwagUI](../../../README.md)


`SwagCode` displays selectable code with horizontal and vertical scrolling and a copy button.

| Property | Type | Default |
| --- | --- | --- |
| `code` | `string` | `""` |
| `language` | `string` | `"text"` |
| `title` | `string` | `""`, uses `language` |
| `viewport-height` | `length` | `220px` |
| `show-copy` | `bool` | `true` |

Use `copy()` to copy the entire snippet. `copied()` fires after copying.

```slint
import { SwagTheme, SwagCode } from "@swagui";

export component CodeExample inherits Window {
    preferred-width: 640px;
    preferred-height: 360px;
    background: SwagTheme.background;

    VerticalLayout {
        padding: 24px;
        alignment: start;

        SwagCode {
            title: "main.rs";
            language: "rust";
            viewport-height: 200px;
            code: "fn main() {\n    println!(\"Hello, SwagUI!\");\n}";
        }
    }
}
```

Set `language` to one of these values:

| Language | Values |
| --- | --- |
| Rust | `rust`, `rs` |
| Slint | `slint` |
| JSON | `json` |
| CSS | `css` |
| HTML | `html`, `htm` |
| JavaScript | `javascript`, `js` |
| TypeScript | `typescript`, `ts` |
| JSX and TSX | `jsx`, `tsx` |
| C++ | `cpp`, `c++`, `cxx` |
| Go | `go`, `golang` |

HTML `<style>` and `<script>` blocks use CSS and JavaScript highlighting. JSX and TSX support tags, attributes, and embedded expressions.

Language names are case-insensitive. Other values display plain code.
