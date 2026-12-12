# SwagUI - Slint (Rust) UI Components

A Slint and Rust UI kit with customizable themes, the Onest typeface, 2622 MynaUI icons, and an interactive component gallery.

![SwagUI component gallery](docs/screenshots/swag-ui.png)

![SwagUI inputs](docs/screenshots/inputs.png)

## Easy to use

Import your components, set their properties, and connect an action.

```slint
import { SwagButton, SwagInput, MynaIcons } from "@swagui";

export component ProjectForm inherits VerticalLayout {
    callback submitted(string);
    spacing: 16px;

    name := SwagInput {
        label: "Project name";
        placeholder: "Untitled";
    }

    SwagButton {
        text: "Create project";
        icon: MynaIcons.plus;
        kind: blue;
        clicked => { root.submitted(name.text); }
    }
}
```

[Get started](docs/getting-started/README.md#using-swagui-in-your-project)

## Dashboard template

[Light/dark dashboard](examples/dashboard/README.md) with Jelly controls, rounded inputs and a Facebook, TikTok, Telegram and Cloud Engine selector.

```powershell
.\scripts\New-SwagApp.ps1 TRYTON
```

Creates a sibling project from the working dashboard example. Add `-Run` to launch it, or use `-Destination` to choose its directory. Preview the template with `cargo run -p swag-ui-dashboard`.

## Components

| Component | API |
| --- | --- |
| [Charts](docs/components/chart/README.md) | `SwagChart`, `ChartKind`, `SwagChartSeries` |
| [Buttons](docs/components/button/README.md) | `SwagButton` |
| [Tabs](docs/components/tabs/README.md) | `SwagTabs`, `liquid-tabs`, `jelly-tabs` |
| [Navigation bar](docs/components/navigation-bar/README.md) | `SwagNavigationBar` |
| [Collapse](docs/components/collapse/README.md) | `SwagCollapse` |
| [Text input](docs/components/input/README.md) | `SwagInput` |
| [Select](docs/components/select/README.md) | `SwagSelect` |
| [Multi-select](docs/components/multi-select/README.md) | `SwagMultiSelect` |
| [Checkboxes](docs/components/checkbox/README.md) | `SwagCheckBox` |
| [Radio buttons](docs/components/radio/README.md) | `SwagRadioButton`, `SwagRadioGroup` |
| [Switchers](docs/components/switcher/README.md) | `switcher`, `mi-switcher`, `android-switcher`, `ios-switcher`, `liquid-switcher`, `jelly-switcher` |
| [File picker](docs/components/file-button/README.md) | `SwagFileButton` |
| [Drag and drop](docs/components/drop-zone/README.md) | `SwagDropZone` |
| [Textarea](docs/components/textarea/README.md) | `SwagTextArea` |
| [Dynamic search](docs/components/search-popup/README.md) | `SwagSearchPopup` |
| [Key-code-input](docs/components/key-code-input/README.md) | `SwagKeyCodeInput` |
| [Masked input](docs/components/masked-input/README.md) | `SwagMaskedInput` |
| [Modals](docs/components/modal/README.md) | `SwagModal` |
| [Alerts](docs/components/alert/README.md) | `SwagAlert` |
| [Code](docs/components/code/README.md) | `SwagCode` |
| [Typography](docs/components/text/README.md) | `SwagText` |
| [Rendering and state](docs/components/lazy/README.md) | `SwagLazy`, `SwagConfig`, `SwagState`, `PerformanceMode` |
| [Sliders](docs/components/slider/README.md) | `SwagSlider`, `liquid-slider` |
| [Number input](docs/components/number-input/README.md) | `SwagNumberInput` |
| [Progress and loading](docs/components/progress/README.md) | `SwagProgress`, `SwagCircularProgress`, `SwagSpinner` |
| [Tooltip](docs/components/tooltip/README.md) | `SwagTooltip`, `SwagTooltipArea`, `SwagApiHint` |
| [Badges and chips](docs/components/badge-chip/README.md) | `SwagBadge`, `SwagChip` |
| [Menus](docs/components/menu/README.md) | `SwagMenu`, `SwagContextMenu` |
| [Popover](docs/components/popover/README.md) | `SwagPopover` |
| [Drawer and bottom sheet](docs/components/drawer/README.md) | `SwagDrawer`, `SwagBottomSheet` |
| [Lists](docs/components/list/README.md) | `SwagList` |
| [Tables](docs/components/table/README.md) | `SwagTable` |
| [TreeView](docs/components/tree-view/README.md) | `SwagTreeView` |
| [Date and time](docs/components/date-time/README.md) | `SwagDatePicker`, `SwagTimePicker` |
| [Aligned layouts](docs/components/layout/README.md) | `SwagRow`, `SwagGrid`, `SwagCell` |
| [Form data](docs/components/form-data/README.md) | `FormData`, `FormField` |
| [Independent animations and events](docs/components/events/README.md) | `Animate`, `SwagEvents` |

## Guides

- [Getting started](docs/getting-started/README.md)
- [Jelly](docs/guides/jelly/README.md)
- [Theme and sizing](docs/guides/theme/README.md)
- [Connecting Slint and Rust](docs/guides/rust/README.md)
- [Scrolling and overlays](docs/guides/scrolling/README.md)
- [MynaUI icons](docs/guides/icons/README.md)

## Checks

```sh
cargo fmt --all --check
cargo check --workspace --all-features --locked
cargo test --workspace --all-features --locked
```

## Resources and licenses

| Resource | License / source |
| --- | --- |
| Onest | SIL Open Font License 1.1, see `assets/fonts/OFL.txt` |
| MynaUI Icons | MIT, see `assets/icons/LICENSE` |
| Slint | [Slint licensing](https://slint.dev/license) |
