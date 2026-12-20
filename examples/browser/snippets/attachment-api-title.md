### Title

```api
/// Creates a file card with the given file name.
attachment(title: impl Into<String>) -> Attachment
```

The file name is truncated at the available width. A shimmer is drawn over it in the `Uploading` and `Processing` states.
