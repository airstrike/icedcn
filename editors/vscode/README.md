# icedcn for VS Code

The icedcn dark code theme, with the same token colors as the snippets in the
component browser.

## Install

```sh
cd editors/vscode
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension icedcn-theme-0.2.0.vsix --force
```

Pick **icedcn dark** in *Preferences: Color Theme*.

## Geist

VS Code has no setting for its interface font, so the extension depends on
[Custom UI Style](https://marketplace.visualstudio.com/items?itemName=subframe7536.custom-ui-style),
which patches VS Code to use one. While **icedcn dark** is the color theme, the
extension:

- installs the bundled Geist into `~/Library/Fonts` (macOS) or
  `~/.local/share/fonts` (Linux) unless a Geist is already there; on Windows it
  opens the font files so you can install them;
- offers to set `custom-ui-style.font.sansSerif` to `Geist`, once.

Custom UI Style then restarts VS Code with the patch. VS Code reports the
patched install as corrupt; dismiss the warning with *Don't Show Again*. Run
*Custom UI Style: Reload* after each VS Code update, and *Custom UI Style:
Rollback* to remove the patch.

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

`themes/icedcn-dark-color-theme.json` is generated from
`examples/browser/themes/icedcn-dark.json`:

```sh
python3 editors/vscode/build.py examples/browser/themes/icedcn-dark.json \
  editors/vscode/themes/icedcn-dark-color-theme.json
```
