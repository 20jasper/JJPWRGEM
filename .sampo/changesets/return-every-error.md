---
cargo/jjpwrgem-parse: minor (Changed)
---

`Result::Err` now holds a `Vec<Error>`. `Document::parse` returns `Parsed`, which is valid, recovered with errors, or failed. `uglify_str_into` is removed.
