# Modals

[SwagUI](../../../README.md)


`SwagModal` displays a dialog with a title, an optional message, and actions over a dimmed backdrop.

| Property | Type | Default |
| --- | --- | --- |
| `open` | `bool`, read/write | `false` |
| `size` | `ButtonSize` | `regular` |
| `title` | `string` | `""` |
| `message` | `string` | `""` |
| `confirm-text` | `string` | `"Continue"` |
| `cancel-text` | `string` | `"Cancel"` |
| `confirm-icon` | `image` | Empty image |
| `cancel-icon` | `image` | Empty image |
| `confirm-kind` | `ButtonKind` | `solid` |
| `dismiss-on-backdrop` | `bool` | `true` |

- `confirmed()` — the user confirmed the action.
- `closed()` — the modal closed for any reason.
- `close()` — close the modal programmatically.

```slint
import { SwagTheme, SwagButton, SwagModal } from "@swagui";

export component ModalExample inherits Window {
    preferred-width: 640px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    callback delete-requested;

    VerticalLayout {
        padding: 28px;
        alignment: start;

        opener := SwagButton {
            text: "Delete project";
            kind: danger;
            clicked => { confirmation.open = true; }
        }
    }

    confirmation := SwagModal {
        title: "Delete project?";
        message: "This action cannot be undone.";
        confirm-text: "Delete";
        cancel-text: "Cancel";
        confirm-kind: danger;
        confirmed => { root.delete-requested(); }
        closed => { opener.focus(); }
    }
}
```

Place the modal after the main window content, outside scrolling containers and layouts. If using search suggestions, place the modal after `SwagSearchPopup` so it appears above it.

Use `size: regular;` for 48 px buttons, 28 px padding, and 24 px spacing. Use `size: small;` for 36 px buttons, 20 px padding, and 18 px spacing. Set `confirm-icon` and `cancel-icon` to add action icons.

Set `cancel-text: ""` to hide Cancel. The close icon uses `ghost` styling and follows the modal size. Escape closes the modal; Tab and Shift+Tab cycle through its buttons. Set `dismiss-on-backdrop: false` to prevent backdrop clicks from closing it; Escape and the close icon remain available.

Use `closed` to restore focus to the opener, as shown above.
