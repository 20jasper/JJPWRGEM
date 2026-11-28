---
cargo/jjpwrgem-parse: patch (Added)
---

add `parse_tolerant`, which keeps parsing past missing, doubled and trailing commas. it returns the error that stopped the parse separately from the errors recovered before it.
