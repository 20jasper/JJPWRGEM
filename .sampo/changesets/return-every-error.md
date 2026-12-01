---
cargo/jjpwrgem-parse: minor (Changed)
---

`Result` now carries every error as a `Vec<Error>`, and `validate_str`, `Document::parse`, `jsonlines::parse`, and the formatters return every error instead of the first. `Document::parse` returns `Parsed`, which is valid, recovered with errors, or failed, and the errors of the last two are always non-empty.
