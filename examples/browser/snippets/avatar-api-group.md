### Group

| API | Type | Default | Description |
| --- | --- | --- | --- |
| `avatar::group(avatars)` | `impl IntoIterator<Item = impl Into<Avatar>>` | — | Overlaps the avatars by 8px. Items share one type. |
| `avatar::group![avatar, ..]` | `impl Into<Avatar>` | — | Overlaps the avatars by 8px. Arguments may differ in type. |

Each member keeps its size and gets a 2px ring in the background color, outside its bounds. Later members draw above earlier ones. Image handles convert into avatars, so `avatar::group![&portrait, avatar(None).fallback("CN")]` mixes both. The group passes inherited settings to its members and its count.
