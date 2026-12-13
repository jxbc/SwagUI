# Text input

[SwagUI](../../../README.md)

![Inputs and rounded inputs](../../screenshots/inputs.png)


`SwagInput` is the base text field. Set `text` to update it programmatically; handle `edited` for user input.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `label` | `string` | `""` | Label above the field |
| `placeholder` | `string` | `""` | Text shown when empty |
| `text` | `string`, read/write | `""` | Current content |
| `state-key` | `string` | `""` | Retain text while unloaded; see [state](../lazy/README.md#state-without-mounted-controls) |
| `enabled` | `bool` | `true` | Whether the field is enabled |
| `read-only` | `bool` | `false` | Prevent editing |
| `type` | `InputType` | `text` | `text`, `password`, `number`, `decimal`, or `search` |
| `with-eye-hide` | `bool` | `false` | Show a reveal button for passwords |
| `error` | `string` | `""` | Error message and red border |
| `icon` | `image` | Empty image | Leading icon |
| `multiline` | `bool` | `false` | Enable multiple lines |
| `compact` | `bool` | `false` | 36px single-line height, 14px text and rounded corners |
| `font-size` | `length` | 14px compact, otherwise theme font size | Input and placeholder size |
| `rounded` | `bool` | Follows `compact` | Full rounding with a 10% opaque outline |
| `field-height` | `length` | 48 px, or 144 px for multiline | Input area height |
| `horizontal-padding` | `length` | `17px` | Horizontal padding |
| `text-alignment` | `TextHorizontalAlignment` | `left` | Horizontal text alignment |
| `suggestions` | `[string]` | `[]` | Filtered search suggestions |

Output properties:

| Property | Type | Value |
| --- | --- | --- |
| `has-focus` | `bool` | Whether the field has focus |
| `cursor-offset` | `int` | Cursor position as a UTF-8 byte offset |
| `suggestion-index` | `int` | Selected suggestion; `-1` means no selection |
| `show-suggestions` | `bool` | Whether suggestions should be shown |
| `suggestions-x` | `length` | Field X position in window coordinates |
| `suggestions-y` | `length` | Position below the field with an 8 px gap |
| `suggestions-width` | `length` | Field width |

Events and methods:

| API | Purpose |
| --- | --- |
| `edited(text: string)` | User changed the text |
| `accepted(text: string)` | Enter pressed in a single-line field |
| `key-pressed(event: KeyEvent) -> EventResult` | Custom key handling; return `accept` to stop default handling |
| `suggestion-selected(text: string)` | A suggestion was selected |
| `select-all()` | Select all text |
| `set-selection(anchor: int, cursor: int)` | Set the selection using UTF-8 byte offsets |
| `dismiss-suggestions()` | Close suggestions |
| `select-suggestion(index: int)` | Apply a suggestion and emit its selection event |

```slint
import { SwagInput, MynaIcons } from "@swagui";

export component InputExamples inherits VerticalLayout {
    spacing: 20px;

    SwagInput {
        label: "Search";
        placeholder: "Search anything";
        icon: MynaIcons.search;
    }

    SwagInput {
        label: "Project name";
        text: "SwagUI";
    }

    SwagInput {
        label: "Email";
        text: "hello@";
        error: "Enter a valid email";
    }
}
```

Set `error` from your application's validation logic. The base input does not validate email addresses or other formats.

## Password input

Use `type: password;` to mask the value. Add `with-eye-hide: true;` for a show/hide icon. Read the original value from `text`.

```slint
import { SwagInput } from "@swagui";

export component PasswordExample inherits VerticalLayout {
    SwagInput {
        label: "Password";
        placeholder: "Enter password";
        type: password;
        with-eye-hide: true;
    }
}
```

[Jelly style](../../guides/jelly/README.md)
