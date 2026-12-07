# File picker

[SwagUI](../../../README.md)


`SwagFileButton` opens the system file picker. It supports every `SwagButton` style and customization property.

| Property | Type | Default |
| --- | --- | --- |
| `multiple` | `bool` | `false` |
| `files` | `[string]`, read/write | `[]` |
| `selection-label` | `string`, output | `""` |

`files-selected(paths: [string])` returns the selected paths. `browse()` opens the picker; `clear()` clears the selection. Cancel keeps the previous selection.

## File handling

Import `SwagFileButton` or `SwagDropZone` and handle `files-selected`. File selection and drag and drop are included by default.

For applications without file controls, omit their native integration:

```toml
swag-ui = { git = "https://github.com/jxbc/SwagUI", default-features = false }
```
