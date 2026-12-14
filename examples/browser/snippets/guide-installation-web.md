## Run on the web

The same application runs in a browser with [Trunk](https://trunkrs.dev). Install the WebAssembly target and Trunk once:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

`icedcn new` writes an `index.html` next to `Cargo.toml`. For a manual setup, create it:

```html
<!DOCTYPE html>
<html>
  <head>
    <meta charset="utf-8" />
    <title>My icedcn application</title>
    <link data-trunk rel="rust" />
    <style>
      html, body { margin: 0; height: 100%; }
      canvas { outline: none; }
    </style>
  </head>
  <body></body>
</html>
```

Then serve the application and open the address Trunk prints:

```sh
trunk serve
```

The page has no system fonts, so keep the embedded font from your first window. Trunk 0.22 or newer is required.
