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
