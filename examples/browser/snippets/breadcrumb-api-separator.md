### Separator

```api
/// Replaces the separator. The function is called once for each gap.
.separator(factory: impl Fn() -> impl Into<View>)
```

With the `svg` feature, the default separator is a 14px Lucide chevron. Without it, a text chevron is drawn in the same box. Custom separators inherit the list's text settings.
