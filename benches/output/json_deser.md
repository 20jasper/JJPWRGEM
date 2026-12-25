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
