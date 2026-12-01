---
cargo/jjpwrgem-parse: minor (Changed)
---

`validate_str` returns every error as a `Vec` and `Document::parse` returns a `Parsed` with the document and every error, instead of the first. `validate_str_tolerant` and `Document::parse_tolerant` are removed.
