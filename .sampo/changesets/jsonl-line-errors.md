---
cargo/jjpwrgem-parse: minor (Changed)
cargo/jjpwrgem: patch (Fixed)
cargo/jjpwrgem-lsp: patch (Fixed)
---

keep JSON Lines errors and suggested fixes on the line that has the error. removing trailing content no longer deletes the lines after it. nesting depth errors now point at the value that goes too deep instead of the whole input. `ErrorKind::TokenAfterEnd` also records where the trailing content ends.
