# Parser benchmarks

This file tracks performance measurements as the parser is improved. All
benchmarks are run by the project maintainer on the same machine, so machine
details do not need to be recorded. Run in release mode and keep the input file
and iteration count consistent when comparing changes.

The benchmark in `src/benchmark.rs` calls `JsonParser::from_file` on every
iteration. Its timing therefore always includes reading the file and parsing
its contents. This measurement can be used to evaluate future file-reading
optimizations, including block-based reading.

The benchmark is currently called from `main`. To run it, set the desired
iteration count in that call and execute:

```sh
cargo run --release
```

## Current baseline

- Input file: `samples/large-file.json` (26,141,343 bytes)
- Iterations: 100
- File read + parse timings (memory sampling disabled):
  - Total: 37.608 s
  - Minimum: 360.700 ms
  - Maximum: 402.935 ms
  - Average: 376.078 ms per iteration
  - Throughput: 66.29 MiB/s
- Sampled peak process memory (RSS), separate pass:
  - Minimum: 243.42 MiB
  - Maximum: 319.01 MiB
  - Average: 273.30 MiB

Append a new entry below when the parser is changed and benchmarked:

## YYYY-MM-DD — change summary

- Input file and size:
- Iterations:
- File read + parse average / throughput:
- Notes:
