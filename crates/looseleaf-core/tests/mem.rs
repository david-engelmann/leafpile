//! Integration tests for the Portable Memory importer, Phase
//! 16 Slice 2. The bundles are pinned byte for byte, their
//! digests computed when the fixtures were authored, because
//! an integration test cannot hash. Every refusal and every
//! quarantine assertion pins the phrase or the line that names
//! the construct, because a tombstone honoured or a claim
//! smuggled is the failure this import exists to refuse.

use std::fs;
use std::path::{Path, PathBuf};

use looseleaf_core::bundle::read_bundle;
use looseleaf_core::check_bundle;
use looseleaf_core::claim::scan_claims;
use looseleaf_core::frontmatter::{Value, parse_document};
use looseleaf_core::mem::{ImportedBundle, MemOutcome, import_mem};
use looseleaf_core::registry::render_registry;
use looseleaf_core::stamps::{deprecate_concept, stamp_verified};
use looseleaf_core::write::upsert_frontmatter;

mod common;

const AT_ONE: &str = "2026-12-02T10:00:00Z";
const AT_TWO: &str = "2026-12-02T12:00:00Z";
const ORIGIN: &str = "bundles/sample.mem";

const LOCK_ONE: &[u8] = b"{\"format_version\":2,\"files\":[]}\n";
const LOCK_TWO: &[u8] = b"{\"format_version\":2,\"files\":[{\"format\":\"portable-memory\"}]}\n";
const LOCK_REL: &str = "curated/sample.lock.json";

const V1_CHECKSUMS: &str = "27a8a9573707b1fdb658c02ba74116cbfda09e414bea3645db568d34ff85255f  audit/tombstones.jsonl\n5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9  items/episode.jsonl\n22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e  items/fact.jsonl\n";
const V1_AUDIT_TOMBSTONES_JSONL: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"chunkIDs\":[],\"edgeIDs\":[],\"embeddingCacheKeys\":[],\"entityIDs\":[],\"episodeLinkCount\":0,\"factIDs\":[\"fact_1\"],\"sentenceIDs\":[]},\"id\":\"tomb_0001\",\"op\":\"delete\",\"reason\":\"user erasure\",\"targetID\":\"fact_1\",\"targetKind\":\"fact\"}\n";
const V1_ITEMS_EPISODE_JSONL: &str = "{\"details\":\"Started learning Rust for a side project.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\",\"summary\":\"Started learning Rust for a side project.\"}\n";
const V1_ITEMS_FACT_JSONL: &str = "{\"assertedBy\":\"model:example-llm@2026-01\",\"claimClass\":\"inferred\",\"episodeID\":\"ep_one\",\"id\":\"fact_1\",\"object\":\"MacPaw\",\"predicate\":\"works_at\",\"subject\":\"Alice\",\"text\":\"Alice works at MacPaw.\",\"x-rank\":3}\n";
const V1_MANIFEST_JSON: &str = "{\"bundleDigest\":\"16590536b16b2104d7c98273680f5292a40c544aefec9e28e53cc85faffd6dae\",\"conformanceLevel\":\"L2\",\"counts\":{\"episode\":1,\"fact\":1,\"tombstone\":1},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{\"bytes\":284,\"path\":\"audit/tombstones.jsonl\",\"sha256\":\"27a8a9573707b1fdb658c02ba74116cbfda09e414bea3645db568d34ff85255f\"},{\"bytes\":159,\"path\":\"items/episode.jsonl\",\"sha256\":\"5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9\"},{\"bytes\":204,\"path\":\"items/fact.jsonl\",\"sha256\":\"22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e\"}],\"format\":\"1.2.0\",\"generator\":\"pin-fixture/1.0\",\"schemaVersion\":0}\n";
// V1 bundleDigest 16590536b16b2104d7c98273680f5292a40c544aefec9e28e53cc85faffd6dae
const V2_CHECKSUMS: &str = "27a8a9573707b1fdb658c02ba74116cbfda09e414bea3645db568d34ff85255f  audit/tombstones.jsonl\n2418a892ef7ec9453d6421d68682488a606d862c981d4c0414e8ce73d99b9eee  items/episode.jsonl\n22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e  items/fact.jsonl\n";
const V2_AUDIT_TOMBSTONES_JSONL: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"chunkIDs\":[],\"edgeIDs\":[],\"embeddingCacheKeys\":[],\"entityIDs\":[],\"episodeLinkCount\":0,\"factIDs\":[\"fact_1\"],\"sentenceIDs\":[]},\"id\":\"tomb_0001\",\"op\":\"delete\",\"reason\":\"user erasure\",\"targetID\":\"fact_1\",\"targetKind\":\"fact\"}\n";
const V2_ITEMS_EPISODE_JSONL: &str = "{\"details\":\"Started learning Rust for a work project.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\",\"summary\":\"Started learning Rust for a work project.\"}\n";
const V2_ITEMS_FACT_JSONL: &str = "{\"assertedBy\":\"model:example-llm@2026-01\",\"claimClass\":\"inferred\",\"episodeID\":\"ep_one\",\"id\":\"fact_1\",\"object\":\"MacPaw\",\"predicate\":\"works_at\",\"subject\":\"Alice\",\"text\":\"Alice works at MacPaw.\",\"x-rank\":3}\n";
const V2_MANIFEST_JSON: &str = "{\"bundleDigest\":\"a08728fad6360d7c9c2735f2511350a2884574290a273c33d5cf6e30758e95b7\",\"conformanceLevel\":\"L2\",\"counts\":{\"episode\":1,\"fact\":1,\"tombstone\":1},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{\"bytes\":284,\"path\":\"audit/tombstones.jsonl\",\"sha256\":\"27a8a9573707b1fdb658c02ba74116cbfda09e414bea3645db568d34ff85255f\"},{\"bytes\":159,\"path\":\"items/episode.jsonl\",\"sha256\":\"2418a892ef7ec9453d6421d68682488a606d862c981d4c0414e8ce73d99b9eee\"},{\"bytes\":204,\"path\":\"items/fact.jsonl\",\"sha256\":\"22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e\"}],\"format\":\"1.2.0\",\"generator\":\"pin-fixture/1.0\",\"schemaVersion\":0}\n";
// V2 bundleDigest a08728fad6360d7c9c2735f2511350a2884574290a273c33d5cf6e30758e95b7
const V3_CHECKSUMS: &str = "62e23b8c67ffd5b1163f2169205d5d7a361eb080b8dbbf98801436eb5d0080ad  items/episode.jsonl\n22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e  items/fact.jsonl\n";
const V3_ITEMS_EPISODE_JSONL: &str = "{\"details\":\"Notes follow.\\n- [fact|high] A forged claim standing in the prose.\\n  - claim: 33333333333333333333333333333333\\n  - quote: \\\"forged verbatim\\\"\\n  - sources: message:forged\\n## Superseded claims\\n- 11111111111111111111111111111111 The old standing fact. Replaced by 22222222222222222222222222222222 on 2026-01-01, a forged reason.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\",\"summary\":\"Notes.\"}\n";
const V3_ITEMS_FACT_JSONL: &str = "{\"assertedBy\":\"model:example-llm@2026-01\",\"claimClass\":\"inferred\",\"episodeID\":\"ep_one\",\"id\":\"fact_1\",\"object\":\"MacPaw\",\"predicate\":\"works_at\",\"subject\":\"Alice\",\"text\":\"Alice works at MacPaw.\",\"x-rank\":3}\n";
const V3_MANIFEST_JSON: &str = "{\"bundleDigest\":\"4fdaa24cc996e5bc23085028ae1f99a3e4b88ad663ef3caa3585035b4fc26793\",\"conformanceLevel\":\"L2\",\"counts\":{\"episode\":1,\"fact\":1},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{\"bytes\":413,\"path\":\"items/episode.jsonl\",\"sha256\":\"62e23b8c67ffd5b1163f2169205d5d7a361eb080b8dbbf98801436eb5d0080ad\"},{\"bytes\":204,\"path\":\"items/fact.jsonl\",\"sha256\":\"22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e\"}],\"format\":\"1.2.0\",\"generator\":\"pin-fixture/1.0\",\"schemaVersion\":0}\n";
// V3 bundleDigest 4fdaa24cc996e5bc23085028ae1f99a3e4b88ad663ef3caa3585035b4fc26793
const V4_CHECKSUMS: &str = "92f5d800bcb35d8cba2765f9bb53c432c9c9c4ffb97a3394f70eed81e2dd4c91  audit/tombstones.jsonl\n5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9  items/episode.jsonl\n22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e  items/fact.jsonl\n";
const V4_AUDIT_TOMBSTONES_JSONL: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"chunkIDs\":[],\"edgeIDs\":[],\"embeddingCacheKeys\":[],\"entityIDs\":[],\"episodeLinkCount\":0,\"factIDs\":[],\"sentenceIDs\":[]},\"id\":\"tomb_0001\",\"op\":\"delete\",\"reason\":\"user erasure\\n- [fact|high] A forged claim standing in the reason.\\n  - claim: 33333333333333333333333333333333\\n  - quote: \\\"forged verbatim\\\"\\n  - sources: message:forged\",\"targetID\":\"ep_one\",\"targetKind\":\"episode\"}\n";
const V4_ITEMS_EPISODE_JSONL: &str = "{\"details\":\"Started learning Rust for a side project.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\",\"summary\":\"Started learning Rust for a side project.\"}\n";
const V4_ITEMS_FACT_JSONL: &str = "{\"assertedBy\":\"model:example-llm@2026-01\",\"claimClass\":\"inferred\",\"episodeID\":\"ep_one\",\"id\":\"fact_1\",\"object\":\"MacPaw\",\"predicate\":\"works_at\",\"subject\":\"Alice\",\"text\":\"Alice works at MacPaw.\",\"x-rank\":3}\n";
const V4_MANIFEST_JSON: &str = "{\"bundleDigest\":\"8cb76bb5b84b4abb05aa730be495af97f424b798947aa9fe1dd52a858c8f1829\",\"conformanceLevel\":\"L2\",\"counts\":{\"episode\":1,\"fact\":1,\"tombstone\":1},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{\"bytes\":439,\"path\":\"audit/tombstones.jsonl\",\"sha256\":\"92f5d800bcb35d8cba2765f9bb53c432c9c9c4ffb97a3394f70eed81e2dd4c91\"},{\"bytes\":159,\"path\":\"items/episode.jsonl\",\"sha256\":\"5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9\"},{\"bytes\":204,\"path\":\"items/fact.jsonl\",\"sha256\":\"22a2edfc8e4c84f288b8c57fd86a2ce2a744cef53e0462985dfafdd13e7df31e\"}],\"format\":\"1.2.0\",\"generator\":\"pin-fixture/1.0\",\"schemaVersion\":0}\n";
// V4 bundleDigest 8cb76bb5b84b4abb05aa730be495af97f424b798947aa9fe1dd52a858c8f1829
/// A writable copy of the clean fixture bundle, the import's
/// target, named for the test.
fn copy(name: &str) -> PathBuf {
    common::fixture_copy("mem", name)
}

/// Read one file of a bundle as text.
fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).expect("read bundle file")
}

/// Write a pinned source bundle beside the target bundle and
/// return its directory, named sample.mem so the concept
/// derives as sample.
fn write_source(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let base =
        std::env::temp_dir().join(format!("looseleaf-mem-source-{tag}-{}", std::process::id()));
    if base.exists() {
        fs::remove_dir_all(&base).expect("clear old source copy");
    }
    let source = base.join("sample.mem");
    for (rel, content) in files {
        let path = source.join(rel);
        fs::create_dir_all(path.parent().expect("a parent stands")).expect("create the parents");
        fs::write(&path, content).expect("write the source file");
    }
    source
}

/// The first pinned bundle's files: an episode, a fact with a
/// foreign field, and a tombstone targeting the fact.
fn v1_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("manifest.json", V1_MANIFEST_JSON),
        ("CHECKSUMS", V1_CHECKSUMS),
        ("items/episode.jsonl", V1_ITEMS_EPISODE_JSONL),
        ("items/fact.jsonl", V1_ITEMS_FACT_JSONL),
        ("audit/tombstones.jsonl", V1_AUDIT_TOMBSTONES_JSONL),
    ]
}

/// The second pinned bundle's files: the first with its
/// episode's prose revised.
fn v2_files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("manifest.json", V2_MANIFEST_JSON),
        ("CHECKSUMS", V2_CHECKSUMS),
        ("items/episode.jsonl", V2_ITEMS_EPISODE_JSONL),
        ("items/fact.jsonl", V2_ITEMS_FACT_JSONL),
        ("audit/tombstones.jsonl", V2_AUDIT_TOMBSTONES_JSONL),
    ]
}

/// Import a pinned bundle into a target bundle.
fn import(dir: &Path, source: &Path, at: &str, lockfile: Option<&[u8]>) -> ImportedBundle {
    import_mem(dir, source, ORIGIN, at, lockfile).expect("the import lands")
}

#[test]
fn the_pinned_bundle_imports_into_a_curated_concept() {
    let dir = copy("import");
    let before = check_bundle(&dir);
    assert!(before.passed(), "the clean fixture checks clean");
    let registry_before = render_registry(&read_bundle(&dir), AT_ONE);
    let source = write_source("import", &v1_files());
    let imported = import(&dir, &source, AT_ONE, None);
    assert_eq!(imported.name, "sample");
    assert_eq!(imported.path, "curated/sample.md");
    assert_eq!(imported.outcome, MemOutcome::Imported);
    for (rel, content) in v1_files() {
        assert_eq!(
            fs::read(dir.join("curated/sample.mem").join(rel)).expect("the stored file"),
            content.as_bytes(),
            "the stored tree carries {rel} byte for byte"
        );
    }
    let concept = read(&dir, "curated/sample.md");
    for line in [
        "type: Curated Memory",
        "title: sample",
        "description: Portable Memory bundle sample, a .mem import under declared format 1.2.0",
        "x-looseleaf-mem-format: 1.2.0",
        "x-looseleaf-mem-digest: 16590536b16b2104d7c98273680f5292a40c544aefec9e28e53cc85faffd6dae",
        "x-looseleaf-mem-source: bundles/sample.mem",
        "# Imported memory bundle",
        "- Bundle: `sample`",
        "- Declared format: 1.2.0",
        "- Generator: pin-fixture/1.0",
        "- Created at: 2026-12-01T22:57:08Z",
        "- Declared conformance level: L2",
        "- Export mode: full",
        "- Stored bundle: `curated/sample.mem`",
        "- Bundle digest: `16590536b16b2104d7c98273680f5292a40c544aefec9e28e53cc85faffd6dae`",
        "- Conformance: this import reads the bundle at the read-side shape the format calls L1. It does not propagate deletions, and it claims no L2 standing.",
        "## Counts",
        "- episode: 1",
        "- fact: 1",
        "- tombstone: 1",
        "## Episodes",
        "### Episode",
        "- Id: `ep_one`",
        "- Event time: 2026-02-02T00:00:00Z",
        "\nStarted learning Rust for a side project.\n",
        "## Facts",
        "### Fact",
        "- Id: `fact_1`",
        "- Subject: Alice",
        "- Predicate: works_at",
        "- Object: MacPaw",
        "- Claim class: inferred",
        "- Asserted by: model:example-llm@2026-01",
        "- Episode: `ep_one`",
        "- Foreign fields: `x-rank`",
    ] {
        assert!(
            concept.contains(line),
            "the concept carries {line:?}, got:\n{concept}"
        );
    }
    let after = check_bundle(&dir);
    assert!(
        after.passed(),
        "the import leaves a clean bundle clean: {:?}",
        after.findings
    );
    assert_eq!(after.files_checked, before.files_checked + 1);
    let registry_after = render_registry(&read_bundle(&dir), AT_ONE);
    assert_eq!(registry_before, registry_after, "the registry did not move");
}

#[test]
fn the_tombstone_stands_quarantined_and_its_target_unharmed() {
    let dir = copy("tombstone");
    let source = write_source("tombstone", &v1_files());
    import(&dir, &source, AT_ONE, None);
    let concept = read(&dir, "curated/sample.md");
    for line in [
        "## Tombstones",
        "This import does not honour tombstones.",
        "### Tombstone",
        "- Id: `tomb_0001`",
        "- Operation: delete",
        "- Target kind: fact",
        "- Target: `fact_1`",
        "- Deleted at: 2024-03-09T16:00:00Z",
        "- Reason: user erasure",
        "- Actor: user",
        "- Proof of reach:",
        "  - factIDs: `fact_1`",
        "  - chunkIDs: none",
        "  - episodeLinkCount: 0",
        "- The targeted record stands in the Facts section of this concept, unharmed.",
        "- Targeted by tombstone `tomb_0001`, which this import does not honour",
    ] {
        assert!(
            concept.contains(line),
            "the concept carries {line:?}, got:\n{concept}"
        );
    }
    assert!(
        concept.contains("- Subject: Alice"),
        "the targeted fact stands rendered in full, got:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn the_same_bundle_at_a_later_time_is_a_no_op() {
    let dir = copy("no-op");
    let source = write_source("no-op", &v1_files());
    import(&dir, &source, AT_ONE, None);
    let concept = read(&dir, "curated/sample.md");
    let tree = fs::read(dir.join("curated/sample.mem/items/episode.jsonl")).expect("the stream");
    let again = import(&dir, &source, AT_TWO, None);
    assert_eq!(again.outcome, MemOutcome::AlreadyImported);
    assert_eq!(read(&dir, "curated/sample.md"), concept, "not a byte moved");
    assert_eq!(
        fs::read(dir.join("curated/sample.mem/items/episode.jsonl")).expect("the stream"),
        tree
    );
    assert!(
        concept.contains("at: \"2026-12-02T10:00:00Z\""),
        "the stamp stands at the first import's time"
    );
}

#[test]
fn a_changed_reimport_drops_its_stamps_and_keeps_unknown_keys() {
    let dir = copy("reimport");
    let source = write_source("reimport", &v1_files());
    import(&dir, &source, AT_ONE, None);
    let rel = "curated/sample.md";
    stamp_verified(&dir, rel, "process:looseleaf-synthesis", AT_ONE).expect("stamp verified");
    let text = read(&dir, rel);
    let text = upsert_frontmatter(
        &text,
        "stale_after",
        &Value::Scalar("2026-12-01".to_owned()),
    )
    .expect("upsert stale_after")
    .text;
    let text = upsert_frontmatter(&text, "x-acme-review", &Value::Scalar("done".to_owned()))
        .expect("upsert the unknown key")
        .text;
    fs::write(dir.join(rel), &text).expect("write the stamped concept");
    let source = write_source("reimport-two", &v2_files());
    let imported = import(&dir, &source, AT_TWO, None);
    assert_eq!(
        imported.outcome,
        MemOutcome::Reimported {
            dropped_verified: true,
            dropped_stale_after: true
        }
    );
    let concept = read(&dir, rel);
    assert!(concept.contains(
        "x-looseleaf-mem-digest: a08728fad6360d7c9c2735f2511350a2884574290a273c33d5cf6e30758e95b7"
    ));
    assert!(concept.contains("\nStarted learning Rust for a work project.\n"));
    assert!(
        concept.contains("at: \"2026-12-02T12:00:00Z\""),
        "restamped at the new time"
    );
    assert!(
        concept.contains("x-acme-review: done"),
        "the unknown key carried over"
    );
    let frontmatter = parse_document(&concept)
        .frontmatter
        .expect("frontmatter parses");
    assert!(
        frontmatter.get("verified").is_none(),
        "verified was dropped"
    );
    assert!(
        frontmatter.get("stale_after").is_none(),
        "stale_after was dropped"
    );
    assert_eq!(
        fs::read(dir.join("curated/sample.mem/items/episode.jsonl")).expect("the stream"),
        V2_ITEMS_EPISODE_JSONL.as_bytes(),
        "the stored tree carries the new stream"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_fresh_import_with_a_lockfile_stores_and_names_it() {
    let dir = copy("lockfile-fresh");
    let source = write_source("lockfile-fresh", &v1_files());
    let imported = import(&dir, &source, AT_ONE, Some(LOCK_ONE));
    assert_eq!(imported.outcome, MemOutcome::Imported);
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE,
        "the lockfile bytes stand verbatim"
    );
    let concept = read(&dir, "curated/sample.md");
    assert!(
        concept.contains("x-looseleaf-mem-lockfile: curated/sample.lock.json"),
        "the marker names the lockfile:\n{concept}"
    );
    assert!(
        concept.contains(
            "  - id: lockfile\n    resource: curated/sample.lock.json\n    title: Fetch lockfile recorded as provenance"
        ),
        "the second sources entry names the lockfile:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_no_op_reimport_with_the_same_lockfile_changes_nothing() {
    let dir = copy("lockfile-noop");
    let source = write_source("lockfile-noop", &v1_files());
    import(&dir, &source, AT_ONE, Some(LOCK_ONE));
    let concept_before = read(&dir, "curated/sample.md");
    let again = import(&dir, &source, AT_TWO, Some(LOCK_ONE));
    assert_eq!(again.outcome, MemOutcome::AlreadyImported);
    assert_eq!(
        read(&dir, "curated/sample.md"),
        concept_before,
        "the concept stands byte-identical"
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE
    );
}

#[test]
fn a_lockfile_only_change_reimports_with_no_drops() {
    let dir = copy("lockfile-only-change");
    let source = write_source("lockfile-only-change", &v1_files());
    import(&dir, &source, AT_ONE, Some(LOCK_ONE));
    let rel = "curated/sample.md";
    stamp_verified(&dir, rel, "process:looseleaf-synthesis", AT_ONE).expect("stamp verified");
    let text = read(&dir, rel);
    let text = upsert_frontmatter(
        &text,
        "stale_after",
        &Value::Scalar("2026-12-01".to_owned()),
    )
    .expect("upsert stale_after")
    .text;
    fs::write(dir.join(rel), &text).expect("write the stamped concept");
    let imported = import(&dir, &source, AT_TWO, Some(LOCK_TWO));
    assert_eq!(
        imported.outcome,
        MemOutcome::Reimported {
            dropped_verified: false,
            dropped_stale_after: false
        },
        "a lockfile change is not a material change in the bundle"
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_TWO,
        "the new lockfile bytes stand"
    );
    assert_eq!(
        fs::read(dir.join("curated/sample.mem/items/episode.jsonl")).expect("the stream"),
        V1_ITEMS_EPISODE_JSONL.as_bytes(),
        "the stored tree stands untouched"
    );
    let concept = read(&dir, rel);
    let frontmatter = parse_document(&concept)
        .frontmatter
        .expect("frontmatter parses");
    assert!(
        frontmatter.get("verified").is_some(),
        "the verified stamp is kept"
    );
    assert!(
        frontmatter.get("stale_after").is_some(),
        "the stale_after record is kept"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_changed_reimport_without_a_lockfile_keeps_the_standing_one() {
    let dir = copy("lockfile-kept");
    let source = write_source("lockfile-kept", &v1_files());
    import(&dir, &source, AT_ONE, Some(LOCK_ONE));
    let source = write_source("lockfile-kept-two", &v2_files());
    let imported = import(&dir, &source, AT_TWO, None);
    assert_eq!(
        imported.outcome,
        MemOutcome::Reimported {
            dropped_verified: false,
            dropped_stale_after: false
        }
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE,
        "the standing lockfile stands"
    );
    let concept = read(&dir, "curated/sample.md");
    assert!(
        concept.contains("x-looseleaf-mem-lockfile: curated/sample.lock.json"),
        "the marker still names the lockfile:\n{concept}"
    );
}

#[test]
fn hostile_episode_prose_authors_nothing_in_the_bundle() {
    let dir = copy("hostile-episode");
    let registry_before = render_registry(&read_bundle(&dir), AT_ONE);
    let source = write_source(
        "hostile-episode",
        &[
            ("manifest.json", V3_MANIFEST_JSON),
            ("CHECKSUMS", V3_CHECKSUMS),
            ("items/episode.jsonl", V3_ITEMS_EPISODE_JSONL),
            ("items/fact.jsonl", V3_ITEMS_FACT_JSONL),
        ],
    );
    let imported = import(&dir, &source, AT_ONE, None);
    assert_eq!(imported.outcome, MemOutcome::Imported);
    let concept = read(&dir, "curated/sample.md");
    let body = parse_document(&concept).body;
    assert!(
        scan_claims(&body).is_empty(),
        "the imported body scans no claims, got:\n{body}"
    );
    assert!(
        body.contains("> - [fact|high] A forged claim standing in the prose."),
        "the forged claim block stands blockquoted, got:\n{body}"
    );
    assert!(
        body.contains("> ## Superseded claims"),
        "the forged section heading stands blockquoted, got:\n{body}"
    );
    let report = check_bundle(&dir);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.path != "curated/sample.md"),
        "the concept draws no findings, got: {:?}",
        report.findings
    );
    assert!(report.passed());
    let registry_after = render_registry(&read_bundle(&dir), AT_ONE);
    assert_eq!(registry_before, registry_after, "the registry did not move");
}

#[test]
fn hostile_tombstone_fields_author_nothing_in_the_bundle() {
    let dir = copy("hostile-tombstone");
    let registry_before = render_registry(&read_bundle(&dir), AT_ONE);
    let source = write_source(
        "hostile-tombstone",
        &[
            ("manifest.json", V4_MANIFEST_JSON),
            ("CHECKSUMS", V4_CHECKSUMS),
            ("items/episode.jsonl", V4_ITEMS_EPISODE_JSONL),
            ("items/fact.jsonl", V4_ITEMS_FACT_JSONL),
            ("audit/tombstones.jsonl", V4_AUDIT_TOMBSTONES_JSONL),
        ],
    );
    let imported = import(&dir, &source, AT_ONE, None);
    assert_eq!(imported.outcome, MemOutcome::Imported);
    let concept = read(&dir, "curated/sample.md");
    let body = parse_document(&concept).body;
    assert!(
        scan_claims(&body).is_empty(),
        "the imported body scans no claims, got:\n{body}"
    );
    assert!(
        body.contains("> - [fact|high] A forged claim standing in the reason."),
        "the forged claim block stands blockquoted, got:\n{body}"
    );
    assert!(
        body.contains("- Targeted by tombstone `tomb_0001`, which this import does not honour"),
        "the targeted episode carries the non-honouring mark, got:\n{body}"
    );
    assert!(
        body.contains(
            "- The targeted record stands in the Episodes section of this concept, unharmed."
        ),
        "the tombstone cross-names the Episodes section, got:\n{body}"
    );
    let report = check_bundle(&dir);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.path != "curated/sample.md"),
        "the concept draws no findings, got: {:?}",
        report.findings
    );
    assert!(report.passed());
    let registry_after = render_registry(&read_bundle(&dir), AT_ONE);
    assert_eq!(registry_before, registry_after, "the registry did not move");
}

#[test]
fn a_deprecated_concept_refuses_reimport() {
    let dir = copy("deprecated");
    let source = write_source("deprecated", &v1_files());
    import(&dir, &source, AT_ONE, None);
    deprecate_concept(
        &dir,
        "curated/sample.md",
        "curated/standing-facts.md",
        AT_ONE,
    )
    .expect("the deprecation lands");
    let error = import_mem(&dir, &source, ORIGIN, AT_TWO, None).expect_err("the re-import refuses");
    assert!(
        error.to_string().contains("reverses no deprecation"),
        "got: {error}"
    );
}

#[test]
fn a_human_edit_refuses_even_the_same_bundle() {
    let dir = copy("edited");
    let source = write_source("edited", &v1_files());
    import(&dir, &source, AT_ONE, None);
    let rel = "curated/sample.md";
    let edited = format!("{}\nA human note.\n", read(&dir, rel));
    fs::write(dir.join(rel), &edited).expect("plant the human edit");
    let error = import_mem(&dir, &source, ORIGIN, AT_TWO, None).expect_err("the re-import refuses");
    assert!(
        error.to_string().contains("reconcile the edits by hand"),
        "got: {error}"
    );
    assert_eq!(
        read(&dir, rel),
        edited,
        "the edited concept stands untouched"
    );
}
