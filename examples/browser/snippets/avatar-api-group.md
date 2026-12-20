### Group

```api
/// Overlaps the avatars by 8px. The items share one type.
avatar::group(avatars: impl IntoIterator<Item = impl Into<Avatar>>) -> Group

/// Overlaps the avatars by 8px. The arguments may differ in type.
avatar::group![avatar: impl Into<Avatar>, ..] -> Group
```

Each member keeps its size and gets a 2px ring in the background color, outside its bounds. Later members draw above earlier ones. Image handles convert into avatars, so `avatar::group![&portrait, avatar(None).fallback("CN")]` mixes both. The group passes inherited settings to its members and its count.
