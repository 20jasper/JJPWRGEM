<!-- GENERATED FILE - update the templates in the xtask -->

# JJPWRGEM

JSON language server with rich error messages

![animation of JJPWRGEM's LSP in a 60,000 line file. file changes are made quickly and feedback is shown quickly. code actions fix common issues like missing colons](https://raw.githubusercontent.com/20jasper/JJPWRGEM/main/npm-packages/jjpwrgem-vscode/vscode-jjp.gif)

[On large JSON files, diagnostics are up to ~5x faster and use ~20–25x less RAM than VSCode's LSP](https://github.com/20jasper/JJPWRGEM/blob/main/benches/lsp/lsp.md)

## Requirements

Install `jjp`

### mise

```bash
mise use -g github:20jasper/jjpwrgem
```

### Cargo

```bash
cargo +nightly install jjpwrgem --locked
```

### npm

```bash
# script points jjp directly at a native binary, avoiding 30ms of node process startup
npm install -g jjpwrgem --allow-scripts=jjpwrgem
pnpm add -g jjpwrgem --allow-build=jjpwrgem
```

Or download a binary from [releases](https://github.com/20jasper/JJPWRGEM/releases).

## Features

LSP providing

- diagnostics
- code actions
- formatting
- document symbols
- folding ranges
- selection ranges

Scales well for large files. There is no perceivable delay when editing a 68k line, 5MB file. Diagnostics, code actions, and formatting take around 20ms

## Settings

### `jjpwrgem.format.mode`

Output style

- `"pretty"` (default): Pretty print with indentation and line breaks
- `"uglify"`: Remove all insignificant whitespace, also known as minifying

### `jjpwrgem.format.preferredWidth`

Preferred maximum line width. Note this is not a hard maximum width

Default `80`.

Ignored when `jjpwrgem.format.mode` is `"uglify"`.

### `jjpwrgem.format.endOfLine`

Line ending to use when formatting output

- `"lf"` (default): Unix line endings (LF)
- `"crlf"`: Windows line endings (CRLF)
