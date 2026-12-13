# Modals

[SwagUI](../../../README.md)


`SwagModal` slides up from the bottom edge without a border. It displays a title, an optional message, and actions over a dimmed backdrop.

| Property | Type | Default |
| --- | --- | --- |
| `open` | `bool`, read/write | `false` |
| `bottom` | `bool` | `true`; slide from the bottom when enabled |
| `flush` | `bool` | `true`; attach to the edge without a border or corner radius |
| `animated` | `bool` | `true` |
| `panel-width` | `length` | Window width when flush, otherwise `460px` |
| `actual-panel-width` | `length`, output | Width after fitting to the window |
| `edge-gap` | `length` | `0px` when flush, otherwise `12px` |
| `outline-color` | `color` | Theme border; 45% of its opacity when bottom |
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
SwagModal { title: "Save changes?"; confirm-text: "Save"; }
SwagModal { panel-width: 480px; title: "Save changes?"; confirm-text: "Save"; }
SwagModal { flush: false; title: "Save changes?"; confirm-text: "Save"; }
SwagModal { bottom: false; flush: false; title: "Save changes?"; confirm-text: "Save"; }
```

Height follows the title, message and actions. Long content scrolls within the available height. For custom content, use [SwagBottomSheet](../drawer/README.md).

Set `panel-width` to limit the width. Bottom dialogs stay centered against the bottom edge and fit smaller windows.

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
