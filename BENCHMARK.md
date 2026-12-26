# Does Rust make bloodfetch faster?

On this machine the full command is effectively tied. Rust wins only 149 of
300 paired launches. A 0.32 ms difference in medians is weak evidence for a
rewrite. The version path regresses and the executable grows by 12.1%.

| Metric | Blood v0.1.2 | Rust release |
|---|---:|---:|
| Full median wall (ms) | 36.202 | 35.885 |
| Full p95 wall (ms) | 40.464 | 40.400 |
| Full median child CPU (ms) | 6.133 | 6.023 |
| Version median wall (ms) | 3.512 | 3.614 |
| Version p95 wall (ms) | 4.107 | 4.203 |
| Version median child CPU (ms) | 2.422 | 2.495 |
| Executable bytes | 285619 | 320224 |

Apple M2 Pro, macOS 27.3.1 arm64, 16 GiB, Rust 1.100.1, 240 brew and
31 cask entries. [Raw wall times](benchmarks/macos-arm64.csv) are in ns.
The harness checks identical piped stdout once per case, warms each binary
20 times, then alternates launch order for 300 pairs. It times process
launch through exit with stdout redirected to /dev/null, including Python
subprocess overhead. CPU is the change in child user plus system time.
The p95 is the 285th of 300 sorted samples. Rust won 108 version pairs.

These are warm launches on one machine. Terminal drawing, cold starts,
Linux and Windows are unmeasured. One preflight comparison failed before
timing. The next manual diff and benchmark comparison matched. Live fields
can change between reads. No fields are filtered. A separate trial loading
CoreGraphics on demand improved version latency but hurt full latency, so
the port keeps normal framework linking.

## Reproduce on macOS ARM64

```sh
cargo build --release --locked
gh release download v0.1.2 -R mortezaom/bloodfetch -D target \
  -p bloodfetch-macos-arm64 -p SHA256SUMS.txt
(cd target && grep 'bloodfetch-macos-arm64$' SHA256SUMS.txt | shasum -a 256 -c -)
chmod +x target/bloodfetch-macos-arm64
python3 benchmark.py target/bloodfetch-macos-arm64 target/release/bloodfetch
```

The script writes timings.csv in the working directory. If the output
check fails, diff both commands and investigate before retrying.
