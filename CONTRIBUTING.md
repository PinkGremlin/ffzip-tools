# Contributing to ffzip-tools

Use stable Rust and run `cargo test --locked`. On Linux, run
`bash tests/run_tests.sh` for interoperability checks. That suite uses Python and
`unzip`, and also checks `7z` when installed.

Keep changes focused. Add or update a CLI test when changing flags, exit codes,
or the files a command produces. Update the README when usage changes. In the
pull request, list the platforms and commands you tested.

Archive-format and compression changes belong in
[ffzip-rs](https://github.com/PinkGremlin/ffzip-rs). Keep the utility's pinned
library revision and `Cargo.lock` in sync when updating the dependency.

Use [SECURITY.md](SECURITY.md) for private vulnerability reports.
