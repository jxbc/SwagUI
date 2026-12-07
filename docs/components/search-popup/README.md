# Dynamic search

[SwagUI](../../../README.md)


Combine `SwagInput` with `SwagSearchPopup`. Filter your data and pass the results through `suggestions`.

`SwagSearchPopup` properties:

| Property | Type | Purpose |
| --- | --- | --- |
| `open` | `bool` | Show the list |
| `suggestions` | `[string]` | All matching results |
| `current-index` | `int` | Selected row; defaults to `-1` |
| `anchor-x` | `length` | `input.suggestions-x` |
| `anchor-y` | `length` | `input.suggestions-y` |
| `anchor-width` | `length` | `input.suggestions-width` |

Event: `selected(index: int)`. Forward it to `input.select-suggestion(index)`.

```slint
import { SwagTheme, SwagInput, SwagSearchPopup, MynaIcons } from "@swagui";

export component SearchExample inherits Window {
    preferred-width: 600px;
    preferred-height: 400px;
    background: SwagTheme.background;
    default-font-family: "Onest";
    in property <[string]> matches;
    callback query-changed(string);

    VerticalLayout {
        padding: 28px;
        alignment: start;

        search := SwagInput {
            label: "Dynamic search";
            placeholder: "Search components";
            icon: MynaIcons.search;
            suggestions: root.matches;
            edited(query) => { root.query-changed(query); }
        }
    }

    SwagSearchPopup {
        open: search.show-suggestions;
        suggestions: root.matches;
        current-index: search.suggestion-index;
        anchor-x: search.suggestions-x;
        anchor-y: search.suggestions-y;
        anchor-width: search.suggestions-width;
        selected(index) => { search.select-suggestion(index); }
    }
}
```

Place `SwagSearchPopup` directly inside the window, after the main content and outside `ScrollView` or other layouts. It overlays the page without moving the grid. Up to five rows are visible at once; additional results scroll within the list. If there is not enough space below the field, the list opens above it.

The list fades and slides in and out. Up and Down change the selection and keep it visible, Enter selects, and Escape closes the list. Selecting a result updates `text` and emits `suggestion-selected`. Clearing the query or moving focus away closes suggestions.

In Rust, handle `on_query_changed` and pass a string model to `set_matches`. See `search_suggestions()` and `main()` in `examples/gallery/src/main.rs` for a case-insensitive filtering example.
