# Charts

[SwagUI](../../../README.md)

`SwagChart` renders data with eight visual styles. Set `kind` on the same component.

| Kind | Appearance |
| --- | --- |
| `line` | Smooth or straight lines, including multiple series |
| `area` | Line with a fading gradient below it |
| `step` | Stepped line and gradient area |
| `steam` | Blue network bars with an optional second line for disk activity |
| `bars` | Vertical bars, grouped for multiple series |
| `horizontal-bars` | Horizontal bars, including negative values |
| `scatter` | Points at evenly spaced category positions |
| `donut` | Ring segments from positive values in the first series |

| Property | Default | Purpose |
| --- | --- | --- |
| `data: [float]` | `[]` | Single series |
| `series: [SwagChartSeries]` | `[]` | Named series; takes precedence over data |
| `labels: [string]` | `[]` | Category labels; defaults to sample numbers |
| `kind: ChartKind` | `area` | Visual style |
| `tint: color` | Theme accent | Primary color |
| `smooth: bool` | `true` | Smooth line interpolation; steps and Steam stay angular |
| `performance-mode: PerformanceMode` | `SwagConfig.performance-mode` | Select normal storage or lazy point models |
| `downsample: bool` | `true` | Reduce dense line paths to display resolution, preserving endpoints and per-pixel minima/maxima |
| `auto-range: bool` | `true` | Derive the vertical range from finite data |
| `minimum`, `maximum` | `0`, `100` | Range when auto-range is false |
| `include-zero: bool` | False for line/points | Include zero in the automatic range |
| `show-grid`, `show-axes` | `true` | Grid and labels |
| `show-legend` | `true` | Legend for named multiple series |
| `show-points: bool` | `false` | Mark individual line samples |
| `line-width: length` | `2px` | Stroke width |
| `fill-opacity: float` | `0.35` | Gradient strength |
| `interactive`, `show-tooltip` | `true` | Pointer tracking and value tooltip |
| `unit: string` | Empty | Tooltip value suffix |
| `hovered-index: int` | `-1` | Read-only hovered sample, or -1 |

`SwagChartSeries` contains `name: string`, `values: [float]`, and `tint: color`. Omit tint to use the chart palette. Series share one scale. Non-finite samples create gaps. Empty data renders no series. Use a finite increasing manual range.

`selected(index: int, value: float)` fires on click. `hovered(index: int, value: float)` reports changes to the hovered sample; index is -1 after leaving. Tooltips and callbacks report values from the first series.

```slint
import { SwagChart } from "@swagui";

export component Activity inherits VerticalLayout {
    SwagChart {
        height: 220px;
        kind: area;
        data: [18, 25, 22, 40, 34, 46, 42, 60];
        labels: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Mon"];
        tint: #8f80ff;
    }
    SwagChart {
        height: 220px;
        kind: steam;
        unit: " MB/s";
        series: [
            { name: "Network", tint: #4aa8e0, values: [18, 25, 22, 40, 34, 46] },
            { name: "Disk", tint: #95c45c, values: [34, 30, 45, 42, 54, 48] }
        ];
    }
}
```

For a sparkline, use `kind: line`, disable `show-grid` and `show-axes`, and reduce the height. Charts use theme colors and resize with their container. They do not run an animation timer while idle.

Dense line, area, step and Steam line paths retain the first, last, minimum and maximum sample of each horizontal pixel bucket. Gaps remain separate. Original data, hover values and click indices stay complete; bars and point markers are not sampled. Set `downsample: false` to draw every line sample. The primary sample model is shared by geometry and pointer tracking.

In `super-performance`, Cartesian charts retain immutable numeric and label snapshots in 256-row blocks and create point objects on demand. A notifying model's row edit reads the changed rows and copies their blocks; unchanged blocks remain shared with older geometry. Per-block ranges and affected pixel-bucket extrema are updated without scanning the full source. Appending/removing a tail preserves the existing data blocks. Interior insertion/removal, model reset and changes to the sampling layout rebuild the affected caches. Paths are assembled from the current sampled points; gaps and unsampled curves use the full path calculation. Existing geometry remains a stable snapshot.

Offscreen charts release geometry and incremental caches while keeping the application source models. Changes to those models remain available when the chart re-enters its preload region. Visible plots cache their rendering. Use proper `ModelNotify` notifications or `VecModel` mutation methods; reassigning a new model on every update prevents incremental reuse. The same curve sampling and exact source indices are used in both profiles. Donut rendering follows its usual path. Dense bars and point markers still draw each sample when visible. See [performance profiles](../lazy/README.md#super-performance).
