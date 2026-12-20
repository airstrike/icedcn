# icedcn for VS Code

The icedcn dark and light themes, with the same token colors as the snippets
in the component browser.

## Install

```sh
cd editors/vscode
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension icedcn-theme-0.3.7.vsix --force
```

Pick **icedcn dark** or **icedcn light** in *Preferences: Color Theme*.

## Geist

The extension bundles Geist and two commands to use it for VS Code's interface,
like the icedcn browser. Neither runs on its own, and neither depends on the
color theme.

- **icedcn: Install Geist** copies the fonts into `~/Library/Fonts` (macOS) or
  `~/.local/share/fonts` (Linux), skipping any Geist already there. On Windows
  it opens the font files so you can install them.
- **icedcn: Use Geist for the Interface** sets `custom-ui-style.font.sansSerif`
  to `Geist`. VS Code has no setting for its interface font, so this needs
  [Custom UI Style](https://marketplace.visualstudio.com/items?itemName=subframe7536.custom-ui-style),
  which patches VS Code; the command offers to install it.

VS Code then reports the patched install as corrupt; dismiss the warning with
*Don't Show Again*. Run *Custom UI Style: Reload* after each VS Code update,
and *Custom UI Style: Rollback* to remove the patch.

`fonts/` holds Geist 1.10.0 from
[vercel/geist-font](https://github.com/vercel/geist-font), under the SIL Open
Font License 1.1 (`fonts/OFL.txt`).

## rust-analyzer

The theme colors every semantic token rust-analyzer reports. Brackets,
punctuation and operators are only split into their own tokens with these
settings:

```json
{
  "rust-analyzer.semanticHighlighting.operator.specialization.enable": true,
  "rust-analyzer.semanticHighlighting.punctuation.enable": true,
  "rust-analyzer.semanticHighlighting.punctuation.specialization.enable": true,
  "rust-analyzer.semanticHighlighting.punctuation.separate.macro.bang": true
}
```

## Rebuild

Both themes are generated from `examples/browser/themes/icedcn-dark.json`.
Light keeps each dark color's hue and chroma and takes the lightness whose
APCA contrast on white matches the dark color's on the dark editor:

```sh
python3 editors/vscode/build.py        # both
python3 editors/vscode/build.py light  # one
```
