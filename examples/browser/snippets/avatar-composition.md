## Composition

```text
avatar(image)
└── .fallback(initials)
```

```text
avatar::group(avatars)
├── avatar(image).fallback(initials)
├── avatar(image).badge(content)
└── .count(content)
```

`avatar(image).fallback(content)` composes the image and fallback. `.badge(content)` keeps the badge on that Avatar, so it can be used inside `avatar::group![...]`. Append the count with `.count(content)`.
