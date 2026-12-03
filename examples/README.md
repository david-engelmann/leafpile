# Examples

Each example runs as written from the repository root and works only in a temporary directory, so it never writes to the repository. Its output, captured from a real run, is committed beside it.

- [quickstart.sh](quickstart.sh) checks a bundle and appends a daily log whose claim supersedes an older one. It rebuilds the claim registry, promotes the correction into curated memory and shows a hand edit to the promoted copy caught by the checker. Its captured output is [quickstart.out](quickstart.out).

```sh
sh examples/quickstart.sh
```

The script starts from the clean fixture in `crates/looseleaf-core/tests/fixtures/clean` and only reads it. It needs the pinned toolchain from `rust-toolchain.toml`, and if `CARGO_TARGET_DIR` is set it builds there.
