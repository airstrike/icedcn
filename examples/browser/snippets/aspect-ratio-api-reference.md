### AspectRatio

An `AspectRatio<W>` sizes its child `W` to a fixed width-to-height ratio. A helper returning `AspectRatio<Image>` works with any message type.

| Argument or builder | Type | Default | Required |
| --- | --- | --- | --- |
| `content` | `W` | — | Yes |
| `ratio` | `f32` (width divided by height) | — | Yes |
| `.width(width)` | `impl Into<Length>` | `Length::Fill` | No |
| `.max_width(width)` | `impl Into<Pixels>` | Unbounded | No |

A non-positive or non-finite ratio falls back to a square. Apply backgrounds, rounded corners and image fitting to the child.

[Read the aspect_ratio implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/aspect_ratio.rs).
