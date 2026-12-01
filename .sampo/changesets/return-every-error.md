---
cargo/jjpwrgem-parse: minor (Changed)
---

`validate_str` returns every error as a `Vec` and `Document::parse` returns `Parsed`, which is valid, recovered with errors, or failed, instead of the first error.
