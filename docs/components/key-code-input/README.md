# Key-code-input

[SwagUI](../../../README.md)


`SwagKeyCodeInput` creates separate input cells and collects their values.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Group label |
| `count` | `int` | `3` | Number of cells |
| `mode` | `CodeInputMode` | `number` | Allowed characters |
| `enabled` | `bool` | `true` | Whether the group is enabled |
| `value` | `string`, output | `""` | Combined cell values |
| `cells` | `[string]`, output | — | Individual values, including empty cells |
| `complete` | `bool`, output | `false` | Whether every cell is filled |

| Mode | Allowed characters |
| --- | --- |
| `CodeInputMode.number` | Digits 0–9 |
| `CodeInputMode.text` | Letters, including Cyrillic |
| `CodeInputMode.key` | Any printable characters, including spaces |

Events:

- `edited(value: string)` — the combined value changed.
- `completed(value: string)` — the value changed and every cell is filled.

```slint
import { SwagKeyCodeInput, CodeInputMode } from "@swagui";

export component CodeExample inherits VerticalLayout {
    out property <string> code: code-input.value;
    out property <bool> code-complete: code-input.complete;
    callback code-ready(string);

    code-input := SwagKeyCodeInput {
        label: "Key code";
        count: 3;
        mode: CodeInputMode.number;
        completed(value) => { root.code-ready(value); }
    }
}
```

Typing advances to the next cell. Pasting distributes allowed characters from the current cell onward and discards overflow. Backspace in an empty cell clears the previous cell and moves focus back. Left and Right move between cells.

There is no fixed limit on `count`; long groups scroll horizontally. Changing the mode filters existing values, and reducing `count` trims the group. With zero cells, `complete` remains `false`.

`value` does not preserve empty cell positions: `["1", "", "3"]` produces `"13"`. Use `cells` and `complete` when positions matter. Each cell holds one Unicode code point; a combined emoji may span multiple cells.
