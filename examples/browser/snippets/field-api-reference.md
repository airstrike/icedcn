### Set

```api
/// Creates a full-width fieldset: the legend, an optional muted description
/// and the controls. The heading and the controls are placed 16px apart.
field::set(
    legend: impl Into<View>,
    description: Option<&str>,
    controls: impl Into<View>,
) -> Column
```

Set the maximum width on the returned column.
