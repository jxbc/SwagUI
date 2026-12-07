# MynaUI icons

[SwagUI](../../../README.md)


The kit includes 2622 SVG icons: 1311 outline and 1311 solid. Find their names in `ui/icons.slint` and the files in `assets/icons` and `assets/icons/solid`.

```slint
import { SwagButton, SwagInput, MynaIcons } from "@swagui";

export component IconExamples inherits HorizontalLayout {
    spacing: 16px;

    SwagButton {
        text: "Save";
        icon: MynaIcons.check;
        kind: blue;
    }

    SwagButton {
        text: "Home";
        icon: MynaIcons.home-solid;
        compact: true;
        kind: muted;
    }

    SwagInput {
        placeholder: "Search";
        icon: MynaIcons.search;
    }

    Image {
        source: MynaIcons.heart;
        width: 24px;
        height: 24px;
        colorize: #ffffff;
    }
}
```

| API | Purpose |
| --- | --- |
| `MynaIcons.home` | Outline icon |
| `MynaIcons.home-solid` | Solid variant |
| `MynaIcons.arrow-right` | Hyphenated names are preserved |
| `MynaIcons.all` | `[MynaIcon]` model containing all included icons |
| `MynaIcon.name` | Icon name |
| `MynaIcon.source` | Image for `Image.source` or an `icon` property |

For a standalone `Image`, set `width`, `height`, and `colorize`. Buttons and inputs apply their own icon sizing and color.

Search icons by name at the bottom of the gallery, or use the arrows to browse pages. Select an icon to see `icon: MynaIcons.<name>;`. See `main()` and `filter_icons()` for a Rust example using `MynaIcons.all`.

To add another MynaUI icon:

1. Place the SVG in `assets/icons`, or in `assets/icons/solid` for a solid variant.
2. Add an image property to `MynaIcons`, following the existing entries.
3. Add `{ name, source }` to `MynaIcons.all` to include it in the gallery.

Source: [MynaUI Icons, commit db4c1b9](https://github.com/praveenjuge/mynaui-icons/tree/db4c1b94f9d76adb835bc1ca4626c94fa5d41ad7).
