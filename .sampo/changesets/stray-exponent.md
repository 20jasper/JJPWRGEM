---
cargo/jjpwrgem: patch (Fixed)
cargo/jjpwrgem-parse: patch (Fixed)
cargo/jjpwrgem-lsp: patch (Fixed)
---

reject exponents that don't directly follow a number, such as `[e0]` and `[1 e5]`. `[e0]` used to format to `[]`. the missing comma fix now inserts the comma after the exponent.
