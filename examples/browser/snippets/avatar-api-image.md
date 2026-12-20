### Image

`avatar(image)` borrows an `image::Handle`.

| API | Type | Description |
| --- | --- | --- |
| `image::Handle::from_path(path)` | `impl Into<PathBuf>` | Loads an image file. |
| `image::Handle::from_bytes(bytes)` | `impl Into<Bytes>` | Decodes an encoded image, such as a PNG or JPEG. |
| `image::Handle::from_rgba(width, height, pixels)` | `width: u32, height: u32, pixels: impl Into<Bytes>` | Uses raw RGBA pixels. |

The image covers the circle without stretching. The fallback shows while the image decodes and if decoding fails. A borrowed handle converts into an avatar on its own, so `avatar::group![..]` takes `&handle` directly.

Show the user’s name next to the avatar when their identity needs to be explicit.
