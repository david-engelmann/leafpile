# Why looseleaf

This page sets out the problem looseleaf solves, why it matters now, how it works and what it does on a real run. Every number below comes from a command shown on this page, and the output each one quotes is committed in [examples/](../examples/).

## The problem

An agent that works with a person for weeks builds up a memory of that person. It learns their name, their preferences, their standing instructions and the facts of their work. That memory goes stale. A preference changes, a meeting moves, a fact is corrected. When the memory is a pile of notes, a correction either overwrites the old note and loses the history, or sits beside it and leaves the agent holding two answers.

When that memory lives in a hosted store or a vector index, the person it describes cannot read it, cannot correct it by hand and cannot take it to another tool. They cannot tell what the agent believes about them, where the belief came from or when it changed.

## Why it matters now

An agent that keeps memory across sessions keeps it for as long as the person keeps using the agent, so the memory outlives any single conversation and keeps growing. A memory that grows without a rule for what replaces what, and that its owner cannot inspect, becomes harder to trust the longer it is kept.

The Open Knowledge Format gives knowledge bundles a shared file layout at version 0.3. That gives a memory written to it a format other tools can read without any looseleaf code.

## The mechanism

Looseleaf keeps the memory as a bundle of plain Markdown files with YAML frontmatter, laid out as a profile of OKF v0.3. The normative rules are in [PROFILE.md](PROFILE.md).

- **Claims are the unit of memory.** Each claim is a list item carrying a stable identity, the verbatim quote it came from and its sources.
- **Daily logs are append only.** A correction is a new claim in a later log that names the claim it supersedes. The old wording is never edited.
- **Curated memory is promoted, not rewritten.** A synthesis pass copies a claim into the curated layer with its identity, quote and sources unchanged. The checker reports any promoted copy whose wording differs from its daily original, because a changed copy is a new claim.
- **The registry holds every chain.** `claims.md` is generated from the daily and curated layers. A superseded claim is listed as withheld, with its replacement, its date and its reason on one line.
- **Concepts are retired, never deleted.** A replaced concept is marked deprecated and points at its replacement. Review dates and verification stamps are recorded in frontmatter.
- **The tool never calls a model.** The judgment about what to promote and what to retire lives in a written contract, [the synthesis skill](../skills/looseleaf-synthesis/SKILL.md), which a host agent follows. The `looseleaf` command checks the result against that contract and does the mechanical writes.
- **Some acts stay with the owner.** The tool will not retire a standing directive, name a relationship on a person file, delete a file or run the first pass over a new collection on its own.

## Measured results

All runs below were captured from this repository on the pinned toolchain in `rust-toolchain.toml`.

| What was measured | Result | Captured in |
| --- | --- | --- |
| Workspace test suite | 330 tests passed, 0 failed | `cargo test --workspace --locked` |
| A correction end to end | The check fails with 2 errors when a superseding claim is appended and the registry is stale. It then passes with 0 errors after the registry is rebuilt and the correction promoted. | [quickstart.out](../examples/quickstart.out) |
| A hand edit to promoted memory | Caught as `CLAIM_PROMOTION_DRIFT`, 1 error, exit 1 | [quickstart.out](../examples/quickstart.out) |
| Old claims kept | After promotion both superseded claims stay in the registry as withheld, each on one line with its replacement, its date and its reason | [quickstart.out](../examples/quickstart.out) |
| Deterministic regeneration | Delete the registry and all 8 layer indexes in two copies and rebuild them. The two copies are byte identical and match the committed fixture. The registry checksum is the same in all three copies. | [determinism.out](../examples/determinism.out) |
| Review and retirement | A topic with a review date of 2026-11-15 is not stale on 2026-11-10 and is stale on 2026-12-01. After it is deprecated in favour of curated memory the check passes, and the file is still in the bundle. | [review-and-retire.out](../examples/review-and-retire.out) |
| Run time | About half a second for the quickstart script after the first build, on the machine that captured these runs | `time sh examples/quickstart.sh` |

## Reproduce

From a clone of this repository, run

```sh
cargo test --workspace --locked
sh examples/quickstart.sh
sh examples/determinism.sh
sh examples/review-and-retire.sh
```

Each script copies the clean test fixture into a temporary directory and works only there. Its output should match the `.out` file committed beside it.

## Talking points

- The memory is plain files the user owns. A person can read the whole memory in a text editor, and any OKF v0.3 consumer can open it.
- Nothing is silently forgotten. A corrected claim stays on the record as withheld, with what replaced it and why.
- Provenance is per claim. Every claim carries its verbatim quote and its source, and promotion is checked to keep them intact.
- Judgment and mechanics are separated. A model decides what to promote under a written contract, and a deterministic tool checks and writes the result.
