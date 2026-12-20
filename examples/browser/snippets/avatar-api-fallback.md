### Fallback

| API | Type | Default | Description |
| --- | --- | --- | --- |
| `.fallback(content)` | `impl Into<View>` | empty | Shown without an image, while the image decodes and if decoding fails. |

Fallback text is 14px, 12px on small avatars, in the muted foreground color, and can’t be selected. Settings on the content win. A disabled ancestor disables controls placed here.
