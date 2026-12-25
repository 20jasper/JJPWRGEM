## serialize_struct

|                           | `simd_json` | `jjpwrgem` | `serde_json` | `sonic_rs` |
| :------------------------ | :---------: | :--------: | :----------: | :--------: |
| time (canada)             |   2.20 ms   |  1.57 ms   |   1.51 ms    |  1.53 ms   |
| throughput (canada)       | 1.28 GiB/s  | 1.80 GiB/s |  1.88 GiB/s  | 1.85 GiB/s |
| time (citm_catalog)       |  244.52 µs  | 286.14 µs  |  249.85 µs   | 234.54 µs  |
| throughput (citm_catalog) | 4.34 GiB/s  | 3.71 GiB/s |  4.25 GiB/s  | 4.53 GiB/s |
| time (twitter)            |  186.54 µs  | 173.32 µs  |  235.45 µs   | 123.21 µs  |
| throughput (twitter)      | 3.12 GiB/s  | 3.36 GiB/s |  2.47 GiB/s  | 4.72 GiB/s |
