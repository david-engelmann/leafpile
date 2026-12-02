//! End-to-end tests for the Phase 3 command line surface. The
//! core library is tested in its own crate; these pin the stdout
//! lines and usage discipline the phase scope fixed for the four
//! new subcommands, which no core test can reach.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture_copy(name: &str) -> PathBuf {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../looseleaf-core/tests/fixtures/clean");
    let dir =
        std::env::temp_dir().join(format!("looseleaf-cli-test-{}-{name}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("clear the old copy");
    }
    copy_dir(&source, &dir);
    dir
}

fn shared_plant(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../looseleaf-core/tests/fixtures")
        .join(name);
    fs::read_to_string(&path).expect("read the shared plant")
}

fn copy_dir(source: &Path, target: &Path) {
    fs::create_dir_all(target).expect("create the target");
    for entry in fs::read_dir(source).expect("read the fixture") {
        let entry = entry.expect("a fixture entry");
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            fs::copy(&from, &to).expect("copy a fixture file");
        }
    }
}

struct Outcome {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run(dir: &Path, args: &[&str]) -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_looseleaf"))
        .arg(args[0])
        .arg(dir)
        .args(&args[1..])
        .output()
        .expect("run the binary");
    Outcome {
        code: output.status.code().expect("an exit code"),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    }
}

#[test]
fn the_stamp_commands_print_their_pinned_lines() {
    let dir = fixture_copy("stamps");
    let outcome = run(
        &dir,
        &[
            "stamp-generated",
            "--path",
            "people/ada.md",
            "--at",
            "2026-11-24T00:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(outcome.stdout, "generated stamped, people/ada.md\n");
    let outcome = run(
        &dir,
        &[
            "stamp-generated",
            "--path",
            "people/ada.md",
            "--at",
            "2026-11-24T00:00:00Z",
        ],
    );
    assert_eq!(outcome.stdout, "generated already current, people/ada.md\n");
    let outcome = run(
        &dir,
        &[
            "stamp-verified",
            "--path",
            "people/ada.md",
            "--by",
            "checker",
            "--at",
            "2026-11-24T09:00:00Z",
        ],
    );
    assert_eq!(outcome.stdout, "verification stamped, people/ada.md\n");
    let outcome = run(
        &dir,
        &[
            "stamp-verified",
            "--path",
            "people/ada.md",
            "--by",
            "checker",
            "--at",
            "2026-11-24T09:00:00Z",
        ],
    );
    assert_eq!(
        outcome.stdout,
        "verification already recorded, people/ada.md\n"
    );
}

#[test]
fn write_report_and_queue_print_their_pinned_lines() {
    let dir = fixture_copy("report-queue");
    let outcome = run(
        &dir,
        &[
            "write-report",
            "--at",
            "2026-11-24T19:06:02Z",
            "--section",
            "queue",
            "--entry",
            "queue people/ada.md changed in this pass",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "report entry written, synthesis/2026-11-24-190602.md\n"
    );
    let outcome = run(
        &dir,
        &[
            "queue",
            "--at",
            "2026-11-24T19:06:02Z",
            "--changed",
            "people/ada.md",
            "--changed",
            "curated/standing-facts.md",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "queue people/ada.md changed in this pass\nqueue curated/standing-facts.md changed in this pass\n2 concepts in the re-verification queue at 2026-11-24T19:06:02Z\n"
    );
}

#[test]
fn deprecate_prints_its_pinned_lines() {
    let dir = fixture_copy("deprecate");
    let outcome = run(
        &dir,
        &[
            "deprecate",
            "--path",
            "people/ada.md",
            "--superseded-by",
            "curated/standing-facts.md",
            "--at",
            "2026-11-24T22:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(outcome.stdout, "concept deprecated, people/ada.md\n");
    let outcome = run(
        &dir,
        &[
            "deprecate",
            "--path",
            "people/ada.md",
            "--superseded-by",
            "curated/standing-facts.md",
            "--at",
            "2026-11-24T22:00:00Z",
        ],
    );
    assert_eq!(
        outcome.stdout,
        "concept already deprecated, people/ada.md\n"
    );
}

#[test]
fn staleness_escapes_line_breaks_in_its_printed_fields() {
    let dir = fixture_copy("staleness-escape");
    std::fs::write(
        dir.join("curated/weird\nname.md"),
        shared_plant("stale-concept.md"),
    )
    .expect("write the line break concept");
    let outcome = run(&dir, &["staleness", "--at", "2026-11-24T00:00:00Z"]);
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert!(
        outcome.stdout.contains(
            "stale curated/weird\\nname.md stale_after 2026-11-01 verified 2026-11-20T00:00:00Z\\nforged"
        ),
        "both fields print escaped on one line, got {}",
        outcome.stdout
    );
    assert_eq!(
        outcome.stdout.lines().count(),
        2,
        "one stale line and the closing count, nothing forged, got {}",
        outcome.stdout
    );
}

#[test]
fn closing_lines_escape_the_echoed_stamp() {
    let dir = fixture_copy("closing-escape");
    let outcome = run(
        &dir,
        &[
            "staleness",
            "--at",
            "2026-11-24\n0 stale concepts at 1970-01-01",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(
        outcome.stdout, "0 stale concepts at 2026-11-24\\n0 stale concepts at 1970-01-01\n",
        "the echoed stamp cannot forge a second summary line"
    );
    let outcome = run(&dir, &["queue", "--at", "2026-11-24\nforged"]);
    assert_eq!(outcome.code, 0, "stderr {}", outcome.stderr);
    assert_eq!(
        outcome.stdout, "0 concepts in the re-verification queue at 2026-11-24\\nforged\n",
        "the queue closing line carries the same discipline"
    );
}

#[test]
fn usage_errors_exit_two() {
    let dir = fixture_copy("usage-deprecate");
    let outcome = run(&dir, &["deprecate", "--path", "people/ada.md"]);
    assert_eq!(outcome.code, 2, "stderr {}", outcome.stderr);
    let dir = fixture_copy("usage");
    let outcome = run(
        &dir,
        &["queue", "--at", "2026-11-24T19:06:02Z", "--changed"],
    );
    assert_eq!(outcome.code, 2, "a dangling --changed is a usage error");
    let outcome = run(
        &dir,
        &[
            "write-report",
            "--at",
            "2026-11-24T19:06:02Z",
            "--section",
            "minutes",
            "--entry",
            "An entry",
        ],
    );
    assert_eq!(outcome.code, 2, "an unknown section token is a usage error");
    let outcome = run(&dir, &["stamp-generated", "--path", "people/ada.md"]);
    assert_eq!(outcome.code, 2, "a short argument list is a usage error");
}

#[test]
fn check_escapes_its_finding_lines() {
    let dir = fixture_copy("check-escape");
    fs::write(
        dir.join("curated/weird\nname.md"),
        shared_plant("weird-concept.md"),
    )
    .expect("plant the concept");
    let outcome = run(&dir, &["check"]);
    assert_eq!(outcome.code, 1, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "WARN FM_STATUS curated/weird\\nname.md: the concept names a superseded_by replacement but its status is not deprecated\nERROR FM_SUPERSEDED_BY curated/weird\\nname.md: superseded_by names curated/no\\nsuch.md, which does not resolve to curated/no\\nsuch.md in the bundle\nchecked 23 files, 1 errors, 1 warnings\n"
    );
}

#[test]
fn check_escapes_the_separator_characters() {
    let dir = fixture_copy("check-separator");
    fs::write(
        dir.join("curated/weird\u{2028}na\u{b}me.md"),
        shared_plant("separator-concept.md"),
    )
    .expect("plant the concept");
    let outcome = run(&dir, &["check"]);
    assert_eq!(outcome.code, 1, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "WARN FM_STATUS curated/weird\\u2028na\\u000bme.md: the concept names a superseded_by replacement but its status is not deprecated\nERROR FM_SUPERSEDED_BY curated/weird\\u2028na\\u000bme.md: superseded_by names curated/no\\u0085\\u000csuch\\u2029.md, which does not resolve to curated/no\\u0085\\u000csuch\\u2029.md in the bundle\nchecked 23 files, 1 errors, 1 warnings\n"
    );
}

#[test]
fn check_doubles_a_literal_separator_escape() {
    // A value carrying the literal characters backslash u 2028
    // prints with its backslash doubled, distinguishable from
    // an escaped real line separator, which prints single.
    let dir = fixture_copy("check-literal-escape");
    fs::write(
        dir.join("curated/plain-name.md"),
        "---\ntype: Curated Memory\ntitle: \"Plain name\"\ndescription: \"A concept whose replacement carries a literal escape sequence.\"\ngenerated: { by: \"process:looseleaf-synthesis\", at: \"2026-11-02T01:00:00Z\" }\nsources:\n  - id: day-one\n    resource: daily/2026-11-01.md\n    title: Daily log for 2026-11-01\nsuperseded_by: \"curated/no\\\\u2028such.md\"\n---\n\n# Plain name\n\nBody text.\n",
    )
    .expect("plant the concept");
    let outcome = run(&dir, &["check"]);
    assert_eq!(outcome.code, 1, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "WARN FM_STATUS curated/plain-name.md: the concept names a superseded_by replacement but its status is not deprecated\nERROR FM_SUPERSEDED_BY curated/plain-name.md: superseded_by names curated/no\\\\u2028such.md, which does not resolve to curated/no\\\\u2028such.md in the bundle\nchecked 23 files, 1 errors, 1 warnings\n"
    );
}

const OSI_DOC: &str = "\
version: 0.3.0.dev0
name: sales_model
datasets:
  - name: orders
    source: warehouse.orders
    fields:
      - name: order_id
        expression:
          sql: order_id
";

fn osi_document(name: &str, text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "looseleaf-cli-osi-{name}-{}.yaml",
        std::process::id()
    ));
    fs::write(&path, text).expect("write the OSI document");
    path
}

#[test]
fn import_osi_prints_its_pinned_lines() {
    let dir = fixture_copy("import-osi");
    let document = osi_document("sales", OSI_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model imported, sales_model into curated/sales-model.md\n"
    );
    assert!(
        dir.join("curated/sales-model.osi.yaml").exists(),
        "the stored copy stands beside the concept"
    );
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T11:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model already imported, sales_model in curated/sales-model.md\n"
    );
    // A changed document re-imports, and a verification stamped in
    // between is named as dropped on the re-import line.
    let outcome = run(
        &dir,
        &[
            "stamp-verified",
            "--path",
            "curated/sales-model.md",
            "--by",
            "process:looseleaf-synthesis",
            "--at",
            "2026-11-29T11:30:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    let changed = osi_document(
        "sales-changed",
        &OSI_DOC.replace("warehouse.orders", "warehouse.orders_v2"),
    );
    let changed_arg = changed.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            changed_arg,
            "--at",
            "2026-11-29T12:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model re-imported, sales_model into curated/sales-model.md, dropped verified\n"
    );
    let _ = fs::remove_file(&document);
    let _ = fs::remove_file(&changed);
}

#[test]
fn import_osi_names_a_dropped_stale_after() {
    let dir = fixture_copy("import-osi-stale");
    let document = osi_document("stale-sales", OSI_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    // Plant a stale_after date on the standing concept, a
    // frontmatter-only edit the re-import must drop and name.
    let concept_path = dir.join("curated/sales-model.md");
    let concept = fs::read_to_string(&concept_path).expect("read the concept");
    let close = concept.find("\n---\n").expect("the frontmatter closes");
    let edited = format!(
        "{}\nstale_after: 2026-12-01{}",
        &concept[..close],
        &concept[close..]
    );
    fs::write(&concept_path, edited).expect("plant the stale_after date");
    let changed = osi_document(
        "stale-sales-changed",
        &OSI_DOC.replace("warehouse.orders", "warehouse.orders_v2"),
    );
    let changed_arg = changed.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            changed_arg,
            "--at",
            "2026-11-29T12:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model re-imported, sales_model into curated/sales-model.md, dropped stale_after\n"
    );
    let _ = fs::remove_file(&document);
    let _ = fs::remove_file(&changed);
}

#[test]
fn import_osi_refusals_exit_one_and_usage_errors_exit_two() {
    let dir = fixture_copy("import-osi-refusal");
    let document = osi_document("bad-version", &OSI_DOC.replace("0.3.0.dev0", "9.9.9"));
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 1, "stdout: {}", outcome.stdout);
    assert!(
        outcome
            .stderr
            .contains("could not import the model, the document declares OSI version 9.9.9"),
        "stderr: {}",
        outcome.stderr
    );
    let outcome = run(&dir, &["import-osi", "--document", document_arg]);
    assert_eq!(outcome.code, 2, "stderr: {}", outcome.stderr);
    assert!(
        outcome
            .stderr
            .contains("usage: looseleaf import-osi <bundle> --document <path> --at <timestamp> [--lockfile <path>]"),
        "stderr: {}",
        outcome.stderr
    );
    let _ = fs::remove_file(&document);
}

/// The pinned Portable Memory bundle the import-mem test
/// drives, an episode alone, its digests computed when the
/// fixture was authored.
const MEM_MANIFEST_JSON: &str = "{\"bundleDigest\":\"31681e63fd25e6377763118f5f959ce21f8bf5baf9acc4178cf88ecff772f9d3\",\"conformanceLevel\":\"L2\",\"counts\":{\"episode\":1},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{\"bytes\":159,\"path\":\"items/episode.jsonl\",\"sha256\":\"5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9\"}],\"format\":\"1.2.0\",\"generator\":\"pin-fixture/1.0\",\"schemaVersion\":0}\n";
const MEM_CHECKSUMS: &str =
    "5984c4b7d4ec0a82313756c25c352435f48ae599a6ed986a41734b79417f83f9  items/episode.jsonl\n";
const MEM_EPISODE_JSONL: &str = "{\"details\":\"Started learning Rust for a side project.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\",\"summary\":\"Started learning Rust for a side project.\"}\n";

/// Write the pinned memory bundle under a directory named
/// sample.mem and return that directory.
fn mem_bundle(name: &str) -> PathBuf {
    let base =
        std::env::temp_dir().join(format!("looseleaf-cli-mem-{name}-{}", std::process::id()));
    if base.exists() {
        fs::remove_dir_all(&base).expect("clear the old bundle");
    }
    let source = base.join("sample.mem");
    for (rel, content) in [
        ("manifest.json", MEM_MANIFEST_JSON),
        ("CHECKSUMS", MEM_CHECKSUMS),
        ("items/episode.jsonl", MEM_EPISODE_JSONL),
    ] {
        let path = source.join(rel);
        fs::create_dir_all(path.parent().expect("a parent stands")).expect("create the parents");
        fs::write(&path, content).expect("write the bundle file");
    }
    source
}

#[test]
fn import_mem_prints_its_pinned_lines() {
    let dir = fixture_copy("import-mem");
    let source = mem_bundle("pinned");
    let source_arg = source.to_str().expect("the source path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-mem",
            "--source",
            source_arg,
            "--at",
            "2026-12-02T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "memory bundle imported, sample into curated/sample.md\n"
    );
    assert!(
        dir.join("curated/sample.mem/manifest.json").exists(),
        "the stored tree stands beside the concept"
    );
    let outcome = run(
        &dir,
        &[
            "import-mem",
            "--source",
            source_arg,
            "--at",
            "2026-12-02T11:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "memory bundle already imported, sample in curated/sample.md\n"
    );
    let outcome = run(&dir, &["import-mem", "--source", source_arg]);
    assert_eq!(outcome.code, 2, "stderr: {}", outcome.stderr);
    assert!(
        outcome
            .stderr
            .contains("usage: looseleaf import-mem <bundle> --source <dir> --at <timestamp> [--lockfile <path>]"),
        "stderr: {}",
        outcome.stderr
    );
    let missing = std::env::temp_dir().join(format!(
        "looseleaf-cli-mem-missing-{}/sample.mem",
        std::process::id()
    ));
    let missing_arg = missing.to_str().expect("the source path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-mem",
            "--source",
            missing_arg,
            "--at",
            "2026-12-02T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 1, "stdout: {}", outcome.stdout);
    assert!(
        outcome
            .stderr
            .contains("could not import the memory bundle,"),
        "stderr: {}",
        outcome.stderr
    );
}

const OGS_DOC: &str = r#"{
  "schema": "https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json",
  "version": "1",
  "id": "movies",
  "name": "Movies",
  "nodes": {
    "person": {
      "label": "Person",
      "properties": {
        "name": {"type": "STRING", "must_exist": true}
      }
    }
  }
}
"#;

fn ogs_document(name: &str, text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "looseleaf-cli-ogs-{name}-{}.json",
        std::process::id()
    ));
    fs::write(&path, text).expect("write the OGS document");
    path
}

#[test]
fn import_ogs_prints_its_pinned_lines() {
    let dir = fixture_copy("import-ogs");
    let document = ogs_document("movies", OGS_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-ogs",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model imported, movies into curated/movies.md\n"
    );
    assert!(
        dir.join("curated/movies.ogs.json").exists(),
        "the stored copy stands beside the concept"
    );
    let outcome = run(
        &dir,
        &[
            "import-ogs",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T11:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model already imported, movies in curated/movies.md\n"
    );
    // A changed document re-imports, and a verification stamped in
    // between is named as dropped on the re-import line.
    let outcome = run(
        &dir,
        &[
            "stamp-verified",
            "--path",
            "curated/movies.md",
            "--by",
            "process:looseleaf-synthesis",
            "--at",
            "2026-11-29T11:30:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    let changed = ogs_document(
        "movies-changed",
        &OGS_DOC.replace("\"version\": \"1\"", "\"version\": \"2\""),
    );
    let changed_arg = changed.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-ogs",
            "--document",
            changed_arg,
            "--at",
            "2026-11-29T12:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model re-imported, movies into curated/movies.md, dropped verified\n"
    );
    let _ = fs::remove_file(&document);
    let _ = fs::remove_file(&changed);
}

#[test]
fn import_ogs_refusals_exit_one_and_usage_errors_exit_two() {
    let dir = fixture_copy("import-ogs-refusal");
    let document = ogs_document(
        "bad-schema",
        &OGS_DOC.replace("1.0.0/schema.json", "1.2.0/schema.json"),
    );
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-ogs",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
        ],
    );
    assert_eq!(outcome.code, 1, "stdout: {}", outcome.stdout);
    assert!(
        outcome.stderr.contains(
            "could not import the model, the document declares the schema https://neo4j.com/docs/ontology-graph-spec/1.2.0/schema.json"
        ),
        "stderr: {}",
        outcome.stderr
    );
    let outcome = run(&dir, &["import-ogs", "--document", document_arg]);
    assert_eq!(outcome.code, 2, "stderr: {}", outcome.stderr);
    assert!(
        outcome
            .stderr
            .contains("usage: looseleaf import-ogs <bundle> --document <path> --at <timestamp> [--lockfile <path>]"),
        "stderr: {}",
        outcome.stderr
    );
    let _ = fs::remove_file(&document);
}

/// Write one lockfile's bytes beside the test documents and
/// return its path, in the document helpers' shape.
fn lockfile_file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "looseleaf-cli-lockfile-{name}-{}.json",
        std::process::id()
    ));
    fs::write(&path, bytes).expect("write the lockfile");
    path
}

/// One fetch's lockfile bytes, standing in for the ohi.lock.json
/// that pinned the document's fetch.
const LOCK_BYTES: &[u8] = b"{\"format_version\":2,\"files\":[]}\n";

#[test]
fn import_osi_with_a_lockfile_stores_it_and_prints_the_imported_line() {
    let dir = fixture_copy("import-osi-lockfile");
    let document = osi_document("lockfile-sales", OSI_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let lockfile = lockfile_file("osi", LOCK_BYTES);
    let lockfile_arg = lockfile.to_str().expect("the lockfile path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
            "--lockfile",
            lockfile_arg,
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model imported, sales_model into curated/sales-model.md\n"
    );
    assert_eq!(
        fs::read(dir.join("curated/sales-model.lock.json")).expect("the stored lockfile"),
        LOCK_BYTES,
        "the lockfile bytes stand verbatim"
    );
    let concept = fs::read_to_string(dir.join("curated/sales-model.md")).expect("read the concept");
    assert!(
        concept.contains("x-looseleaf-osi-lockfile: curated/sales-model.lock.json"),
        "the marker names the lockfile:\n{concept}"
    );
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T12:00:00Z",
            "--lockfile",
            lockfile_arg,
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model already imported, sales_model in curated/sales-model.md\n"
    );
    let _ = fs::remove_file(&document);
    let _ = fs::remove_file(&lockfile);
}

#[test]
fn import_ogs_with_a_lockfile_stores_it_and_prints_the_imported_line() {
    let dir = fixture_copy("import-ogs-lockfile");
    let document = ogs_document("lockfile-movies", OGS_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let lockfile = lockfile_file("ogs", LOCK_BYTES);
    let lockfile_arg = lockfile.to_str().expect("the lockfile path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-ogs",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
            "--lockfile",
            lockfile_arg,
        ],
    );
    assert_eq!(outcome.code, 0, "stderr: {}", outcome.stderr);
    assert_eq!(
        outcome.stdout,
        "model imported, movies into curated/movies.md\n"
    );
    assert_eq!(
        fs::read(dir.join("curated/movies.lock.json")).expect("the stored lockfile"),
        LOCK_BYTES,
        "the lockfile bytes stand verbatim"
    );
    let concept = fs::read_to_string(dir.join("curated/movies.md")).expect("read the concept");
    assert!(
        concept.contains("x-looseleaf-ogs-lockfile: curated/movies.lock.json"),
        "the marker names the lockfile:\n{concept}"
    );
    let _ = fs::remove_file(&document);
    let _ = fs::remove_file(&lockfile);
}

#[test]
fn import_lockfile_refusals_and_usage_errors_keep_their_exit_codes() {
    let dir = fixture_copy("import-lockfile-refusal");
    let document = osi_document("lockfile-refusal", OSI_DOC);
    let document_arg = document.to_str().expect("the document path is UTF-8");
    let missing = std::env::temp_dir().join(format!(
        "looseleaf-cli-lockfile-missing-{}.json",
        std::process::id()
    ));
    let missing_arg = missing.to_str().expect("the lockfile path is UTF-8");
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
            "--lockfile",
            missing_arg,
        ],
    );
    assert_eq!(outcome.code, 1, "stdout: {}", outcome.stdout);
    assert!(
        outcome.stderr.contains("could not import the model, "),
        "stderr: {}",
        outcome.stderr
    );
    let outcome = run(
        &dir,
        &[
            "import-osi",
            "--document",
            document_arg,
            "--at",
            "2026-11-29T10:00:00Z",
            "--lockfile",
        ],
    );
    assert_eq!(outcome.code, 2, "stderr: {}", outcome.stderr);
    assert!(
        outcome.stderr.contains(
            "usage: looseleaf import-osi <bundle> --document <path> --at <timestamp> [--lockfile <path>]"
        ),
        "stderr: {}",
        outcome.stderr
    );
    let _ = fs::remove_file(&document);
}
