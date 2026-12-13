# Buttons

[SwagUI](../../../README.md)


`SwagButton` supports text, an icon, or an icon on its own.

| Property | Type | Default | Purpose |
| --- | --- | --- | --- |
| `text` | `string` | `""` | Label and accessible name |
| `icon` | `image` | Empty image | Icon before the label |
| `kind` | `ButtonKind` | `solid` | Visual style |
| `jelly` | `bool` | `true` for kind `jelly`, otherwise `false` | Elastic surface with the selected kind's color |
| `jelly-outline-strength` | `float` | `0.08` | Idle Jelly outline opacity |
| `size` | `ButtonSize` | `regular` | `regular` or `small` |
| `enabled` | `bool` | `true` | Whether the button can be activated |
| `loading` | `bool` | `false` | Show a spinner and block activation |
| `tooltip` | `string` | `""` | Hover tooltip |
| `freeze-show-on-move` | `bool` | `SwagTheme.freeze-show-on-move` | Hide the tooltip while the pointer moves |
| `compact` | `bool` | `false` | Show only the icon |
| `flexible` | `bool` | `false`, `true` for Jelly | Content width with horizontal padding and the regular control height |
| `stretch` | `bool` | `false` | Allow any size or style to fill its layout column |
| `font-family` | `string` | `"Onest"` | Label font |
| `font-size` | `length` | `15px`, small `14px` | Label size |
| `foreground` | `color` | From kind and enabled state | Label and icon color |
| `icon-size` | `length` | From size and compact mode | Icon size |
| `icon-spacing` | `length` | `9px`, small `6px` | Gap between icon and label |
| `content-alignment` | `LayoutAlignment` | `center` | Align icon and text within the button |
| `horizontal-padding` | `length` | From size and kind | Left and right padding |
| `border-radius` | `length` | Half the height, `10px` for ghost | Corner radius |
| `has-focus` | `bool`, output | — | Whether the button has focus |
| `pressed` | `bool`, output | — | Whether it is pressed with a pointer or keyboard |

Event: `clicked()`.

Use `focus-from-keyboard()` to focus the button with a visible keyboard focus ring. Use `focus()` to focus it without the ring.

| `ButtonKind` | Appearance |
| --- | --- |
| `solid` | Light fill with dark text |
| `soft` | Light gray fill |
| `muted` | Muted gray fill |
| `glass` | Translucent gradient |
| `success` | Green fill with a gradient border |
| `danger` | Red fill with a gradient border |
| `blue` | Blue `#2563eb` fill with a gradient border |
| `ghost` | Transparent background with a smooth hover fill |
| `jelly` | Translucent gray surface with cursor glow and elastic feedback |

```slint
import { SwagButton, MynaIcons } from "@swagui";

export component ButtonExamples inherits HorizontalLayout {
    spacing: 12px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: success;
    }

    SwagButton {
        text: "Delete";
        kind: danger;
    }

    SwagButton {
        text: "Like";
        icon: MynaIcons.heart;
        compact: true;
        size: small;
        kind: muted;
    }

    SwagButton {
        text: "Close";
        icon: MynaIcons.x;
        compact: true;
        kind: ghost;
    }
}
```

The default height is 48 px. Use `size: small;` for 36 px buttons with 14 px horizontal padding and content-based width. Icon-only small buttons are 36 × 36 px. Icons are 19 px alongside text and 22 px in `compact` mode, or 17 px and 20 px with `small`. `ghost` uses 6 px padding, or 4 px with `small`. Set `text` on icon-only buttons to provide an accessible name.

Set `flexible: true;` for content-based width without the regular 140 px preferred minimum or layout stretching. Text buttons keep the regular 48 px height and 22 px side padding, including `ghost`. Small flexible buttons use 36 px height and 14 px padding. Override `horizontal-padding` as needed; `stretch: true` takes precedence over the content width.

```slint
SwagButton { text: "Save"; flexible: true; }
SwagButton { text: "Save changes"; icon: MynaIcons.check; flexible: true; horizontal-padding: 24px; }
```

Use `border-radius: 12px;` for less rounded buttons. Both sizes support every `kind`.

Enter and Space activate the button. Pointer clicks do not display the keyboard focus ring.

### Customizing buttons

All button variants, including icon buttons and `SwagFileButton`, can be customized on top of their existing style. Set `stretch: true;` to fill a grid cell or layout column, including small and ghost buttons.

Override `width`, `height`, `min-width`, `max-width`, `border-radius`, `background`, and `border-color`, or use the font, padding, and icon properties above.

```slint
import { SwagButton, MynaIcons } from "@swagui";

export component CustomButtonExample inherits VerticalLayout {
    SwagButton {
        text: "Save changes";
        icon: MynaIcons.check;
        kind: blue;
        size: small;
        stretch: true;
        height: 56px;
        font-size: 18px;
        icon-size: 24px;
        icon-spacing: 12px;
        horizontal-padding: 28px;
        border-radius: 12px;
        background: #4361ee;
        foreground: #ffffff;
    }
}
```

[Jelly style](../../guides/jelly/README.md)
