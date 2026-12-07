# Progress and loading

[SwagUI](../../../README.md)


`SwagProgress` takes `value`, `minimum` (0), `maximum` (100), `indeterminate` (false), and `tint` (the theme accent). Its default height is 6px.

`SwagCircularProgress` takes `value`, `minimum` (0), `maximum` (100), `tint`, and `stroke-width` (4px). Its default size is 48px. Set `width` and `height` to resize it.

`SwagSpinner` takes `running` (true), `tint`, and `stroke-width` (2px). Its default size is 24px. Bind `running` or `indeterminate` to the application's loading state.

Every `SwagButton` supports `loading: true`. While loading, a spinner replaces the content, the button keeps its size, and mouse and keyboard activation are blocked.

```slint
import { SwagButton, SwagProgress, SwagCircularProgress, SwagSpinner } from "@swagui";

export component Upload inherits VerticalLayout {
    in property <bool> busy: false;
    in property <float> progress: 0;
    callback upload;
    SwagProgress { value: root.progress; }
    SwagProgress { indeterminate: root.busy; }
    SwagCircularProgress { value: root.progress; }
    SwagSpinner { running: root.busy; }
    SwagButton { text: "Upload"; kind: blue; loading: root.busy; clicked => { root.upload(); } }
}
```
