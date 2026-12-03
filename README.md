# looseleaf

Looseleaf is a memory system for AI agents. It keeps what an agent knows in plain Markdown files that the user owns and can read, edit and move with no service running.

The repository is named leafpile. The command line tool, the binary and the two crates inside it are named looseleaf.

## Try it in 30 seconds

From a clone of this repository, with the pinned Rust toolchain installed, run

```sh
sh examples/quickstart.sh
```

The script builds the looseleaf binary, copies the clean test fixture into a temporary directory and works only there. It checks the bundle, appends a daily log whose claim supersedes an older one, shows the check fail on the stale registry, rebuilds the registry, promotes the correction into curated memory and finally shows a hand edit caught by the checker. Steps 5 and 6 of a real run read as follows. The full capture is [examples/quickstart.out](examples/quickstart.out).

```text
== 5. Rebuild the daily index and the claim registry
index regenerated, daily/index.md
registry regenerated
- 11111111111111111111111111111111 withheld, superseded by 33333333333333333333333333333333 on 2026-11-02. Reason, the standup time changed.
- 22222222222222222222222222222222 withheld, superseded by 44444444444444444444444444444444 on 2026-11-03.
- 33333333333333333333333333333333 current.
- 44444444444444444444444444444444 current.

== 6. Promote the correction into curated memory with its reason
claim promoted, 44444444444444444444444444444444 into curated/standing-facts.md
registry regenerated
- 11111111111111111111111111111111 withheld, superseded by 33333333333333333333333333333333 on 2026-11-02. Reason, the standup time changed.
- 22222222222222222222222222222222 withheld, superseded by 44444444444444444444444444444444 on 2026-11-03. Reason, the user switched to coffee.
- 33333333333333333333333333333333 current.
- 44444444444444444444444444444444 current.
checked 23 files, 0 errors, 0 warnings
exit 0
```

The old claim is still there. It is presented as withheld, with its replacement and its reason on the same line, and the daily log that first recorded it is unchanged.

## Why plain files

An agent's working notes pile up fast and go stale faster. Looseleaf gives those notes a fixed shape and a maintenance discipline. The shape is a bundle of Markdown files with YAML frontmatter that follows the Open Knowledge Format at version 0.3. The discipline is a synthesis pass that reads the daily logs, promotes what still holds into curated memory and retires what no longer holds by superseding it with a pointer to its replacement. A looseleaf binder holds pages that can be rearranged, replaced and removed, and a memory kept this way works the same way. New pages go in as the days accumulate, settled pages are replaced as the facts change, and stale pages come out under stated rules rather than by drift.

Every claim in the bundle carries its provenance. A claim keeps a stable identity, the exact words it came from and a link to the message or document behind it. When a claim is corrected, the old wording stays in the daily log untouched and a new claim supersedes it. A generated registry at the root of the bundle holds the whole chain, so any reader can see what changed, when it changed and what replaced it. A superseded claim is presented as withheld, with its reason and its replacement named, never silently dropped.

Nothing in the bundle needs looseleaf itself to stay readable. The files are plain Markdown. Any consumer of the Open Knowledge Format can open the bundle, and a person can read the whole memory with nothing but a text editor.

## What is in the bundle

- **index.md and log.md** are the reserved files the format itself defines. The index names the bundle and its format version. The log records bundle level changes.
- **daily** holds one log per day. Daily files are append only. Nothing rewrites them, not the tool and not the synthesis pass.
- **curated** holds the long term memory, one file per topic. This is the only layer the synthesis pass rewrites.
- **people and groups** hold one file per person and per group the agent works with.
- **directives** holds the standing orders the memory runs under, kept as data in the bundle rather than as prose buried in other files.
- **bank** holds distilled memory banks, one file per bank.
- **synthesis** holds one report per synthesis pass. A pass that left no report is treated as a pass that never ran.
- **claims.md** is the generated claim registry. The tool rebuilds it from the daily and curated layers. Nobody edits it by hand.

## How it is used

The looseleaf command line tool checks a bundle against the profile, rebuilds the claim registry, the layer indexes and the root index, appends dated entries to the bundle and layer logs, reports which concepts have gone stale, and promotes claims from the daily logs into the curated layer. It also stamps the frontmatter the synthesis contract binds the pass to, writes the report concept each pass run is audited against, prints the re-verification queue a pass hands on, marks a concept deprecated in favour of its replacement, and reports anything in the bundle that breaks the rules. The synthesis pass itself is a written contract that a host agent follows, and the tool checks the result against that contract. The tool never calls a model. Judgment lives in the contract, where a person can read it and an auditor can test it.

Some acts stay with the person who owns the memory. The tool will not retire a standing directive, name a relationship on a person file, delete a file or run the first pass over a new collection of files on its own. Those calls belong to the owner, and the contract says so.

## Scope and boundaries

| Looseleaf does | Looseleaf does not |
| --- | --- |
| Check a bundle against the profile in [docs/PROFILE.md](docs/PROFILE.md) and report every rule it breaks | Call a model. Judgment lives in the written synthesis contract |
| Rebuild the claim registry, the layer indexes and the root index | Rewrite a daily log. Daily files are append only |
| Promote claims from daily logs into curated memory with identity, quote and sources unchanged | Retire a standing directive, name a relationship on a person file, delete a file or run the first pass over a new collection on its own |
| Present a superseded claim as withheld, with its replacement and reason | Drop a superseded claim silently |
| Keep every file readable as plain Markdown with no service running | Need looseleaf installed for a person or another OKF consumer to read the memory |

## Related repos

These neighbours also work on agent memory or on Open Knowledge Format bundles.

- [onrecord](//github.com/david-engelmann/onrecord) keeps cross session memory as claims on an append only record, each with who asserted it, when, its evidence and the chain it superseded.
- [anchorwatch](//github.com/david-engelmann/anchorwatch) keeps OKF v0.3 knowledge bundles up to date and migrates them between profiles with a per construct loss ledger.
- [perishables](//github.com/david-engelmann/perishables) audits OKF bundles for point in time trust.

## Documentation

- [docs/README.md](docs/README.md) is the index of everything below.
- [docs/WHY-LOOSELEAF.md](docs/WHY-LOOSELEAF.md) sets out the problem, the mechanism and measured results with the commands that reproduce them.
- [docs/PROFILE.md](docs/PROFILE.md) is the normative profile of OKF v0.3 that the checker enforces.
- [skills/looseleaf-synthesis/SKILL.md](skills/looseleaf-synthesis/SKILL.md) is the synthesis contract a host agent follows.
- [examples/README.md](examples/README.md) lists the runnable examples.
- [DECISIONS.md](DECISIONS.md) is the locked decision record.

## Status

The bundle checker, the claim registry writer, layer and root index regeneration, dated log appends, the synthesis pass mechanics, the frontmatter stamps, the Synthesis report writer, the re-verification queue and the deprecation act have landed and pass the hosted gate. The crates are not yet published.
