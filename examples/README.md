# Examples

Each example runs as written from the repository root and works only in a temporary directory, so it never writes to the repository. Its output, captured from a real run, is committed beside it.

- [quickstart.sh](quickstart.sh) checks a bundle and appends a daily log whose claim supersedes an older one. It rebuilds the claim registry, promotes the correction into curated memory and shows a hand edit to the promoted copy caught by the checker. Its captured output is [quickstart.out](quickstart.out).

- [determinism.sh](determinism.sh) deletes the generated claim registry and the eight layer indexes in two copies of the fixture, rebuilds them, and shows that the two results are byte identical and match the committed fixture. Its captured output is [determinism.out](determinism.out).
- [review-and-retire.sh](review-and-retire.sh) gives a topic a review date, shows it turn stale, stamps a verification and then retires the topic in favour of curated memory without deleting it. Its captured output is [review-and-retire.out](review-and-retire.out).

```sh
sh examples/quickstart.sh
sh examples/determinism.sh
sh examples/review-and-retire.sh
```

Each script starts from the clean fixture in `crates/looseleaf-core/tests/fixtures/clean` and only reads it. Each needs the pinned toolchain from `rust-toolchain.toml`, and if `CARGO_TARGET_DIR` is set it builds there.
