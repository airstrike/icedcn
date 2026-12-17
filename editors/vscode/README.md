# icedcn for VS Code

The icedcn dark code theme, with the same token colors as the snippets in the
component browser.

## Install

```sh
cd editors/vscode
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension icedcn-theme-0.1.0.vsix --force
```

Pick **icedcn dark** in *Preferences: Color Theme*.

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
