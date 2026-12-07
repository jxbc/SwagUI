# Alerts

[SwagUI](../../../README.md)


`SwagAlert` displays an inline notification.

| Property | Type | Default |
| --- | --- | --- |
| `title` | `string` | `""` |
| `message` | `string` | `""` |
| `kind` | `AlertKind` | `neutral` |
| `icon` | `image` | Matches `kind` |
| `dismissible` | `bool` | `false` |

Kinds: `neutral`, `info`, `success`, `warning`, `danger`.

Handle `dismissed()` to remove a dismissible alert.

```slint
import { SwagAlert } from "@swagui";

export component AlertExamples inherits VerticalLayout {
    in-out property <bool> show-update: true;
    spacing: 12px;

    SwagAlert {
        title: "Changes saved";
        kind: success;
    }

    if root.show-update: SwagAlert {
        title: "Update available";
        message: "Version 2.0 is ready to install.";
        kind: info;
        dismissible: true;
        dismissed => { root.show-update = false; }
    }
}
```
