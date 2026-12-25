---
cargo/jjpwrgem: patch (Fixed)
cargo/jjpwrgem-parse: patch (Fixed)
cargo/jjpwrgem-lsp: patch (Fixed)
---

reject stray zero exponents, such as `[e0]`, instead of silently dropping them. reject whitespace between the mantissa and exponent, such as `[1 e5]`.
