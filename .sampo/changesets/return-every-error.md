---
cargo/jjpwrgem-parse: minor (Changed)
---

`validate_str` returns every error as a `Vec` and `Document::parse` returns a `Parsed` with the document and every error, instead of the first.
