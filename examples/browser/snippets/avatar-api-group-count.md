### Count

| API | Type | Default | Description |
| --- | --- | --- | --- |
| `.count(content)` | `impl Into<View>` | no count | Ends the group with a muted circle, such as `"+3"` or an icon. |

| API | Signature | Description |
| --- | --- | --- |
| `.count_geometry()` | `fn(&self) -> avatar::Geometry` | Geometry of the circle, taken from the members. |

The circle is 24px if any member is small, otherwise 40px if any is large, otherwise 32px. Text stays 14px. Size a Lucide glyph to 12, 16 or 20px for small, default or large groups, with `.line_height(1.0)`. The ring sits outside the circle’s bounds.

[Read the avatar implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/avatar.rs).
