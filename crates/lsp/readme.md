<!-- GENERATED FILE - update the templates in the xtask -->

LSP providing

- diagnostics
- code actions
- formatting
- document symbols
- folding ranges
- selection ranges

Scales well for large files. There is no perceivable delay when editing a 68k line, 5MB file. Diagnostics, code actions, and formatting take around 20ms

![animation of JJPWRGEM's LSP in a 60,000 line file. file changes are made quickly and feedback is shown quickly. code actions fix common issues like missing colons](https://raw.githubusercontent.com/20jasper/JJPWRGEM/main/crates/lsp/lsp-demo.gif)

## Installation

[Install `jjp`](https://github.com/20jasper/JJPWRGEM/blob/main/readme.md#installation), then configure based on your editor

### VSCode

[VSCode extension](https://marketplace.visualstudio.com/items?itemName=20jasper.jjpwrgem-vscode)

### Generic LSP Client

Run `jjp lsp` as the language server for JSON files. See the [Helix](#helix) section for a full example configuration.

Run `jjp lsp --print-config-schema` to print a JSON Schema of the settings.

## Settings

### `mode`

Output style

- `"pretty"` (default): Pretty print with indentation and line breaks
- `"uglify"`: Remove all insignificant whitespace, also known as minifying

### `preferredWidth`

Preferred maximum line width. Note this is not a hard maximum width

Default `80`.

Ignored when `mode` is `"uglify"`.

### `endOfLine`

Line ending to use when formatting output

- `"lf"` (default): Unix line endings (LF)
- `"crlf"`: Windows line endings (CRLF)

### Helix

```toml
# languages.toml
[language-server.jjp]
command = "jjp"
args = ["lsp"]

[language-server.jjp.config.format]
# Output style
#   "pretty": Pretty print with indentation and line breaks
#   "uglify": Remove all insignificant whitespace, also known as minifying
# mode = "pretty"

# Preferred maximum line width. Note this is not a hard maximum width
# Ignored when mode is "uglify"
# preferredWidth = 80

# Line ending to use when formatting output
#   "lf": Unix line endings (LF)
#   "crlf": Windows line endings (CRLF)
# endOfLine = "lf"

[[language]]
name = "json"
language-servers = ["jjp"]
```
