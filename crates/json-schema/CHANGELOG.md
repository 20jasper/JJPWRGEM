# jjpwrgem-schema

## 0.3.0 — 2027-01-01

### Added

- [c498dc1](https://github.com/20jasper/JJPWRGEM/commit/c498dc10beaa08dac2dc8233fa1cdaafdc081191) schema errors can be turned into diagnostics.
- [16f7ed2](https://github.com/20jasper/JJPWRGEM/commit/16f7ed2f92a1f8aa03201b61d4848b614930a029) suggestions are recommended for similar looking keys or missing keys.
- [029854a](https://github.com/20jasper/JJPWRGEM/commit/029854af9eab039ccb33150a96de8642fdc0d44a) required keys are validated.
- [6122375](https://github.com/20jasper/JJPWRGEM/commit/61223750f539464c11ff87a895767ef02a0d00a4) `type` can be a list of names.

### Changed

- [2eb83f3](https://github.com/20jasper/JJPWRGEM/commit/2eb83f35e1a6e3f51ccaecdceddac1130a0183de) `Type` is removed. Use `PrimitiveType`.

## 0.2.1 ... 0.2.2 — 2026-12-27

Version bump only, to follow other packages.

## 0.2.0 — 2026-12-01

### Fixed

- [4a0ff73](https://github.com/20jasper/JJPWRGEM/commit/4a0ff730c41c18f7fc02722508097e915c9da7a6) normalize numbers to correctly detect integers and equality. E.g. 1.5e1 is an integer and equivalent to 15.

### Added

- [b0c3a62](https://github.com/20jasper/JJPWRGEM/commit/b0c3a62c6889859643df258f01e8262c46692737) validate `properties` recursively.
- [dd2afb3](https://github.com/20jasper/JJPWRGEM/commit/dd2afb3a33a15d7946f9440f16ae118117dfe642) validate `items` as a schema or a tuple of schemas.
- [ad4f32d](https://github.com/20jasper/JJPWRGEM/commit/ad4f32de0da87b34f1531fb9158b715a6f3f9f85) boolean schemas are always valid or invalid per their value

## 0.1.2 — 2026-11-25

Version bump only, to follow other packages.

## 0.1.1 — 2026-11-17

### Fixed

- [d209a12](https://github.com/20jasper/JJPWRGEM/commit/d209a12ee24961da18226ec88b7228b10b4bd9fd) fix broken doc links

