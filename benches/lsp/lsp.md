<!-- GENERATED FILE - update the templates in the xtask -->

# LSP benchmarks

Server processing time and memory usage against VSCode's JSON LSP and light-json-lsp, driven by [lspresso](/crates/lspresso) with VSCode's client capabilities. Run locally with `mise run bench-lsp`

Cells read `server / total (memory)`: server is time spent in the language server and total includes the client request and responses, which vary based on size of messages. Server time is measured by lspresso's `Client::timings`, from the request being fully written to the first byte of the response. The `initialize` bench is wall clock, from process spawn to the initialize response

Note: vscode sends a large amount of range edit responses, which inflates the time quite a lot

These benchmarks are run with `AMD Ryzen 5 5600X 6-Core Processor (3.70 GHz)`

Diagnostic timing is edit to diagnostics availability: an immediate `textDocument/diagnostic` pull where the server supports it, otherwise its pushed `publishDiagnostics`

## small

[small.json](/benches/data/small.json) — 163B, small nested objects and arrays, mixed scalar values

Baseline performance for minimal parsing work

Note: memory values are RSS (resident set size), shown in megabytes.

| method           | jjpwrgem                | light-json-lsp           | vscode-json                |
| ---------------- | ----------------------- | ------------------------ | -------------------------- |
| initialize       | 671.7µs (3.4 MB)        | 1.2ms (5.3 MB)           | 49.5ms (63.2 MB)           |
| diagnostic       | 7.1µs / 14.3µs (3.6 MB) | 49.7ms / 50.3ms (5.7 MB) | 16.5µs / 24.2µs (97.4 MB)  |
| formatting       | 5.4µs / 11.9µs (3.5 MB) | 9.9µs / 16.9µs (5.6 MB)  | 17.0µs / 55.7µs (93.7 MB)  |
| document symbols | 9.8µs / 73.5µs (3.5 MB) | 12.6µs / 75.1µs (5.6 MB) | 18.4µs / 83.3µs (81.0 MB)  |
| folding ranges   | 5.0µs / 11.7µs (3.5 MB) | 14.1µs / 24.7µs (5.6 MB) | 11.2µs / 19.7µs (102.7 MB) |
| selection ranges | 6.0µs / 22.4µs (3.5 MB) | 10.8µs / 23.5µs (5.7 MB) | 12.0µs / 30.7µs (96.9 MB)  |

## twitter

[twitter.json](/benches/data/twitter.json) — 0.6MB, lots of lightly nested short objects, multibyte strings

Note: memory values are RSS (resident set size), shown in megabytes.

| method           | jjpwrgem                   | light-json-lsp            | vscode-json                 |
| ---------------- | -------------------------- | ------------------------- | --------------------------- |
| initialize       | 671.7µs (3.4 MB)           | 1.2ms (5.3 MB)            | 49.5ms (63.2 MB)            |
| diagnostic       | 1.6ms / 1.6ms (6.7 MB)     | 59.4ms / 61.0ms (16.0 MB) | 5.9ms / 6.0ms (189.9 MB)    |
| formatting       | 539.1µs / 1.2ms (6.8 MB)   | 4.5ms / 6.0ms (16.1 MB)   | 10.6ms / 71.2ms (177.1 MB)  |
| document symbols | 3.2ms / 64.2ms (9.0 MB)    | 7.9ms / 187.2ms (17.4 MB) | 19.1ms / 208.2ms (192.1 MB) |
| folding ranges   | 303.2µs / 945.9µs (5.8 MB) | 11.0ms / 13.1ms (15.7 MB) | 2.9ms / 4.5ms (109.6 MB)    |
| selection ranges | 8.6µs / 37.7µs (5.6 MB)    | 21.0µs / 41.3µs (14.3 MB) | 17.4µs / 58.0µs (109.5 MB)  |

## citm catalog

[citm_catalog.json](/benches/data/citm_catalog.json) — 1.7MB, lots of lightly nested long objects, ASCII strings

Note: memory values are RSS (resident set size), shown in megabytes.

| method           | jjpwrgem                 | light-json-lsp             | vscode-json                 |
| ---------------- | ------------------------ | -------------------------- | --------------------------- |
| initialize       | 671.7µs (3.4 MB)         | 1.2ms (5.3 MB)             | 49.5ms (63.2 MB)            |
| diagnostic       | 2.2ms / 2.3ms (7.6 MB)   | 65.9ms / 68.0ms (23.6 MB)  | 17.7ms / 17.8ms (298.3 MB)  |
| formatting       | 953.5µs / 1.8ms (8.7 MB) | 12.6ms / 15.5ms (25.3 MB)  | 30.3ms / 222.5ms (325.4 MB) |
| document symbols | 3.4ms / 48.0ms (9.5 MB)  | 16.1ms / 405.0ms (30.5 MB) | 67.2ms / 462.8ms (303.6 MB) |
| folding ranges   | 1.4ms / 5.0ms (7.7 MB)   | 27.2ms / 40.8ms (24.7 MB)  | 11.2ms / 20.1ms (167.1 MB)  |
| selection ranges | 9.3µs / 37.6µs (7.2 MB)  | 20.9µs / 45.1µs (22.5 MB)  | 18.5µs / 55.5µs (136.5 MB)  |

## canada

[canada.json](/benches/data/canada.json) — 2.2MB, lots of lightly nested arrays, no strings

Note: memory values are RSS (resident set size), shown in megabytes.

| method           | jjpwrgem                  | light-json-lsp              | vscode-json                   |
| ---------------- | ------------------------- | --------------------------- | ----------------------------- |
| initialize       | 671.7µs (3.4 MB)          | 1.2ms (5.3 MB)              | 49.5ms (63.2 MB)              |
| diagnostic       | 6.4ms / 6.5ms (18.6 MB)   | 90.8ms / 94.7ms (51.7 MB)   | 40.5ms / 40.7ms (477.9 MB)    |
| formatting       | 2.5ms / 6.9ms (21.6 MB)   | 47.2ms / 58.1ms (64.4 MB)   | 121.7ms / 989.8ms (563.2 MB)  |
| document symbols | 2.3ms / 49.1ms (17.7 MB)  | 63.9ms / 1878.6ms (52.7 MB) | 162.0ms / 1839.0ms (431.6 MB) |
| folding ranges   | 2.3ms / 3.0ms (15.8 MB)   | 51.0ms / 52.2ms (49.2 MB)   | 17.8ms / 18.5ms (169.9 MB)    |
| selection ranges | 15.7µs / 47.7µs (15.6 MB) | 17.1µs / 39.2µs (48.8 MB)   | 111.7µs / 151.9µs (166.7 MB)  |
