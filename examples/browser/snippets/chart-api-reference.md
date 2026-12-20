## API Reference

### Data

```api
/// Creates chart data from a mark or a group of marks. The data is kept in the
/// app's model.
chart::data(marks: impl IntoData) -> Data

/// Creates a bar series. Values are numbers or `(x, y)` pairs, and `x` may be a
/// timestamp.
chart::bar(values: impl IntoDatums) -> Series

/// Sets the series name used by the legend and the tooltip.
.with_name(name: impl Into<String>)

/// Groups bar series by category.
chart::bars(series: impl IntoBars) -> Bars

/// Configures the x axis: its kind, labels, bounds, lines and grid.
.x_axis(axis: impl FnOnce(Axis) -> Axis)

/// Configures the y axis: its kind, labels, bounds, lines and grid.
.y_axis(axis: impl FnOnce(Axis) -> Axis)

/// Sets the inspection feedback, as in
/// `hyozu::Tooltip::default().tracking_line(false).category_band(color)`.
.tooltip(tooltip: impl Into<hyozu::Tooltip>)

/// Enables or disables inspection. The default is `true`.
.show_tooltip(show: bool)

/// Adds a legend.
.legend(legend: impl Into<legend::Config>)
```

### `chart(data)`

```api
/// Creates a chart from borrowed data. The chart fills the available width.
chart(data: &Data) -> Chart

/// Sets the height. The default is `Fill`.
.height(height: impl Into<Length>)

/// Sets the style of the chart surface. `chart::transparent` has no background
/// or border.
.style(style: impl Fn(&dyn Design) -> chart::Style)

/// Sets the corner radius of bars, pie slices and gauge arcs. The default is
/// taken from the design.
.corners(corners: impl Into<border::Radius>)

/// Sets the design used for layout, fonts and paint. A reference or an owned
/// `Cow` is accepted.
.design(design: impl IntoDesign<D>) -> Chart

/// Sets the annotation drawn for the hovered mark.
.hover(hover: impl Fn(&hover::Entry) -> hover::Annotation)

/// Sets the annotation drawn for every visible series at the hovered x. The
/// same design is applied to the chart, so the series colors are resolved
/// before the first draw.
.hover_group(
    design: impl Design,
    hover: impl Fn(&hover::Group) -> hover::Annotation,
) -> Chart

/// Sets the message published for each chart action.
.on_action(on_action: impl Fn(Action) -> Message)
```

Series without a color of their own are painted with the five colors of `design.chart` on the active design.

### `chart::tooltip(entries)`

```api
/// Creates tooltip content from hover entries or `(name, value, color)` tuples.
chart::tooltip(
    entries: impl IntoIterator<Item = impl Into<tooltip::Entry>>,
) -> Tooltip

/// Sets the heading.
.label(label: impl Into<String>)

/// Hides the heading.
.hide_label(hide: bool)

/// Sets the series swatch: `tooltip::Dot`, `tooltip::Line` or
/// `tooltip::Dashed`. The default is `tooltip::Dot`.
.indicator(indicator: impl Into<tooltip::Indicator>)

/// Hides the swatches.
.hide_indicator(hide: bool)

/// Sets the width. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the font of the values. The default is the monospace font.
.font(font: impl Into<Font>)
```
