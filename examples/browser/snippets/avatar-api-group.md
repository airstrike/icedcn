### Group

```api
/// Overlaps the avatars by 8px. All items must be of one type.
avatar::group(avatars: impl IntoIterator<Item = impl Into<Avatar>>) -> Group

/// Overlaps the avatars by 8px. Arguments may be of different types.
avatar::group![avatar: impl Into<Avatar>, ..] -> Group
```

Members are not resized. Each is drawn with a 2px ring in the background color outside its bounds, and later members are drawn above earlier ones. Image handles can be converted into avatars, so `avatar::group![&portrait, avatar(None).fallback("CN")]` is valid. Inherited settings are passed on to the members and to the count.
