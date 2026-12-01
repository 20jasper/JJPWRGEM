---
cargo/jjpwrgem-parse: patch (Performance)
cargo/jjpwrgem: patch (Performance)
---

mark error paths as cold and don't inline them, so parsing valid json is faster.
