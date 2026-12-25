<!-- GENERATED FILE - update the templates in the xtask -->

# jjpwrgem JSON benchmarks

jjpwrgem is optimized for readonly operations on cached syntax trees. Notably pretty serialization from a syntax tree is up to ~3x faster than `sonic_rs` while also supporting width aware expansion. Deserialization is not yet fully optimized

Throughput benchmarks for deserializing into a syntax tree, serializing the syntax tree, and streaming serialization and deserialization

Run locally with `mise run bench-json` or individual `mise run bench json_deser`, `mise run bench json_prettify`, `mise run bench json_uglify`, and `mise run bench json_serialize`

Throughput is normalized by input and output bytes and benchmarks do not measure initial buffer allocation

The following JSON fixtures are used across benchmarks:

- [canada.json](/benches/data/canada.json) — 2.2MB, lots of lightly nested arrays, no strings

- [citm_catalog.json](/benches/data/citm_catalog.json) — 1.7MB, lots of lightly nested long objects, ASCII strings

- [twitter.json](/benches/data/twitter.json) — 0.6MB, lots of lightly nested short objects, multibyte strings

## deser

|                           | `serde_json` |  `jjpwrgem`  | `simd_json`  | `sonic_rs` |
| :------------------------ | :----------: | :----------: | :----------: | :--------: |
| time (canada)             |   4.89 ms    |   4.56 ms    |   2.98 ms    |  2.10 ms   |
| throughput (canada)       | 592.63 MiB/s | 635.28 MiB/s | 974.35 MiB/s | 1.35 GiB/s |
| time (citm_catalog)       |   1.72 ms    |   1.47 ms    |   1.02 ms    | 576.78 µs  |
| throughput (citm_catalog) | 630.84 MiB/s | 741.22 MiB/s |  1.04 GiB/s  | 1.84 GiB/s |
| time (twitter)            |  929.58 µs   |  564.06 µs   |  521.72 µs   | 260.48 µs  |
| throughput (twitter)      | 640.68 MiB/s |  1.03 GiB/s  |  1.11 GiB/s  | 2.23 GiB/s |

|                                     | `jjpwrgem_jsonc` |
| :---------------------------------- | :--------------: |
| time (citm_catalog_commented)       |     1.87 ms      |
| throughput (citm_catalog_commented) |   854.50 MiB/s   |
| time (huge_comment)                 |     7.07 µs      |
| throughput (huge_comment)           |   131.82 GiB/s   |
| time (long_comments)                |     1.36 µs      |
| throughput (long_comments)          |   68.71 GiB/s    |
| time (tsconfig)                     |     1.26 µs      |
| throughput (tsconfig)               |   712.61 MiB/s   |

## prettify_ast

|                           | `serde_json` |  `sonic_rs`  | `simd_json`  | `jjpwrgem` |
| :------------------------ | :----------: | :----------: | :----------: | :--------: |
| time (canada)             |   3.80 ms    |   3.81 ms    |   3.21 ms    |  1.08 ms   |
| throughput (canada)       | 761.96 MiB/s | 760.54 MiB/s | 901.88 MiB/s | 2.63 GiB/s |
| time (citm_catalog)       |  741.04 µs   |  677.31 µs   |  469.21 µs   | 538.54 µs  |
| throughput (citm_catalog) |  1.43 GiB/s  |  1.57 GiB/s  |  2.26 GiB/s  | 1.97 GiB/s |
| time (twitter)            |  394.78 µs   |  253.31 µs   |  298.69 µs   | 192.58 µs  |
| throughput (twitter)      |  1.47 GiB/s  |  2.30 GiB/s  |  1.95 GiB/s  | 3.02 GiB/s |

## uglify_ast

|                           | `simd_json` | `serde_json` | `sonic_rs` | `jjpwrgem` |
| :------------------------ | :---------: | :----------: | :--------: | :--------: |
| time (canada)             |   2.34 ms   |   1.65 ms    |  1.70 ms   | 558.97 µs  |
| throughput (canada)       | 1.21 GiB/s  |  1.71 GiB/s  | 1.66 GiB/s | 5.06 GiB/s |
| time (citm_catalog)       |  298.21 µs  |  336.04 µs   | 305.56 µs  | 224.63 µs  |
| throughput (citm_catalog) | 3.56 GiB/s  |  3.16 GiB/s  | 3.47 GiB/s | 4.73 GiB/s |
| time (twitter)            |  255.08 µs  |  245.29 µs   | 140.56 µs  |  95.84 µs  |
| throughput (twitter)      | 2.28 GiB/s  |  2.37 GiB/s  | 4.14 GiB/s | 6.07 GiB/s |

## uglify_tokens

|                           |  `jjpwrgem`   |
| :------------------------ | :-----------: |
| time (canada)             |    3.09 ms    |
| throughput (canada)       | 938.49 MiB/s  |
| time (citm_catalog)       |    1.06 ms    |
| throughput (citm_catalog) | 1022.51 MiB/s |
| time (twitter)            |   461.14 µs   |
| throughput (twitter)      |  1.26 GiB/s   |

## serialize_struct

|                           | `simd_json` | `jjpwrgem` | `serde_json` | `sonic_rs` |
| :------------------------ | :---------: | :--------: | :----------: | :--------: |
| time (canada)             |   2.20 ms   |  1.57 ms   |   1.51 ms    |  1.53 ms   |
| throughput (canada)       | 1.28 GiB/s  | 1.80 GiB/s |  1.88 GiB/s  | 1.85 GiB/s |
| time (citm_catalog)       |  244.52 µs  | 286.14 µs  |  249.85 µs   | 234.54 µs  |
| throughput (citm_catalog) | 4.34 GiB/s  | 3.71 GiB/s |  4.25 GiB/s  | 4.53 GiB/s |
| time (twitter)            |  186.54 µs  | 173.32 µs  |  235.45 µs   | 123.21 µs  |
| throughput (twitter)      | 3.12 GiB/s  | 3.36 GiB/s |  2.47 GiB/s  | 4.72 GiB/s |
