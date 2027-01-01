# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 0.19.0 — 2027-01-01

### Added

- [12a5032](https://github.com/20jasper/JJPWRGEM/commit/12a503219cf9d265ed588245c196413d25cfd886) `SettingKind` serializes as JSON Schema with the `serde` feature. `SettingKind::Integer` has a `minimum`.
- [16f7ed2](https://github.com/20jasper/JJPWRGEM/commit/16f7ed2f92a1f8aa03201b61d4848b614930a029) `Patch::new` and `Patch::placeholder` are public.
- [98c4978](https://github.com/20jasper/JJPWRGEM/commit/98c49782611f9d7d5fa86d84a1b9cf5b03abc8b3) `Error::in_file` names the file an error came from.

## 0.18.0 — 2026-12-27

### Changed

- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) `ErrorKind::TokenAfterEnd` now carries the ending byte of the document instead of making the user track it
- [a17bbbd](https://github.com/20jasper/JJPWRGEM/commit/a17bbbdbb443b23dab65491fb426d7ad1fa22efe) `JsonMode::Uglify` now holds `UglifyOptions`.

### Fixed

- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) jsonlines fixes no longer affect future lines when trailing content is detected
- [b5b0b28](https://github.com/20jasper/JJPWRGEM/commit/b5b0b28d32d771e71c881205fb1bcb03b6c5bb93) suggest fixes for unfinished numbers such as `1e`, `1.` and `-` when whitespace or a comment follows
- [15e5c52](https://github.com/20jasper/JJPWRGEM/commit/15e5c527d9389951b4e9668099e57d057ab17332) context for deep nesting is limited to the value that goes too deep instead of everything

## 0.17.0 — 2026-12-25

### Changed

- [1e5517a](https://github.com/20jasper/JJPWRGEM/commit/1e5517a331661c571f3a57fc3cf37f4079083685) point trailing comma errors at the comma instead of the closing bracket, and suggest quoting numbers, `true`, `false` and `null` found where a key was expected. — Thanks @MarinBarac for your first contribution 🎉!

### Fixed

- [3cd0eda](https://github.com/20jasper/JJPWRGEM/commit/3cd0eda731d238cef66d999e14ba3871ee4c02fe) reject stray zero exponents, such as `[e0]`, instead of silently dropping them. reject whitespace between the mantissa and exponent, such as `[1 e5]`.

## 0.16.1 — 2026-12-21

### Changed

- [2e5b23d](https://github.com/20jasper/JJPWRGEM/commit/2e5b23d940bbbf14fc19f70f2c2072ae098224e4) suggest removing a trailing comma or trailing content directly instead of with "consider".

## 0.16.0 — 2026-12-01

### Added

- [0893627](https://github.com/20jasper/JJPWRGEM/commit/08936274d0a683059f99a5877776d4f127083451) add a `Node` view that carries its document, so invalid indexing is impossible. provides accessors like `as_str` and `kind` for exhaustive matching
- [3e26054](https://github.com/20jasper/JJPWRGEM/commit/3e2605490b3f2afdbc4702cc0ac2d3cc88ad09a3) add patch applicability so safe fixes can be told apart.
- [99dd8fd](https://github.com/20jasper/JJPWRGEM/commit/99dd8fde68f1e0f339fcfcc10a6402f42c89fd39) recover from missing colons, unclosed objects and arrays, and extra closing brackets.
- [e531a6b](https://github.com/20jasper/JJPWRGEM/commit/e531a6b40624bb8c9c768cc82d267fd0e070074d) parsing keeps going past missing, doubled and trailing commas and collects every error.
- [d630908](https://github.com/20jasper/JJPWRGEM/commit/d6309089c32a5a5eae0e3d456b7887bb8e3fe3ea) add `Document::is_closed` to tell whether recovery had to close a container.
- [4c71c7e](https://github.com/20jasper/JJPWRGEM/commit/4c71c7e005b97a00772ae3b9348c6251584cd6ca) suggest inserting a missing comma between array items and removing a leading comma.
- [e063070](https://github.com/20jasper/JJPWRGEM/commit/e0630703268c9fce34e02d4bbfbf583970b51b19) add settings and choice enum macros to define agnostic settings structs with rust like syntax.

### Changed

- [0893627](https://github.com/20jasper/JJPWRGEM/commit/08936274d0a683059f99a5877776d4f127083451) `Document::root` returns a `Node` instead of a `Value`.
- [9cac948](https://github.com/20jasper/JJPWRGEM/commit/9cac9485d98f3e79ea00206c0cde3170e4cb7a33) share one copy of the source text between the errors of a parse.
- [e063070](https://github.com/20jasper/JJPWRGEM/commit/e0630703268c9fce34e02d4bbfbf583970b51b19) move `CheckParser` and `CheckInputSettings` to the cli, take an optional short flag in `Spec::shorthand`, and add a string setting kind.
- [6cf7ee7](https://github.com/20jasper/JJPWRGEM/commit/6cf7ee70a1081429898d985ea7c23f40dbc77e13) report every error in a jsonlines document instead of stopping at the first.
- [6cf7ee7](https://github.com/20jasper/JJPWRGEM/commit/6cf7ee70a1081429898d985ea7c23f40dbc77e13) `Result::Err` now holds a `Vec<Error>`. `Document::parse` returns `Parsed`, which is valid, recovered with errors, or failed.

### Performance

- [6cf7ee7](https://github.com/20jasper/JJPWRGEM/commit/6cf7ee70a1081429898d985ea7c23f40dbc77e13) check jsonlines input without building a document for every line.
- [e969816](https://github.com/20jasper/JJPWRGEM/commit/e969816bc6c57d122f15f4fd929f461649d5a5b8) preallocate the output buffer for uglification. — Thanks @codspeed[bot]!
- [54750b7](https://github.com/20jasper/JJPWRGEM/commit/54750b7ddeaa8861f3316ccda80e0afa981e34c2) mark error paths as cold and don't inline them, so parsing valid json is faster. — Thanks @codspeed[bot]!
- [95ccb04](https://github.com/20jasper/JJPWRGEM/commit/95ccb0469f2f68bf4649ac3800b0e0b0ce79c250) pull recovery into a fallback path.

### Removed

- [0893627](https://github.com/20jasper/JJPWRGEM/commit/08936274d0a683059f99a5877776d4f127083451) remove `Value`, `Key`, `ObjectEntries` and `quoted` from the public API, use `Node` instead.

## 0.15.0 — 2026-11-25

### Changed

- [a103b5c](https://github.com/20jasper/JJPWRGEM/commit/a103b5c649d66af6250539d010f204b3004a6c0f) `Document::parse` and `validate_str` now take `SyntaxOptions`, which can allow trailing commas. `SyntaxOptions::JSON` keeps strict json.
- [9385563](https://github.com/20jasper/JJPWRGEM/commit/93855636e62d98e62904a4ecaec8466ccae86cdb) explain that comments are not allowed in json and suggest removing them.

### Added

- [e42c731](https://github.com/20jasper/JJPWRGEM/commit/e42c731a9029f960e542fd08818364d974768e8c) add `Value::is_container` and `Value::is_primitive`
- [d2939b8](https://github.com/20jasper/JJPWRGEM/commit/d2939b870a7a87b2ffda342c7cc363f797736493) accept `/* */` block comments with `SyntaxOptions::JSONC`.
- [1c5ede9](https://github.com/20jasper/JJPWRGEM/commit/1c5ede9e616fb6ce8171dcd03d5028c3a6ae3f6c) check jsonc with `--parser jsonc`.
- [e42c731](https://github.com/20jasper/JJPWRGEM/commit/e42c731a9029f960e542fd08818364d974768e8c) add `Value::child_at` and `Value::path_at`
- [9385563](https://github.com/20jasper/JJPWRGEM/commit/93855636e62d98e62904a4ecaec8466ccae86cdb) add `SyntaxOptions::comments` and `SyntaxOptions::JSONC` to accept `//` line comments.

## 0.14.4 — 2026-11-17

### Added

- [337a419](https://github.com/20jasper/JJPWRGEM/commit/337a419e0575590d3b57ae919ebfa374b8a9f997) add `settings` metadata describing every format option, for generating or describing settings in integrations like editor extensions
- [eff36b5](https://github.com/20jasper/JJPWRGEM/commit/eff36b510b5c7ec962cf875461f7228d704ffe06) add `--mode <pretty|uglify>` with `-u` as a shorthand for `--mode uglify`, and `format::FormatMode`
- [eff36b5](https://github.com/20jasper/JJPWRGEM/commit/eff36b510b5c7ec962cf875461f7228d704ffe06) add `format::FormatConfig` and its conversion into a `FormatRequest`, shared by every front end. Format option conflicts exit with code 2 and a usage line. An explicit `--preferred-width` conflicts even at its default

### Fixed

- [d209a12](https://github.com/20jasper/JJPWRGEM/commit/d209a12ee24961da18226ec88b7228b10b4bd9fd) fix broken doc links

## 0.14.3 — 2026-11-13

### Added

- [515dd1f](https://github.com/20jasper/JJPWRGEM/commit/515dd1f455756ba196192aadf51a484f9581ef3b) add `Value::span`, `Value::children` and `Value::traverse`
- [515dd1f](https://github.com/20jasper/JJPWRGEM/commit/515dd1f455756ba196192aadf51a484f9581ef3b) add `Document::source`
- [a6ca17f](https://github.com/20jasper/JJPWRGEM/commit/a6ca17f7e9018291f5336e22e92ce128d323052c) add `ast::quoted`

## 0.14.2 — 2026-11-12

### Added

- [9f2a798](https://github.com/20jasper/JJPWRGEM/commit/9f2a798305ece123ccad6e98a04ca7ed82fe8a98) add methods to access source text

## [0.14.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.14.0...jjpwrgem-parse-v0.14.1) - 2026-10-31

### Performance

- *(serde)* find escapes with the lexer's simd scan ([#514](https://github.com/20jasper/JJPWRGEM/pull/514))
- *(serde)* write numbers with itoa and zmij ([#513](https://github.com/20jasper/JJPWRGEM/pull/513))
- *(serde)* write map keys straight into the output ([#511](https://github.com/20jasper/JJPWRGEM/pull/511))
- *(parse)* return the error instead of unreachable! for the array open bracket ([#508](https://github.com/20jasper/JJPWRGEM/pull/508))
- *(format)* indent with compile time slices ([#504](https://github.com/20jasper/JJPWRGEM/pull/504))
- *(parse)* collect container children on a shared scratch stack ([#502](https://github.com/20jasper/JJPWRGEM/pull/502))
- *(parse)* inline the small helpers on the per token and per value paths ([#496](https://github.com/20jasper/JJPWRGEM/pull/496))
- *(parse)* split object parsing happy and sad path ([#495](https://github.com/20jasper/JJPWRGEM/pull/495))
- *(parse)* split sad and happy array paths ([#494](https://github.com/20jasper/JJPWRGEM/pull/494))
- *(parse)* split mantissa success and error path ([#493](https://github.com/20jasper/JJPWRGEM/pull/493))
- *(parse)* scan strings with simd ([#492](https://github.com/20jasper/JJPWRGEM/pull/492))

## [0.14.0](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.13.2...jjpwrgem-parse-v0.14.0) - 2026-06-01

### Added

- *(cli)* [**breaking**] replace --json-lines flag with --parser <type>
- *(parse)* [**breaking**] builders and structs for configurations
- [**breaking**] add range to value struct and visitor methods

### Deprecated

- *(cli)* [**breaking**] remove cr line ending option

## [0.13.2](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.13.1...jjpwrgem-parse-v0.13.2) - 2026-05-26

### Added

- *(parse)* JSON lines formatting and checking

## [0.13.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.13.0...jjpwrgem-parse-v0.13.1) - 2026-05-25

### Fixed

- out of bounds index on multibyte error source

## [0.13.0](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.12.1...jjpwrgem-parse-v0.13.0) - 2026-05-24

### Fixed

- set limit of 128 nesting depth

## [0.12.1](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.12.0...jjpwrgem-parse-v0.12.1) - 2026-05-23

### Fixed

- *(deps)* loosen dependency versions

## [0.12.0](https://github.com/20jasper/JJPWRGEM/compare/jjpwrgem-parse-v0.11.1...jjpwrgem-parse-v0.12.0) - 2026-05-23

### Deprecated

- [**breaking**] flatten parse module hierarchy and tighten internal visibility

## [0.11.0](https://github.com/20jasper/JJPWRGEM/releases/tag/jjpwrgem-parse-v0.11.0) - 2026-05-22

### Added

- [**breaking**] inline objects based on width
- [**breaking**] number only array will fill format instead of expanding
- [**breaking**] prettier number normalization
- improve exponent diagnostics
- provide rich utf8 error context to the cli
- *(parse)* add prettify_value_into and uglify_value_into
- serde feature for serializing serde::Serializable and serde_json::Value ([#91](https://github.com/20jasper/JJPWRGEM/pull/91))
- end of line option
- [**breaking**] preferred width
- [**breaking**] change pretty default indent to 2 spaces
- [**breaking**] non empty arrays put items on newline
- consistent key ordering

### Deprecated

- [**breaking**] error helpers, diagnostic constants, Emitter, join_into, UglifyEmitVisitor
- deprecated!(parse): removed line and column numbers from error and display impl

### Documentation

- add xtask to generate readmes

### Fixed

- account for delimiters in array width measurement
- parse value visitor now handles object key events properly
- spacial case empty object to be on one line

### Performance

- remove iterator abstraction layers
- bytewise parsing for exponents
- bytewise parsing for mantissa
- *(parse)* skip whitespace with portable SIMD (u8x32)
- *(parse)* replace next_if whitespace loop with peek fast path + byte scan
- uglify_serializable now uses faster serialization from the crate instead of deferring to serde_json
- don't build ast when uglifying from string slice
- don't build ast when validating syntax
- track count of digits instead of vec of chars
- only cache successful tokens in TokenStream
- write delimiters and indentation directly to buffer, avoiding intermediate allocations
- avoid using fmt machinery in hot paths, instead pushing directly
- TokenStream iterator instead of collecting into intermediary Vec
- join_into utility to declaratively avoid allocating delimiter strings
- write to single buffer instead of allocating buffer per JSON value
