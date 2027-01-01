# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 0.4.0 — 2027-01-01

### Added

- [12a5032](https://github.com/20jasper/JJPWRGEM/commit/12a503219cf9d265ed588245c196413d25cfd886) `jjp lsp --print-config-schema` prints the settings as JSON Schema.

## 0.3.4 — 2026-12-27

### Fixed

- [da983fc](https://github.com/20jasper/JJPWRGEM/commit/da983fcea7a175cde9fd641edc8315b97a0ee378) fix a language server crash when folding an unclosed object or array that ends in a non-ASCII character.
- [b5b0b28](https://github.com/20jasper/JJPWRGEM/commit/b5b0b28d32d771e71c881205fb1bcb03b6c5bb93) suggest fixes for unfinished numbers such as `1e`, `1.` and `-` when whitespace or a comment follows
- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) context for deep nesting is limited to the value that goes too deep instead of everything

## 0.3.3 — 2026-12-25

### Fixed

- [1e5517a](https://github.com/20jasper/JJPWRGEM/commit/1e5517a331661c571f3a57fc3cf37f4079083685) point trailing comma errors at the comma instead of the closing bracket, and suggest quoting numbers, `true`, `false` and `null` found where a key was expected. — Thanks @MarinBarac for your first contribution 🎉!
- [3cd0eda](https://github.com/20jasper/JJPWRGEM/commit/3cd0eda731d238cef66d999e14ba3871ee4c02fe) reject stray zero exponents, such as `[e0]`, instead of silently dropping them. reject whitespace between the mantissa and exponent, such as `[1 e5]`.

## 0.3.2 — 2026-12-21

### Performance

- [1c0a23a](https://github.com/20jasper/JJPWRGEM/commit/1c0a23a5ae472f7af22b2b5f3f92266a502b8644) cache line indexes, making selection ranges 8-35x faster and non-ascii folding ranges 2.6x faster.

### Changed

- [2e5b23d](https://github.com/20jasper/JJPWRGEM/commit/2e5b23d940bbbf14fc19f70f2c2072ae098224e4) suggest removing a trailing comma or trailing content directly instead of with "consider".

## 0.3.1 — 2026-12-01

### Added

- [ad4f32d](https://github.com/20jasper/JJPWRGEM/commit/ad4f32de0da87b34f1531fb9158b715a6f3f9f85) top level object schema validation. properties of objects are not yet validated
- [3e26054](https://github.com/20jasper/JJPWRGEM/commit/3e2605490b3f2afdbc4702cc0ac2d3cc88ad09a3) mark safe quick fixes as preferred.

### Changed

- [d630908](https://github.com/20jasper/JJPWRGEM/commit/d6309089c32a5a5eae0e3d456b7887bb8e3fe3ea) folding ranges, document symbols and selection ranges tolerate an invalid document.
- [4c71c7e](https://github.com/20jasper/JJPWRGEM/commit/4c71c7e005b97a00772ae3b9348c6251584cd6ca) publish every comma mistake as its own diagnostic.

## 0.3.0 — 2026-11-25

### Added

- [5f75684](https://github.com/20jasper/JJPWRGEM/commit/5f756844c645a5fc1d9a80a2d1e8aa938f9712e3) support jsonc diagnostics.
- [e42c731](https://github.com/20jasper/JJPWRGEM/commit/e42c731a9029f960e542fd08818364d974768e8c) add selection ranges.

### Fixed

- [12cb8b9](https://github.com/20jasper/JJPWRGEM/commit/12cb8b9ca8029fb8af523de05201284919430a0d) list correct jjp binary version on startup.

### Changed

- [9385563](https://github.com/20jasper/JJPWRGEM/commit/93855636e62d98e62904a4ecaec8466ccae86cdb) explain that comments are not allowed in json and suggest removing them.

## 0.2.0 — 2026-11-21

### Performance

- [001e1c1](https://github.com/20jasper/JJPWRGEM/commit/001e1c175137ce8c4017dab2dc8b2b8b38b2cacc) migrate off of tower-lsp-server to a customized lsp-server, removing Tokio and avoiding intermediate deserialization. Uses 1.6x less RAM and benches are on average 1.7x faster. Binary is 31% smaller.

### Added

- [55fae27](https://github.com/20jasper/JJPWRGEM/commit/55fae27f10f2252bc6e1cbba2cd19c87be0ecc69) add wasm build target.
- [062ef38](https://github.com/20jasper/JJPWRGEM/commit/062ef386b6cb6c82c5b0463a5c6f05faad2a3773) releases now include the wasm build.

## 0.1.6 — 2026-11-17

### Documentation

- [4ee81fa](https://github.com/20jasper/JJPWRGEM/commit/4ee81fa8e591e767287bd3831b88316bb5ef6350) docs: document the format settings in the extension and language server readmes, with a Helix example

### Fixed

- [d209a12](https://github.com/20jasper/JJPWRGEM/commit/d209a12ee24961da18226ec88b7228b10b4bd9fd) fix broken doc links

### Added

- [83336de](https://github.com/20jasper/JJPWRGEM/commit/83336de3065bd62a2ec970b787e1373900d4d9ac) the language server and VS Code extension read `jjpwrgem.format` settings (`mode`, `preferredWidth`, `endOfLine`) from initialization options and `workspace/didChangeConfiguration`. Settings that do not apply are ignored instead of failing

## 0.1.5 — 2026-11-13

### Added

- [e290179](https://github.com/20jasper/JJPWRGEM/commit/e290179a9384994623b0e60a50aa42e25135fc9a) add folding ranges
- [515dd1f](https://github.com/20jasper/JJPWRGEM/commit/515dd1f455756ba196192aadf51a484f9581ef3b) add document symbols

## 0.1.4 — 2026-11-12

### Added

- [dad7da6](https://github.com/20jasper/JJPWRGEM/commit/dad7da64c0f6d15ef823f2743b106b199a0059e4) add pull diagnostics

### Documentation

- [8cd1606](https://github.com/20jasper/JJPWRGEM/commit/8cd160680d871e923a1a36eb71cebea3f6287b20) docs: update performance claims

### Performance

- [9f2a798](https://github.com/20jasper/JJPWRGEM/commit/9f2a798305ece123ccad6e98a04ca7ed82fe8a98) use incremental document sync in the LSP with the line-index crate for edit position conversion, avoiding a full-document transfer on every edit. In LSP diagnostics benchmarks, peak memory is up to around 25% lower on the largest document.

## [0.1.3](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-lsp-v0.1.2...jjpwrgem-lsp-v0.1.3) - 2026-10-26

### Documentation

- add vscode extension URL
- update vscode and LSP perf claims
- add metadata and docs for vscode extension

## [0.1.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-lsp-v0.1.0...jjpwrgem-lsp-v0.1.1) - 2026-05-24

### Added

- add lsp with diagnostics, formatting, and code actions

### Deprecated

- deprecated!(parse): removed line and column numbers from error and display impl

### Fixed

- support utf16 and utf8 in LSP
