# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 0.9.0 — 2027-01-01

### Added

- [98c4978](https://github.com/20jasper/JJPWRGEM/commit/98c49782611f9d7d5fa86d84a1b9cf5b03abc8b3) `jjp check --experimental-schema-use-at-your-own-risk` checks input against a JSON Schema.
- [12a5032](https://github.com/20jasper/JJPWRGEM/commit/12a503219cf9d265ed588245c196413d25cfd886) `jjp lsp --print-config-schema` prints the settings as JSON Schema.

## 0.8.4 — 2026-12-27

### Fixed

- [a17bbbd](https://github.com/20jasper/JJPWRGEM/commit/a17bbbdbb443b23dab65491fb426d7ad1fa22efe) end formatted output with the configured end of line instead of always `\n`.
- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) jsonlines fixes no longer affect future lines when trailing content is detected
- [da983fc](https://github.com/20jasper/JJPWRGEM/commit/da983fcea7a175cde9fd641edc8315b97a0ee378) fix a language server crash when folding an unclosed object or array that ends in a non-ASCII character.
- [8fd8a54](https://github.com/20jasper/JJPWRGEM/commit/8fd8a5460c96ff10c2b7431b162554aec980e2ee) fix Windows builds panicking on startup, caused by CRLF line endings in the help text examples built into the binary.
- [b5b0b28](https://github.com/20jasper/JJPWRGEM/commit/b5b0b28d32d771e71c881205fb1bcb03b6c5bb93) suggest fixes for unfinished numbers such as `1e`, `1.` and `-` when whitespace or a comment follows
- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) context for deep nesting is limited to the value that goes too deep instead of everything
- [c0b9889](https://github.com/20jasper/JJPWRGEM/commit/c0b988917dcb633d682391fb89dc16c499660f54) report a stdin read failure as an error and exit with failure instead of panicking. — Thanks @jay23606 for your first contribution 🎉!

## 0.8.3 — 2026-12-25

### Fixed

- [1e5517a](https://github.com/20jasper/JJPWRGEM/commit/1e5517a331661c571f3a57fc3cf37f4079083685) point trailing comma errors at the comma instead of the closing bracket, and suggest quoting numbers, `true`, `false` and `null` found where a key was expected. — Thanks @MarinBarac for your first contribution 🎉!
- [3cd0eda](https://github.com/20jasper/JJPWRGEM/commit/3cd0eda731d238cef66d999e14ba3871ee4c02fe) reject stray zero exponents, such as `[e0]`, instead of silently dropping them. reject whitespace between the mantissa and exponent, such as `[1 e5]`.

### Changed

- [f8b8f2c](https://github.com/20jasper/JJPWRGEM/commit/f8b8f2c9caf60b1701c6e1441c48ca6b1da6a7e5) optimize `clap_builder` and `annotate-snippets` for size, shrinking release binaries by about 7%.

## 0.8.2 — 2026-12-21

### Performance

- [1c0a23a](https://github.com/20jasper/JJPWRGEM/commit/1c0a23a5ae472f7af22b2b5f3f92266a502b8644) cache line indexes, making selection ranges 8-35x faster and non-ascii folding ranges 2.6x faster.

### Changed

- [2e5b23d](https://github.com/20jasper/JJPWRGEM/commit/2e5b23d940bbbf14fc19f70f2c2072ae098224e4) suggest removing a trailing comma or trailing content directly instead of with "consider".

## 0.8.1 — 2026-12-01

### Performance

- [6cf7ee7](https://github.com/20jasper/JJPWRGEM/commit/6cf7ee70a1081429898d985ea7c23f40dbc77e13) check jsonlines input without building a document for every line.
- [e969816](https://github.com/20jasper/JJPWRGEM/commit/e969816bc6c57d122f15f4fd929f461649d5a5b8) preallocate the output buffer for uglification. — Thanks @codspeed[bot]!
- [54750b7](https://github.com/20jasper/JJPWRGEM/commit/54750b7ddeaa8861f3316ccda80e0afa981e34c2) mark error paths as cold and don't inline them, so parsing valid json is faster. — Thanks @codspeed[bot]!
- [95ccb04](https://github.com/20jasper/JJPWRGEM/commit/95ccb0469f2f68bf4649ac3800b0e0b0ce79c250) pull recovery into a fallback path.

### Added

- [99dd8fd](https://github.com/20jasper/JJPWRGEM/commit/99dd8fde68f1e0f339fcfcc10a6402f42c89fd39) recover from missing colons, unclosed objects and arrays, and extra closing brackets.
- [e531a6b](https://github.com/20jasper/JJPWRGEM/commit/e531a6b40624bb8c9c768cc82d267fd0e070074d) parsing keeps going past missing, doubled and trailing commas and collects every error.

### Changed

- [4c71c7e](https://github.com/20jasper/JJPWRGEM/commit/4c71c7e005b97a00772ae3b9348c6251584cd6ca) report every comma mistake in a document instead of stopping at the first.
- [6cf7ee7](https://github.com/20jasper/JJPWRGEM/commit/6cf7ee70a1081429898d985ea7c23f40dbc77e13) report every error in a jsonlines document instead of stopping at the first.

## 0.8.0 — 2026-11-25

### Added

- [5f75684](https://github.com/20jasper/JJPWRGEM/commit/5f756844c645a5fc1d9a80a2d1e8aa938f9712e3) support jsonc diagnostics.
- [e42c731](https://github.com/20jasper/JJPWRGEM/commit/e42c731a9029f960e542fd08818364d974768e8c) add selection ranges.
- [1c5ede9](https://github.com/20jasper/JJPWRGEM/commit/1c5ede9e616fb6ce8171dcd03d5028c3a6ae3f6c) check jsonc with `--parser jsonc`.

### Fixed

- [12cb8b9](https://github.com/20jasper/JJPWRGEM/commit/12cb8b9ca8029fb8af523de05201284919430a0d) list correct jjp binary version on startup.

### Changed

- [9385563](https://github.com/20jasper/JJPWRGEM/commit/93855636e62d98e62904a4ecaec8466ccae86cdb) explain that comments are not allowed in json and suggest removing them.

## 0.7.8 — 2026-11-21

### Performance

- [001e1c1](https://github.com/20jasper/JJPWRGEM/commit/001e1c175137ce8c4017dab2dc8b2b8b38b2cacc) migrate off of tower-lsp-server to a customized lsp-server, removing Tokio and avoiding intermediate deserialization. Uses 1.6x less RAM and benches are on average 1.7x faster. Binary is 31% smaller.

## 0.7.7 — 2026-11-17

### Changed

- [98df779](https://github.com/20jasper/JJPWRGEM/commit/98df77924ee0129e082ae49acf60923917d2cfc5) strip debug symbol tables from release binary, lowering size by around 20%
- [5df0ae2](https://github.com/20jasper/JJPWRGEM/commit/5df0ae2d872b7bde23ff8ae66d289ed57b0170a4) linux binaries now run on glibc 2.28 and newer, including RHEL 8
- [eff36b5](https://github.com/20jasper/JJPWRGEM/commit/eff36b510b5c7ec962cf875461f7228d704ffe06) add `format::FormatConfig` and its conversion into a `FormatRequest`, shared by every front end. Format option conflicts exit with code 2 and a usage line. An explicit `--preferred-width` conflicts even at its default

### Documentation

- [4ee81fa](https://github.com/20jasper/JJPWRGEM/commit/4ee81fa8e591e767287bd3831b88316bb5ef6350) docs: document the format settings in the extension and language server readmes, with a Helix example

### Fixed

- [d209a12](https://github.com/20jasper/JJPWRGEM/commit/d209a12ee24961da18226ec88b7228b10b4bd9fd) fix broken doc links
- [5df0ae2](https://github.com/20jasper/JJPWRGEM/commit/5df0ae2d872b7bde23ff8ae66d289ed57b0170a4) npm installer now accepts glibc 2.28 and newer, and says when glibc is too old or musl is in use instead of failing with "not supported"

### Added

- [eff36b5](https://github.com/20jasper/JJPWRGEM/commit/eff36b510b5c7ec962cf875461f7228d704ffe06) add `--mode <pretty|uglify>` with `-u` as a shorthand for `--mode uglify`, and `format::FormatMode`
- [bd4555b](https://github.com/20jasper/JJPWRGEM/commit/bd4555bfcbbd7feb006e13c2b7d8a615ba1a90a5) native windows arm binaries
- [83336de](https://github.com/20jasper/JJPWRGEM/commit/83336de3065bd62a2ec970b787e1373900d4d9ac) the language server and VS Code extension read `jjpwrgem.format` settings (`mode`, `preferredWidth`, `endOfLine`) from initialization options and `workspace/didChangeConfiguration`. Settings that do not apply are ignored instead of failing

## 0.7.6 — 2026-11-13

### Added

- [e290179](https://github.com/20jasper/JJPWRGEM/commit/e290179a9384994623b0e60a50aa42e25135fc9a) add folding ranges
- [515dd1f](https://github.com/20jasper/JJPWRGEM/commit/515dd1f455756ba196192aadf51a484f9581ef3b) add document symbols

## 0.7.5 — 2026-11-12

### Added

- [dad7da6](https://github.com/20jasper/JJPWRGEM/commit/dad7da64c0f6d15ef823f2743b106b199a0059e4) add pull diagnostics

### Documentation

- [8cd1606](https://github.com/20jasper/JJPWRGEM/commit/8cd160680d871e923a1a36eb71cebea3f6287b20) docs: update performance claims

### Performance

- [9f2a798](https://github.com/20jasper/JJPWRGEM/commit/9f2a798305ece123ccad6e98a04ca7ed82fe8a98) use incremental document sync in the LSP with the line-index crate for edit position conversion, avoiding a full-document transfer on every edit. In LSP diagnostics benchmarks, peak memory is up to around 25% lower on the largest document.

## [0.7.4](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.7.3...jjpwrgem-v0.7.4) - 2026-10-31

### Performance

- *(serde)* write numbers with itoa and zmij ([#513](https://github.com/20jasper/JJPWRGEM/pull/513))
- *(serde)* find escapes with the lexer's simd scan ([#514](https://github.com/20jasper/JJPWRGEM/pull/514))
- *(serde)* write map keys straight into the output ([#511](https://github.com/20jasper/JJPWRGEM/pull/511))

## [0.7.3](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.7.2...jjpwrgem-v0.7.3) - 2026-10-30

### Documentation

- refresh benchmarks ([#500](https://github.com/20jasper/JJPWRGEM/pull/500))

### Performance

lowers memory usage and improves speed significantly across the board

#### CLI time (median of 100 runs)

| file         | command     |   v0.7.2 |     main |  change |
| ------------ | ----------- | -------: | -------: | ------: |
| canada       | `format -u` | 14.32 ms |  9.27 ms | −35.3% |
| canada       | `format`    | 27.82 ms | 19.07 ms | −31.5% |
| canada       | `check`     | 12.32 ms |  7.82 ms | −36.6% |
| citm_catalog | `format -u` |  5.27 ms |  3.80 ms | −28.0% |
| citm_catalog | `format`    |  9.15 ms |  6.54 ms | −28.5% |
| citm_catalog | `check`     |  4.49 ms |  3.62 ms | −19.5% |
| twitter      | `format -u` |  3.10 ms |  2.38 ms | −23.2% |
| twitter      | `format`    |  4.32 ms |  3.33 ms | −22.9% |
| twitter      | `check`     |  2.64 ms |  2.13 ms | −19.3% |

#### CLI peak memory

| file         | command     | v0.7.2 |   main |  change |
| ------------ | ----------- | -----: | -----: | ------: |
| canada       | `format -u` | 7.9 MB | 7.8 MB |  −1.2% |
| canada       | `format`    | 22.9 MB | 17.0 MB | −25.7% |
| canada       | `check`     | 5.9 MB | 5.7 MB |  −3.9% |
| citm_catalog | `format -u` | 4.6 MB | 4.2 MB |  −9.0% |
| citm_catalog | `format`    | 8.8 MB | 6.9 MB | −21.8% |
| citm_catalog | `check`     | 4.1 MB | 3.8 MB |  −7.2% |
| twitter      | `format -u` | 4.0 MB | 3.7 MB |  −7.2% |
| twitter      | `format`    | 5.6 MB | 4.7 MB | −16.3% |
| twitter      | `check`     | 3.6 MB | 3.2 MB | −10.0% |

#### LSP server (open, 20 full-document edits, format)

| file         | memory v0.7.2 | memory main |  change | edit → diagnostics v0.7.2 | edit → diagnostics main |  change |
| ------------ | ------------: | ----------: | ------: | ------------------------: | ----------------------: | ------: |
| canada       |       50.4 MB |     37.4 MB | −25.8% |                   28.7 ms |                 23.2 ms | −19.2% |
| citm_catalog |       19.1 MB |     14.8 MB | −22.4% |                   11.2 ms |                  9.4 ms | −16.7% |
| twitter      |       11.5 MB |     10.0 MB | −12.8% |                    6.4 ms |                  5.7 ms | −10.0% |


- *(cli)* validate utf8 with simdutf8 ([#507](https://github.com/20jasper/JJPWRGEM/pull/507))
- *(cli)* print the output in one newline terminated write ([#505](https://github.com/20jasper/JJPWRGEM/pull/505))
- *(format)* indent with compile time slices ([#504](https://github.com/20jasper/JJPWRGEM/pull/504))
- build releases with fat lto, one codegen unit and abort on panic ([#497](https://github.com/20jasper/JJPWRGEM/pull/497))
- *(parse)* return the error instead of unreachable! for the array open bracket ([#508](https://github.com/20jasper/JJPWRGEM/pull/508))
- *(parse)* collect container children on a shared scratch stack ([#502](https://github.com/20jasper/JJPWRGEM/pull/502))
- *(parse)* inline the small helpers on the per token and per value paths ([#496](https://github.com/20jasper/JJPWRGEM/pull/496))
- *(parse)* split object parsing happy and sad path ([#495](https://github.com/20jasper/JJPWRGEM/pull/495))
- *(parse)* split sad and happy array paths ([#494](https://github.com/20jasper/JJPWRGEM/pull/494))
- *(parse)* split mantissa success and error path ([#493](https://github.com/20jasper/JJPWRGEM/pull/493))
- *(parse)* scan strings with simd ([#492](https://github.com/20jasper/JJPWRGEM/pull/492))

## [0.7.2](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.7.1...jjpwrgem-v0.7.2) - 2026-10-26

### Documentation

- update vscode and LSP perf claims
- add vscode extension URL
- add metadata and docs for vscode extension

### Fixed

- *(deps)* update tokio to 1.54.1 for RUSTSEC-2026-0386
- *(deps)* update rust deps (minor + patch) ([#393](https://github.com/20jasper/JJPWRGEM/pull/393))

## [0.7.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.7.0...jjpwrgem-v0.7.1) - 2026-06-06

### Documentation

- add readme to npm package

## [0.7.0](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.6.3...jjpwrgem-v0.7.0) - 2026-06-01

### Added

- *(cli)* [**breaking**] replace --json-lines flag with --parser <type>
- *(parse)* [**breaking**] builders and structs for configurations
- [**breaking**] add range to value struct and visitor methods

### Deprecated

- *(cli)* [**breaking**] remove cr line ending option

## [0.6.3](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.6.2...jjpwrgem-v0.6.3) - 2026-05-26

### Added

- *(cli)* json lines support
- *(parse)* JSON lines formatting and checking

## [0.6.2](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.6.1...jjpwrgem-v0.6.2) - 2026-05-25

### Fixed

- out of bounds index on multibyte error source

## [0.6.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.6.0...jjpwrgem-v0.6.1) - 2026-05-24

### Added

- add lsp with diagnostics, formatting, and code actions

### Deprecated

- deprecated!(parse): removed line and column numbers from error and display impl

### Fixed

- set limit of 128 nesting depth
- support utf16 and utf8 in LSP

### Tests

- fuzz json parsing

## [0.6.0](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-v0.5.5...jjpwrgem-v0.6.0) - 2026-05-24

### Added

- [**breaking**] inline objects based on width
- [**breaking**] number only array will fill format instead of expanding
- [**breaking**] prettier number normalization
- improve exponent diagnostics
- provide rich utf8 error context to the cli
- [**breaking**] change pretty default indent to 2 spaces
- [**breaking**] non empty arrays put items on newline

### Documentation

- add xtask to generate readmes

### Fixed

- jjpwrgem crate include snapshots ([#278](https://github.com/20jasper/JJPWRGEM/pull/278))
- account for delimiters in array width measurement
- parse value visitor now handles object key events properly
- spacial case empty object to be on one line
- *(deps)* update rust crate toml to v1 ([#168](https://github.com/20jasper/JJPWRGEM/pull/168))

### Performance

- remove iterator abstraction layers
- bytewise parsing for exponents
- bytewise parsing for mantissa
- *(parse)* skip whitespace with portable SIMD (u8x32)
- *(parse)* replace next_if whitespace loop with peek fast path + byte scan
- uglify_serializable now uses faster serialization from the crate instead of deferring to serde_json

### Tests

- add prettier conformance suite and test runners
- add gungraun instruction-count benchmarks

## [0.5.5](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.5) - 2026-4-12

### Added

- Add bytes2chars crate
- Add InvalidSequenceLength error variant
- Add prettify_value_into and uglify_value_into
- Provide rich utf8 error context to the cli

### Documentation

- Fix changelog generation to include breaking features
- Organize benchmarks into multiple files, and replace manual throughput charts
- Reflect CPU requirements in readme and update stability

### Fixed

- Parse value visitor now handles object key events properly

### Performance

- Uglify_serializable now uses faster serialization from the crate instead of deferring to serde_json
- Replace next_if whitespace loop with peek fast path + byte scan
- Skip whitespace with portable SIMD (u8x32)

## [0.5.4](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.4) - 2025-12-23

### Added

- experimental vscode extension

### Performance

- don't build ast when validating syntax
- don't build ast when uglifying

```bash
Summary
  jjp format -u  < xtask/bench/data/json-benchmark/data/canada.json ran
    1.50 ± 0.05 times faster than jjpv0.5.3 format -u  < xtask/bench/data/json-benchmark/data/canada.json
  jjp check  < xtask/bench/data/json-benchmark/data/canada.json ran
    1.64 ± 0.04 times faster than jjpv0.5.3 check  < xtask/bench/data/json-benchmark/data/canada.json
  jjpv0.5.3 format   < xtask/bench/data/json-benchmark/data/canada.json ran
    1.00 ± 0.03 times faster than jjp format  < xtask/bench/data/json-benchmark/data/canada.json
```

## [0.5.3](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.2) - 2025-12-15

### fixed

- removed tarball from npm release

## [0.5.2](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.2) - 2025-12-15

### Added

- use custom npm package builder and release instead of dists'

### Removed

- unused console.table in npm installer

## [0.5.1](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.1) - 2025-12-14

### Added

- end of line option

## [0.5.0](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.5.0) - 2025-12-13

### Added

- preferred width

### Documentation

- *perf*: npm installation overhead
- *perf*: add benchmarks docs and include throughput and speed benchmarks

### Performance
- benchmarks for uglification and prettifying with various CLI tools

## [0.4.0](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.4.0) - 2025-12-10

### Changed

- default prettified indentation is now two spaces
- non-empty arrays write each item on its own line
- keep empty objects on a single line

### Tests

- add coverage for hard-to-format inputs
- add regression test for deeply nested JSON

## [0.3.3](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.3.3) - 2025-12-09

### Fixed

- show error message when no input comes to stdin

### Performance

- only cache successful tokens in TokenStream
- track count of digits instead of vec of chars

## [0.3.2](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.3.2) - 2025-12-08

### Performance

- write delimiters and indentation directly to buffer, avoiding intermediate allocations

## [0.3.1](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.3.1) - 2025-12-08

### Performance

- avoid using fmt machinery in hot paths, instead pushing directly

## [0.3.0](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.3.0) - 2025-12-08

### Added

- axolotl logo in version screen
- consistent key ordering

### Deprecated

- removed help subcommand

### Documentation

- autogenerate examples and add examples to subcommands
- update readme with correct command
- add xtask to generate readmes

### Performance

- TokenStream iterator instead of collecting into intermediary Vec


## [0.2.2](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.2.2) - 2025-12-07

### Documentation

- add mise installer steps
- update readme with new command format and installation instructions. removes extra notes

### Performance

- join_into utility to declaratively avoid allocating delimiter strings
- write to single buffer instead of allocating buffer per JSON value
- don't use anstream for content without ansi

## [0.2.0](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.2.0) - 2025-12-06

### Added

- subcommands - check and format with uglify flag


## [0.1.5](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.1.5) - 2025-12-05

Test for publishing flow


## [0.1.4](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-v0.1.4) - 2025-12-05

### Feature
- pretty format JSON
- error messages on failure

