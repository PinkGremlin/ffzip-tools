# ffzip-tools

Utilities for [ffzip-rs](https://github.com/PinkGremlin/ffzip-rs). The `ffzip`
command creates and extracts ZIP archives on Linux, macOS, and Windows.

## Build

```sh
cargo build --release --locked
```

The executable is `target/release/ffzip` on Linux and macOS, or
`target\release\ffzip.exe` on Windows.

## Usage

```text
ffzip [-j threads] [-l|--level 0..9] c <archive.zip> <path>...
ffzip [-j threads] x <archive.zip> [outdir]
```

```sh
ffzip c backup.zip notes.txt project/
ffzip x backup.zip restored
ffzip -j 8 -l 6 c backup.zip data.bin
```

Extraction defaults to the current directory. Compression accepts files and directories;
directories are stored recursively. Compression defaults to level 9; level 0 stores files
without compression. The default worker count is based on the available CPUs.

## Tests

Run `cargo test --locked` on any supported platform. On Linux, run
`bash tests/run_tests.sh` for ZIP compatibility checks with `unzip`, Python,
and `7z` when installed.
