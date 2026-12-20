### Count

```api
/// Adds a muted circle with content such as `"+3"` or an icon at the end of
/// the group.
.count(content: impl Into<View>)

/// Returns the geometry of the circle, derived from the members’ sizes.
.count_geometry() -> avatar::Geometry
```

The circle is 24px if any member is small, otherwise 40px if any is large, otherwise 32px. Text is 14px in every case. Size a Lucide glyph to 12, 16 or 20px for small, default or large groups, with `.line_height(1.0)`. The ring is drawn outside the circle’s bounds.

[Read the avatar implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/avatar.rs).
