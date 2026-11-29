---
cargo/jjpwrgem-parse: patch (Changed)
---

mark error paths as cold and don't inline them, so parsing valid json is faster.
