## prettify_ast

|                           | `serde_json` |  `sonic_rs`  | `simd_json`  | `jjpwrgem` |
| :------------------------ | :----------: | :----------: | :----------: | :--------: |
| time (canada)             |   3.80 ms    |   3.81 ms    |   3.21 ms    |  1.08 ms   |
| throughput (canada)       | 761.96 MiB/s | 760.54 MiB/s | 901.88 MiB/s | 2.63 GiB/s |
| time (citm_catalog)       |  741.04 µs   |  677.31 µs   |  469.21 µs   | 538.54 µs  |
| throughput (citm_catalog) |  1.43 GiB/s  |  1.57 GiB/s  |  2.26 GiB/s  | 1.97 GiB/s |
| time (twitter)            |  394.78 µs   |  253.31 µs   |  298.69 µs   | 192.58 µs  |
| throughput (twitter)      |  1.47 GiB/s  |  2.30 GiB/s  |  1.95 GiB/s  | 3.02 GiB/s |
