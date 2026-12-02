//! Import of Neo4j Ontology Graph Specification documents as
//! curated concepts.
//!
//! An ontology document is a single JSON or YAML text written in
//! the Neo4j Ontology Graph Specification. The importer reads it
//! in a bounded reader written for the format, the YAML subset
//! reader the OSI import carries for the YAML form and a strict
//! JSON reader for the JSON form, and carries it into the bundle
//! as one curated concept under `curated/`, beside a stored copy
//! of the document itself. The concept's path and identity derive
//! from the model's id, and the frontmatter markers record the
//! declared schema address, the model id and the origin the
//! document was handed in from.
//!
//! The import runs the format's own validity rules as the scope
//! fixes them, the closedness of every object the schema closes,
//! the required members, the closed type sets, the six reference
//! rules of the specification's rules page and its remaining
//! validity rules, the length caps and the no-repeat lists, and
//! the reference discipline of the data source mappings. It does
//! not run the format's JSON Schema and makes no claim of schema
//! conformance. It authors no claim blocks, so an imported concept
//! carries no claims until a synthesis pass reads it, and the
//! stored copy and the concept body render the document's
//! constructs as they stand, shorthand and expanded forms alike,
//! with the document's own strings carried as data under the
//! neutralization discipline the OSI import established, never as
//! bundle prose.

use std::path::Path;

use crate::PROFILE_NAME;
use crate::frontmatter::{self, Value};
use crate::indexes::frontmatter_span;
use crate::osi::{
    LockfileAction, Node, NodeKind, backticked, check_name, child, entries_of, lockfile_rel,
    parse_yaml, push_code, push_fence, push_labelled, push_text, slug_of, top_entry_key,
};
use crate::registry::escape_quoted;
use crate::stamps::stamp_parts;
use crate::write::{invalid_input, render_scalar, write_bytes_via_temp, write_via_temp};

/// The schema address of the specification's 1.1.0 release, one of
/// the two addresses the import carries.
const SCHEMA_1_1_0: &str = "https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json";

/// The schema address of the specification's 1.0.0 release, carried
/// under the same validation set as 1.1.0, whose schema is
/// identical apart from its own identifier.
const SCHEMA_1_0_0: &str = "https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json";

/// The Neo4j property types the format defines, the closed set a
/// property's type and a table column's suggested and supported
/// types are read against.
const NEO4J_TYPES: [&str; 39] = [
    "ANY",
    "LIST<ANY>",
    "BOOLEAN",
    "LIST<BOOLEAN>",
    "DATE",
    "LIST<DATE>",
    "DURATION",
    "LIST<DURATION>",
    "FLOAT32",
    "LIST<FLOAT32>",
    "FLOAT",
    "LIST<FLOAT>",
    "INTEGER8",
    "LIST<INTEGER8>",
    "INTEGER16",
    "LIST<INTEGER16>",
    "INTEGER32",
    "LIST<INTEGER32>",
    "INTEGER",
    "LIST<INTEGER>",
    "LOCAL DATETIME",
    "LIST<LOCAL DATETIME>",
    "LOCAL TIME",
    "LIST<LOCAL TIME>",
    "POINT",
    "LIST<POINT>",
    "STRING",
    "LIST<STRING>",
    "VECTOR<FLOAT>",
    "VECTOR<FLOAT32>",
    "VECTOR<INTEGER>",
    "VECTOR<INTEGER32>",
    "VECTOR<INTEGER16>",
    "VECTOR<INTEGER8>",
    "ZONED DATETIME",
    "LIST<ZONED DATETIME>",
    "ZONED TIME",
    "LIST<ZONED TIME>",
    "UUID",
];

/// The constraint types the format defines.
const CONSTRAINT_TYPES: [&str; 4] = ["EXISTS", "KEY", "PROPERTY_TYPE", "UNIQUE"];

/// The index types the format defines.
const INDEX_TYPES: [&str; 6] = ["FULLTEXT", "LOOKUP", "POINT", "RANGE", "TEXT", "VECTOR"];

/// The mapping modes the format defines.
const MAPPING_MODES: [&str; 2] = ["CREATE", "MERGE"];

/// How an import of one model ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportOutcome {
    /// The model was not in the bundle; its concept and its stored
    /// copy were written.
    Imported,
    /// The same document already stood imported, byte for byte;
    /// nothing was written.
    AlreadyImported,
    /// A changed document replaced the standing import; the flags
    /// record the claim-side frontmatter the re-import dropped, in
    /// the manner of the synthesis contract, under which a material
    /// change to a concept's body drops its verified stamp and its
    /// `stale_after` record.
    Reimported {
        /// A verified stamp stood on the concept and was dropped.
        dropped_verified: bool,
        /// A `stale_after` record stood on the concept and was
        /// dropped.
        dropped_stale_after: bool,
    },
}

/// One imported model: its id, the bundle-relative path of its
/// concept, and how the import ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedModel {
    /// The model's id, as the document carries it.
    pub name: String,
    /// The bundle-relative path of the imported concept.
    pub path: String,
    /// How the import ended.
    pub outcome: ImportOutcome,
}

/// Import an ontology document into the bundle at `root`.
///
/// `document` is the document's full text. `origin` names where
/// the document was handed in from and is recorded on the concept.
/// `at` is the generation stamp, a calendar date with an optional
/// time, in the stamp form the rest of the tool writes.
///
/// The document carries one model, and the returned vector holds
/// that one model's record, in the shape of the OSI import's
/// return. Planning completes before any write, so a refusal
/// leaves the bundle untouched, and the writes land the stored
/// copy first and the concept second.
///
/// The caller may hand in the bytes of the lockfile that pinned
/// the document's fetch, as `lockfile`, under the discipline the
/// OSI import carries: the bytes store verbatim at the concept's
/// path with its extension replaced by `.lock.json`, the concept
/// names them in a second `sources` entry and in the
/// `x-looseleaf-ogs-lockfile` marker, a re-import handing in none
/// leaves a standing lockfile exactly as it stands, and a
/// handed-in lockfile differing where the document is unchanged
/// is a provenance-only re-import with no stamps dropped.
///
/// # Errors
///
/// Returns an error when the stamp is not a real calendar date
/// with an optional real time, when the origin names nothing,
/// when the document refuses under the format's rules as this
/// import carries them, when the lockfile state at the derived
/// path cannot be read, or when the bundle stands in a state the
/// import does not own.
pub fn import_ogs(
    root: &Path,
    document: &str,
    origin: &str,
    at: &str,
    lockfile: Option<&[u8]>,
) -> std::io::Result<Vec<ImportedModel>> {
    if stamp_parts(at).is_none() {
        return Err(invalid_input(format!(
            "the stamp {at} is not a real calendar date with an optional real time"
        )));
    }
    if origin.trim().is_empty() {
        return Err(invalid_input("the origin names nothing".to_string()));
    }
    let model = parse_ogs_document(document).map_err(invalid_input)?;
    let (concept_rel, stored_rel) = derived_paths(&model).map_err(invalid_input)?;
    let lock_rel = lockfile_rel(&concept_rel);
    let plan = plan_model(
        root,
        &model,
        document,
        &concept_rel,
        &stored_rel,
        &lock_rel,
        lockfile,
    )?;
    if matches!(plan, Plan::Write { .. } | Plan::Reimport(_)) {
        let curated = root.join("curated");
        if !curated.is_dir() {
            std::fs::create_dir(&curated)?;
        }
    }
    let (action, write_document) = match &plan {
        Plan::Already => (LockfileAction::None, false),
        Plan::Write { lockfile } => (*lockfile, true),
        Plan::Reimport(plan) => (plan.lockfile, plan.rewrite_document),
    };
    let write = ModelWrite {
        model: &model,
        concept_rel: &concept_rel,
        stored_rel: &stored_rel,
        lock_rel: &lock_rel,
        document,
        lockfile: match action {
            LockfileAction::Write => lockfile,
            LockfileAction::None | LockfileAction::Standing => None,
        },
        names_lockfile: !matches!(action, LockfileAction::None),
        write_document,
        origin,
        at,
    };
    let outcome = execute_plan(root, &plan, &write)?;
    Ok(vec![ImportedModel {
        name: model.id.clone(),
        path: concept_rel,
        outcome,
    }])
}

/// Carry out one model's plan, writing what the plan calls for,
/// and report the outcome the plan stands for.
fn execute_plan(
    root: &Path,
    plan: &Plan,
    write: &ModelWrite<'_>,
) -> std::io::Result<ImportOutcome> {
    match plan {
        Plan::Already => Ok(ImportOutcome::AlreadyImported),
        Plan::Write { .. } => {
            write_model(root, write, &[])?;
            Ok(ImportOutcome::Imported)
        }
        Plan::Reimport(plan) => {
            write_model(root, write, &plan.preserved)?;
            Ok(ImportOutcome::Reimported {
                dropped_verified: plan.dropped_verified,
                dropped_stale_after: plan.dropped_stale_after,
            })
        }
    }
}

/// The inputs of one model's writes, gathered so the write step
/// takes one argument beside the root.
struct ModelWrite<'a> {
    /// The extracted model.
    model: &'a Model,
    /// The bundle-relative concept path.
    concept_rel: &'a str,
    /// The bundle-relative stored copy path.
    stored_rel: &'a str,
    /// The bundle-relative lockfile path.
    lock_rel: &'a str,
    /// The document text, written as the stored copy.
    document: &'a str,
    /// The handed-in lockfile's bytes, when this write stores
    /// them at the lockfile path.
    lockfile: Option<&'a [u8]>,
    /// Whether the written concept names a lockfile, its own
    /// write's or a standing one the import leaves untouched.
    names_lockfile: bool,
    /// Whether this write stores the document copy. A
    /// provenance-only re-import leaves the standing copy, which
    /// is byte-identical to the document, exactly as it stands.
    write_document: bool,
    /// The origin recorded on the concept.
    origin: &'a str,
    /// The generation stamp.
    at: &'a str,
}

/// Write one model's stored files and then its concept: the
/// stored copy and the lockfile land before the concept that
/// names them, so no standing concept names a file that is not
/// there.
fn write_model(root: &Path, write: &ModelWrite<'_>, preserved: &[String]) -> std::io::Result<()> {
    if write.write_document {
        write_via_temp(&root.join(write.stored_rel), write.document)?;
    }
    if let Some(bytes) = write.lockfile {
        write_bytes_via_temp(&root.join(write.lock_rel), bytes)?;
    }
    let concept = render_concept(write, preserved);
    write_via_temp(&root.join(write.concept_rel), &concept)
}

/// What planning decided for one model.
enum Plan {
    /// No standing import; write both files, and a third when a
    /// lockfile is handed in.
    Write {
        /// What the write does with the handed-in lockfile.
        lockfile: LockfileAction,
    },
    /// The same document stands imported; write nothing.
    Already,
    /// A changed document; rewrite both files, carrying the
    /// preservation the standing concept earned. A provenance-only
    /// change, where the document stands identical and only the
    /// handed-in lockfile differs, takes this plan too, with no
    /// stamps dropped and the stored copy left standing.
    Reimport(ReimportPlan),
}

/// The preservation a re-import carries.
struct ReimportPlan {
    /// Whether a verified stamp stood and is dropped.
    dropped_verified: bool,
    /// Whether a `stale_after` record stood and is dropped.
    dropped_stale_after: bool,
    /// The standing frontmatter blocks the import does not manage,
    /// raw and in standing order.
    preserved: Vec<String>,
    /// What the write does with the lockfile.
    lockfile: LockfileAction,
    /// Whether the write stores the document copy again.
    rewrite_document: bool,
}

/// Plan one model's import against the standing bundle, reading
/// the concept and the stored copy and refusing every state the
/// import does not own.
fn plan_model(
    root: &Path,
    model: &Model,
    document: &str,
    concept_rel: &str,
    stored_rel: &str,
    lock_rel: &str,
    lockfile: Option<&[u8]>,
) -> std::io::Result<Plan> {
    let concept_path = root.join(concept_rel);
    let stored_path = root.join(stored_rel);
    let lock_path = root.join(lock_rel);
    if !concept_path.exists() {
        for candidate in [stored_rel.to_string(), other_stored_rel(stored_rel)] {
            if root.join(&candidate).exists() {
                return Err(invalid_input(format!(
                    "a stored OGS copy stands at {candidate} with no import concept beside \
                     it, and the import cannot tell what state the bundle is in; reconcile \
                     it by hand"
                )));
            }
        }
        if lock_path.exists() {
            return Err(invalid_input(format!(
                "a lockfile stands at {lock_rel} with no import concept beside it, and \
                 the import cannot tell what state the bundle is in; reconcile it by hand"
            )));
        }
        return Ok(Plan::Write {
            lockfile: if lockfile.is_some() {
                LockfileAction::Write
            } else {
                LockfileAction::None
            },
        });
    }
    let text = std::fs::read_to_string(&concept_path)?;
    let parsed = frontmatter::parse_document(&text);
    let Some(fm) = &parsed.frontmatter else {
        return Err(invalid_input(format!(
            "a file stands at {concept_rel} with no frontmatter, and the import cannot \
             tell whether it is the import of the model {}; reconcile it by hand",
            model.id
        )));
    };
    if fm.get_scalar("x-looseleaf-ogs-model") != Some(model.id.as_str()) {
        return Err(invalid_input(format!(
            "a concept stands at {concept_rel} that is not the import of the model {}, \
             and the import writes nothing over work it does not own",
            model.id
        )));
    }
    if fm.get_scalar("x-looseleaf-ogs-schema").is_none() {
        return Err(invalid_input(format!(
            "the concept at {concept_rel} carries no x-looseleaf-ogs-schema marker, and \
             the import cannot tell whether it is an ontology import; reconcile it by hand"
        )));
    }
    if !sources_name(&parsed, stored_rel) {
        return Err(invalid_input(format!(
            "the concept for the model {} names a different stored copy than {stored_rel}, \
             and the import overwrites nothing its markers do not name",
            model.id
        )));
    }
    if fm.get_scalar("superseded_by").is_some() {
        return Err(invalid_input(format!(
            "the concept for the model {} carries a superseded_by pointer, and the import \
             reverses no deprecation",
            model.id
        )));
    }
    if !stored_path.exists() {
        return Err(invalid_input(format!(
            "the import concept for the model {} stands at {concept_rel} but its stored \
             copy at {stored_rel} is missing, and the import cannot tell what state the \
             bundle is in; reconcile it by hand",
            model.id
        )));
    }
    let standing_lockfile =
        check_lockfile_standing(fm, &parsed, &lock_path, concept_rel, lock_rel)?;
    let stored = std::fs::read_to_string(&stored_path)?;
    if stored == document {
        check_body_untouched(&stored, &parsed.body, stored_rel)?;
        let Some(bytes) = lockfile else {
            return Ok(Plan::Already);
        };
        if standing_lockfile.as_deref() == Some(bytes) {
            return Ok(Plan::Already);
        }
        return Ok(Plan::Reimport(ReimportPlan {
            dropped_verified: false,
            dropped_stale_after: false,
            preserved: preserved_blocks_keeping(&text, fm, &["verified", "stale_after"]),
            lockfile: LockfileAction::Write,
            rewrite_document: false,
        }));
    }
    check_body_untouched(&stored, &parsed.body, stored_rel)?;
    let action = if lockfile.is_some() {
        LockfileAction::Write
    } else if standing_lockfile.is_some() {
        LockfileAction::Standing
    } else {
        LockfileAction::None
    };
    Ok(Plan::Reimport(plan_reimport(fm, &text, action)))
}

/// Read the standing concept's lockfile state, refusing the
/// states the import cannot read, and return the standing
/// lockfile's bytes when one stands named by the concept, the
/// bytes the caller's comparisons then use. Standing is decided
/// by reading, on the stored copy's own discipline: a marker
/// naming the lockfile is the naming, and the named path must be
/// a regular file the import can read, a marker whose file is
/// missing or not a readable file being divergent state. The
/// concept's sources must carry the lockfile entry naming the
/// same path, the concept's second naming, and a marker standing
/// with that entry gone is divergent state too. A lockfile file
/// standing with no marker naming it is an orphan. Each state is
/// refused on every path that reads the concept.
fn check_lockfile_standing(
    fm: &frontmatter::Frontmatter,
    parsed: &frontmatter::Document,
    lock_path: &Path,
    concept_rel: &str,
    lock_rel: &str,
) -> std::io::Result<Option<Vec<u8>>> {
    match fm.get_scalar("x-looseleaf-ogs-lockfile") {
        Some(named) if named != lock_rel => Err(invalid_input(format!(
            "{concept_rel} names the lockfile {named}, not the lockfile at {lock_rel}, \
             and the import overwrites nothing it does not own"
        ))),
        Some(_) => {
            let unreadable = || {
                invalid_input(format!(
                    "the lockfile at {lock_rel} named by {concept_rel} is not a \
                     readable file, and the import cannot tell what state the bundle \
                     is in; reconcile it by hand"
                ))
            };
            let metadata = match std::fs::metadata(lock_path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Err(invalid_input(format!(
                        "the lockfile at {lock_rel} named by {concept_rel} is missing, and \
                         the import cannot tell what state the bundle is in; reconcile it \
                         by hand"
                    )));
                }
                Err(_) => return Err(unreadable()),
            };
            if !metadata.is_file() {
                return Err(unreadable());
            }
            let bytes = std::fs::read(lock_path).map_err(|_| unreadable())?;
            if !sources_name(parsed, lock_rel) {
                return Err(invalid_input(format!(
                    "{concept_rel} names the lockfile at {lock_rel} in its markers but \
                     carries no sources entry naming it, so its lockfile naming was \
                     altered, and the import cannot certify it; reconcile it by hand"
                )));
            }
            Ok(Some(bytes))
        }
        None => {
            if lock_path.exists() {
                Err(invalid_input(format!(
                    "a lockfile stands at {lock_rel} with no marker naming it in \
                     {concept_rel}, and the import cannot tell what state the bundle is \
                     in; reconcile it by hand"
                )))
            } else {
                Ok(None)
            }
        }
    }
}

/// The stored copy path in the other syntax, the path a stored
/// copy of the same model stands at when it was imported from a
/// document of the other syntax.
fn other_stored_rel(stored_rel: &str) -> String {
    if let Some(stem) = stored_rel.strip_suffix(".ogs.json") {
        format!("{stem}.ogs.yaml")
    } else if let Some(stem) = stored_rel.strip_suffix(".ogs.yaml") {
        format!("{stem}.ogs.json")
    } else {
        stored_rel.to_string()
    }
}

/// Whether the parsed concept's sources name `stored_rel` as a
/// resource.
fn sources_name(parsed: &frontmatter::Document, stored_rel: &str) -> bool {
    let Some(fm) = &parsed.frontmatter else {
        return false;
    };
    let Some(Value::List(entries)) = fm.get("sources") else {
        return false;
    };
    entries.iter().any(|entry| match entry {
        Value::Scalar(text) => text == stored_rel,
        Value::Map(_) => entry.get("resource").and_then(Value::as_scalar) == Some(stored_rel),
        Value::List(_) => false,
    })
}

/// Verify the standing concept's body is exactly the body the
/// stored document renders. Both re-import paths run the check,
/// the no-op path before it certifies the import as already
/// standing and the changed path before it rewrites, so a concept
/// a hand has edited since its import is never blessed or
/// overwritten, and a stored copy left ahead of its concept by an
/// interrupted write is refused loudly instead of certified. The
/// check first verifies the copy's own truth: the syntax its
/// bytes determine must be the syntax its name claims, because a
/// copy swapped for the other syntax's form of the same model
/// renders the identical body and would otherwise be certified.
fn check_body_untouched(
    stored: &str,
    standing_body: &str,
    stored_rel: &str,
) -> std::io::Result<()> {
    let stored_model = parse_ogs_document(stored).map_err(|error| {
        invalid_input(format!(
            "the stored copy at {stored_rel} no longer parses, {error}"
        ))
    })?;
    let named_syntax = if stored_rel.ends_with(".ogs.json") {
        Some(Syntax::Json)
    } else if stored_rel.ends_with(".ogs.yaml") {
        Some(Syntax::Yaml)
    } else {
        None
    };
    if let Some(named) = named_syntax
        && stored_model.syntax != named
    {
        return Err(invalid_input(format!(
            "the stored copy at {stored_rel} stands in the other syntax than its name \
             claims, and the import cannot tell what state the bundle is in; reconcile \
             it by hand"
        )));
    }
    if body_in_file(&stored_model, stored_rel) != standing_body {
        return Err(invalid_input(format!(
            "the concept for the model {} has been edited since its import, and the \
             import overwrites no hand edits; reconcile the edits by hand",
            stored_model.id
        )));
    }
    Ok(())
}

/// Read the re-import plan off the standing concept: which
/// claim-side stamps drop, and which unmanaged frontmatter blocks
/// stand preserved.
fn plan_reimport(
    fm: &frontmatter::Frontmatter,
    text: &str,
    lockfile: LockfileAction,
) -> ReimportPlan {
    ReimportPlan {
        dropped_verified: fm.get("verified").is_some(),
        dropped_stale_after: fm.get("stale_after").is_some(),
        preserved: preserved_blocks(text, fm),
        lockfile,
        rewrite_document: true,
    }
}

/// The frontmatter keys the import manages; a re-import drops the
/// managed keys it rewrites and the claim-side stamps a material
/// change voids, and preserves every other top-level block.
const MANAGED_KEYS: [&str; 12] = [
    "type",
    "title",
    "description",
    "generated",
    "sources",
    "verified",
    "stale_after",
    "superseded_by",
    "x-looseleaf-ogs-schema",
    "x-looseleaf-ogs-model",
    "x-looseleaf-ogs-source",
    "x-looseleaf-ogs-lockfile",
];

/// Collect the standing frontmatter blocks whose top-level key the
/// import does not manage, raw and in standing order. The span the
/// frontmatter reader returns first is the frontmatter itself,
/// markers included; the body after it is never scanned.
fn preserved_blocks(text: &str, frontmatter: &frontmatter::Frontmatter) -> Vec<String> {
    preserved_blocks_keeping(text, frontmatter, &[])
}

/// The preserved blocks with named managed keys carried over too,
/// for the provenance-only re-import, which keeps the standing
/// `verified` and `stale_after` blocks because the model's content
/// has not materially changed.
fn preserved_blocks_keeping(
    text: &str,
    frontmatter: &frontmatter::Frontmatter,
    keep: &[&str],
) -> Vec<String> {
    let wanted: Vec<&str> = frontmatter
        .entries()
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| !MANAGED_KEYS.contains(key) || keep.contains(key))
        .collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let Some((span, _)) = frontmatter_span(text) else {
        return Vec::new();
    };
    let mut blocks: Vec<String> = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for line in span.lines().skip(1) {
        if line.trim_end() == "---" {
            break;
        }
        if let Some(key) = top_entry_key(line) {
            if let Some((done_key, block)) = current.take()
                && wanted.contains(&done_key.as_str())
            {
                blocks.push(block.join("\n"));
            }
            current = Some((key, vec![line.to_owned()]));
        } else if let Some((_, block)) = &mut current {
            block.push(line.to_owned());
        }
    }
    if let Some((done_key, block)) = current.take()
        && wanted.contains(&done_key.as_str())
    {
        blocks.push(block.join("\n"));
    }
    blocks
}

/// Derive a model's concept and stored copy paths from its id:
/// the slug under `curated/`, the concept at the slug and the
/// stored copy at the slug with the syntax's extension.
fn derived_paths(model: &Model) -> Result<(String, String), String> {
    let slug = slug_of(&model.id);
    if slug.is_empty() {
        return Err(format!("the model id {} derives no bundle path", model.id));
    }
    if slug == "index" || slug == "log" {
        return Err(format!(
            "the model id {} derives the path curated/{slug}.md, which the bundle \
             reserves for its own {slug}",
            model.id
        ));
    }
    let stored = match model.syntax {
        Syntax::Json => format!("curated/{slug}.ogs.json"),
        Syntax::Yaml => format!("curated/{slug}.ogs.yaml"),
    };
    Ok((format!("curated/{slug}.md"), stored))
}

/// Which syntax a document stands in, determined by its first
/// non-whitespace character and never revised: an opening brace
/// reads as JSON and anything else reads as YAML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Syntax {
    /// The document stands in JSON.
    Json,
    /// The document stands in YAML.
    Yaml,
}

/// Determine a document's syntax from its first non-whitespace
/// character.
fn syntax_of(document: &str) -> Syntax {
    match document.chars().find(|c| !c.is_whitespace()) {
        Some('{') => Syntax::Json,
        _ => Syntax::Yaml,
    }
}

/// Parse an ontology document of either syntax into its model,
/// determining the syntax by the document's first non-whitespace
/// character with no fallback, dispatching on the declared schema
/// before any shape is read, and running the extraction and the
/// validation set.
fn parse_ogs_document(document: &str) -> Result<Model, String> {
    let syntax = syntax_of(document);
    let root = match syntax {
        Syntax::Json => parse_json(document)?,
        Syntax::Yaml => parse_yaml(document)?,
    };
    let entries = entries_of(&root, "the document's root")?;
    dispatch_schema(entries, syntax)?;
    extract_model(entries, syntax)
}

/// Dispatch on the document's schema member: the two addresses
/// the import carries pass, any other address refuses by name,
/// and a document naming another specification, or none, refuses
/// before any shape is read from it.
fn dispatch_schema(entries: &[(String, Node)], syntax: Syntax) -> Result<(), String> {
    let Some(node) = child(entries, "schema") else {
        return Err(
            "the document declares no schema, and the import cannot tell which \
             specification it stands under"
                .to_string(),
        );
    };
    let schema = text_of(node, syntax, "the document's schema")?;
    if schema == SCHEMA_1_1_0 || schema == SCHEMA_1_0_0 {
        return Ok(());
    }
    Err(format!(
        "the document declares the schema {schema}, which this import does not carry"
    ))
}

// ----------------------------------------------------------------
// The JSON reader.
//
// A strict reader for the JSON form, producing the same Node
// tree the YAML reader produces. A node's span is its exact
// source substring. A JSON string's scalar text is its decoded
// string and its span keeps the surrounding quotes, which is how
// extraction tells a string from a non-string: a number, a
// boolean and null carry their exact source token as both span
// and text, so a scalar in a JSON tree is a string exactly when
// its span opens with a quote, and a scalar in a YAML tree is
// always a string, the YAML reader producing no other kind. The
// reader refuses trailing content after the root value,
// duplicate keys compared after decoding, nesting past 128
// levels, and every malformed token, each by name.
// ----------------------------------------------------------------

/// The deepest nesting the JSON reader carries.
const MAX_JSON_DEPTH: usize = 128;

/// Parse a JSON document into a Node tree.
pub(crate) fn parse_json(text: &str) -> Result<Node, String> {
    let mut parser = JsonParser {
        bytes: text.as_bytes(),
        text,
        pos: 0,
    };
    parser.skip_ws();
    let root = parser.parse_value(1)?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err("the document carries trailing content after its root value".to_string());
    }
    Ok(root)
}

/// A cursor over a JSON document's bytes.
struct JsonParser<'a> {
    /// The document's bytes.
    bytes: &'a [u8],
    /// The document's text, for span slicing.
    text: &'a str,
    /// The cursor's byte offset.
    pos: usize,
}

impl JsonParser<'_> {
    /// Skip JSON whitespace, the space, the tab and the two line
    /// endings.
    fn skip_ws(&mut self) {
        while let Some(byte) = self.bytes.get(self.pos) {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// The byte at the cursor, or the end-of-document refusal.
    fn peek(&self) -> Result<u8, String> {
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| "the document ends inside a JSON value".to_string())
    }

    /// Parse one value at the cursor, at nesting depth `depth`.
    fn parse_value(&mut self, depth: usize) -> Result<Node, String> {
        if depth > MAX_JSON_DEPTH {
            return Err(format!("the document nests past {MAX_JSON_DEPTH} levels"));
        }
        let start = self.pos;
        let node = match self.peek()? {
            b'{' => {
                let entries = self.parse_object(depth)?;
                Node {
                    span: self.text[start..self.pos].to_string(),
                    kind: NodeKind::Map(entries),
                }
            }
            b'[' => {
                let items = self.parse_array(depth)?;
                Node {
                    span: self.text[start..self.pos].to_string(),
                    kind: NodeKind::List(items),
                }
            }
            b'"' => {
                let decoded = self.parse_string()?;
                Node::scalar(decoded, self.text[start..self.pos].to_string())
            }
            b't' => {
                self.parse_literal("true")?;
                Node::scalar("true".to_string(), "true".to_string())
            }
            b'f' => {
                self.parse_literal("false")?;
                Node::scalar("false".to_string(), "false".to_string())
            }
            b'n' => {
                self.parse_literal("null")?;
                Node::scalar("null".to_string(), "null".to_string())
            }
            b'-' | b'0'..=b'9' => {
                let token = self.parse_number()?;
                Node::scalar(token.clone(), token)
            }
            _ => {
                return Err(format!(
                    "the document carries a token the JSON reader does not carry at \
                     byte {}",
                    self.pos
                ));
            }
        };
        Ok(node)
    }

    /// Parse an object at the cursor, the opening brace standing
    /// at the cursor on entry.
    fn parse_object(&mut self, depth: usize) -> Result<Vec<(String, Node)>, String> {
        self.pos += 1;
        let mut entries: Vec<(String, Node)> = Vec::new();
        self.skip_ws();
        if self.peek()? == b'}' {
            self.pos += 1;
            return Ok(entries);
        }
        loop {
            self.skip_ws();
            if self.peek()? != b'"' {
                return Err(format!(
                    "a JSON object key at byte {} is not a string",
                    self.pos
                ));
            }
            let key = self.parse_string()?;
            if entries.iter().any(|(standing, _)| *standing == key) {
                return Err(format!("duplicate key {key} in one object"));
            }
            self.skip_ws();
            if self.peek()? != b':' {
                return Err(format!(
                    "a JSON object at byte {} carries no colon after its key",
                    self.pos
                ));
            }
            self.pos += 1;
            self.skip_ws();
            let value = self.parse_value(depth + 1)?;
            entries.push((key, value));
            self.skip_ws();
            match self.peek()? {
                b',' => {
                    self.pos += 1;
                }
                b'}' => {
                    self.pos += 1;
                    return Ok(entries);
                }
                _ => {
                    return Err(format!(
                        "a JSON object at byte {} carries neither a comma nor a \
                         closing brace after a value",
                        self.pos
                    ));
                }
            }
        }
    }

    /// Parse an array at the cursor, the opening bracket standing
    /// at the cursor on entry.
    fn parse_array(&mut self, depth: usize) -> Result<Vec<Node>, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek()? == b']' {
            self.pos += 1;
            return Ok(items);
        }
        loop {
            let item = self.parse_value(depth + 1)?;
            items.push(item);
            self.skip_ws();
            match self.peek()? {
                b',' => {
                    self.pos += 1;
                    self.skip_ws();
                }
                b']' => {
                    self.pos += 1;
                    return Ok(items);
                }
                _ => {
                    return Err(format!(
                        "a JSON array at byte {} carries neither a comma nor a \
                         closing bracket after a value",
                        self.pos
                    ));
                }
            }
        }
    }

    /// Parse a string at the cursor, the opening quote standing at
    /// the cursor on entry, and return its decoded text.
    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1;
        let mut decoded = String::new();
        let mut run_start = self.pos;
        loop {
            let byte = self
                .peek()
                .map_err(|_| "a JSON string in the document never closes".to_string())?;
            match byte {
                b'"' => {
                    decoded.push_str(&self.text[run_start..self.pos]);
                    self.pos += 1;
                    return Ok(decoded);
                }
                b'\\' => {
                    decoded.push_str(&self.text[run_start..self.pos]);
                    self.pos += 1;
                    self.parse_escape(&mut decoded)?;
                    run_start = self.pos;
                }
                0x00..=0x1f => {
                    return Err("the document carries a control character inside a JSON \
                         string"
                        .to_string());
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
    }

    /// Parse one escape sequence, the backslash already consumed,
    /// and push its character.
    fn parse_escape(&mut self, decoded: &mut String) -> Result<(), String> {
        let byte = self
            .peek()
            .map_err(|_| "a JSON string in the document never closes".to_string())?;
        self.pos += 1;
        match byte {
            b'"' => decoded.push('"'),
            b'\\' => decoded.push('\\'),
            b'/' => decoded.push('/'),
            b'b' => decoded.push('\u{0008}'),
            b'f' => decoded.push('\u{000c}'),
            b'n' => decoded.push('\n'),
            b'r' => decoded.push('\r'),
            b't' => decoded.push('\t'),
            b'u' => {
                let first = self.parse_hex4()?;
                if (0xd800..0xdc00).contains(&first) {
                    if self.bytes.get(self.pos) == Some(&b'\\')
                        && self.bytes.get(self.pos + 1) == Some(&b'u')
                    {
                        self.pos += 2;
                        let second = self.parse_hex4()?;
                        if !(0xdc00..0xe000).contains(&second) {
                            return Err("the document carries a lone surrogate in a JSON \
                                 string escape"
                                .to_string());
                        }
                        let combined = 0x1_0000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                        let Some(c) = char::from_u32(combined) else {
                            return Err("the document carries a surrogate pair in a JSON \
                                 string escape that names no character"
                                .to_string());
                        };
                        decoded.push(c);
                    } else {
                        return Err("the document carries a lone surrogate in a JSON string \
                             escape"
                            .to_string());
                    }
                } else if (0xdc00..0xe000).contains(&first) {
                    return Err("the document carries a lone surrogate in a JSON string \
                         escape"
                        .to_string());
                } else {
                    let Some(c) = char::from_u32(first) else {
                        return Err("the document carries a unicode escape in a JSON string \
                             that names no character"
                            .to_string());
                    };
                    decoded.push(c);
                }
            }
            _ => {
                return Err("the document carries an invalid escape in a JSON string".to_string());
            }
        }
        Ok(())
    }

    /// Parse exactly four hexadecimal digits as a code unit.
    fn parse_hex4(&mut self) -> Result<u32, String> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = self
                .peek()
                .map_err(|_| "a JSON string in the document never closes".to_string())?;
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a') + 10,
                b'A'..=b'F' => u32::from(byte - b'A') + 10,
                _ => {
                    return Err("the document carries an invalid unicode escape in a JSON \
                         string"
                        .to_string());
                }
            };
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }

    /// Parse a literal at the cursor, `true`, `false` or `null`,
    /// refusing anything else by name.
    fn parse_literal(&mut self, literal: &str) -> Result<(), String> {
        if self.text[self.pos..].starts_with(literal) {
            self.pos += literal.len();
            Ok(())
        } else {
            Err(format!(
                "the document carries a malformed token at byte {}",
                self.pos
            ))
        }
    }

    /// Parse a number at the cursor under the JSON number grammar
    /// and return its exact source token.
    fn parse_number(&mut self) -> Result<String, String> {
        let start = self.pos;
        let mut end = self.pos;
        while let Some(byte) = self.bytes.get(end) {
            if matches!(byte, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                end += 1;
            } else {
                break;
            }
        }
        let token = &self.text[start..end];
        if !is_number_token(token) {
            return Err(format!(
                "the document carries a malformed number at byte {start}"
            ));
        }
        self.pos = end;
        Ok(token.to_string())
    }
}

/// Whether a token stands in the JSON number grammar: an optional
/// minus, an integer part with no leading zero, an optional
/// fraction and an optional exponent.
fn is_number_token(token: &str) -> bool {
    let bytes = token.as_bytes();
    let mut i = 0;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    match bytes.get(i) {
        Some(b'0') => {
            i += 1;
        }
        Some(b'1'..=b'9') => {
            while matches!(bytes.get(i), Some(b'0'..=b'9')) {
                i += 1;
            }
        }
        _ => return false,
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        if !matches!(bytes.get(i), Some(b'0'..=b'9')) {
            return false;
        }
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'-' | b'+')) {
            i += 1;
        }
        if !matches!(bytes.get(i), Some(b'0'..=b'9')) {
            return false;
        }
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
    }
    i == bytes.len()
}

/// Parse an integer from a scalar's text: an optional minus and
/// digits, nothing else. A number token in any other form, a
/// fraction or an exponent, is not an integer here.
fn parse_integer(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        return text.parse::<i64>().ok();
    }
    None
}

// ----------------------------------------------------------------
// Scalar kinds and the typed extraction helpers.
//
// A scalar's kind, read against the document's syntax. In a YAML
// tree every scalar is text, except the null the reader produces
// for an empty value and for a plain `null` or tilde token, which
// is the YAML form's null. In a JSON tree a scalar is text exactly when
// its span opens with a quote; the bare token null is the null
// kind and any other bare token is a non-string scalar carrying
// its token. A null standing in a member the format types as
// nullable counts as the member not standing, and the typed
// helpers take that nullability from their caller, because the
// format types it member by member; a null standing anywhere
// else refuses by name, as a non-string scalar in a string
// position does.
// ----------------------------------------------------------------

/// A scalar's kind in its document's syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScalarKind<'a> {
    /// A string scalar, carrying its decoded text.
    Text(&'a str),
    /// A non-string scalar, carrying its exact source token.
    Token(&'a str),
    /// A null, in either syntax's form.
    Null,
}

/// Read a node's scalar kind against the document's syntax, or
/// refuse when the node is not a scalar at all.
fn scalar_kind<'a>(node: &'a Node, syntax: Syntax, what: &str) -> Result<ScalarKind<'a>, String> {
    let Some(text) = node.as_scalar() else {
        return Err(format!("{what} is not a scalar"));
    };
    Ok(match syntax {
        Syntax::Yaml => {
            if text.is_empty() && node.span.is_empty() {
                ScalarKind::Null
            } else {
                ScalarKind::Text(text)
            }
        }
        Syntax::Json => {
            if node.span.starts_with('"') {
                ScalarKind::Text(text)
            } else if text == "null" {
                ScalarKind::Null
            } else {
                ScalarKind::Token(text)
            }
        }
    })
}

/// The text of a node that must stand as a string.
fn text_of(node: &Node, syntax: Syntax, what: &str) -> Result<String, String> {
    match scalar_kind(node, syntax, what)? {
        ScalarKind::Text(text) => Ok(text.to_string()),
        ScalarKind::Null => Err(format!("{what} is null, and the member takes a string")),
        ScalarKind::Token(token) => Err(format!(
            "{what} carries the value {token}, which is not a string"
        )),
    }
}

/// An optional string member: absent reads as not standing, a
/// string reads as its text, and a non-string scalar refuses by
/// name. A null reads as not standing only when `nullable`
/// stands, the format typing this member as nullable; anywhere
/// else a null refuses as a string position's null does.
fn opt_text(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<String>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    match scalar_kind(node, syntax, what)? {
        ScalarKind::Text(text) => Ok(Some(text.to_string())),
        ScalarKind::Null if nullable => Ok(None),
        ScalarKind::Null => Err(format!("{what} is null, and the member takes a string")),
        ScalarKind::Token(token) => Err(format!(
            "{what} carries the value {token}, which is not a string"
        )),
    }
}

/// A required string member, present and non-empty. No required
/// member is typed nullable, so a null reads as the member not
/// standing and the refusal names it as missing.
fn req_text(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<String, String> {
    match opt_text(entries, key, syntax, what, true)? {
        Some(text) if !text.is_empty() => Ok(text),
        _ => Err(format!("{what} carries no {key}")),
    }
}

/// An optional integer member, read through its token form.
fn opt_integer(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<i64>, String> {
    Ok(opt_integer_token(entries, key, syntax, what, nullable)?.map(|(_, value)| value))
}

/// An optional integer member, carried as its source token
/// beside its parsed value: absent reads as not standing, an
/// integer reads as itself in both forms, and anything else
/// refuses by name. A null reads as not standing only when
/// `nullable` stands.
fn opt_integer_token(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<(String, i64)>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    match (syntax, scalar_kind(node, syntax, what)?) {
        (_, ScalarKind::Null) if nullable => Ok(None),
        (_, ScalarKind::Null) => Err(format!("{what} is null, and the member takes an integer")),
        (Syntax::Yaml, ScalarKind::Text(text)) | (Syntax::Json, ScalarKind::Token(text)) => {
            match parse_integer(text) {
                Some(value) => Ok(Some((text.to_string(), value))),
                None => Err(format!(
                    "{what} carries the value {text}, which is not an integer"
                )),
            }
        }
        (_, ScalarKind::Text(text) | ScalarKind::Token(text)) => Err(format!(
            "{what} carries the value {text}, which is not an integer"
        )),
    }
}

/// An optional number member, carried as its source token:
/// absent reads as not standing, a number token reads as itself,
/// and anything else refuses by name. A null reads as not
/// standing only when `nullable` stands.
fn opt_number(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<String>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    match (syntax, scalar_kind(node, syntax, what)?) {
        (_, ScalarKind::Null) if nullable => Ok(None),
        (_, ScalarKind::Null) => Err(format!("{what} is null, and the member takes a number")),
        (Syntax::Yaml, ScalarKind::Text(text)) | (Syntax::Json, ScalarKind::Token(text)) => {
            if is_number_token(text) {
                Ok(Some(text.to_string()))
            } else {
                Err(format!(
                    "{what} carries the value {text}, which is not a number"
                ))
            }
        }
        (_, ScalarKind::Text(text) | ScalarKind::Token(text)) => Err(format!(
            "{what} carries the value {text}, which is not a number"
        )),
    }
}

/// A required number member, carried as its source token. A
/// null reads as the member not standing, as a required string
/// member's null does, and the refusal names it as missing.
fn req_number(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<String, String> {
    match opt_number(entries, key, syntax, what, true)? {
        Some(token) => Ok(token),
        None => Err(format!("{what} carries no {key}")),
    }
}

/// An optional boolean member: absent reads as not standing, the
/// tokens true and false read as themselves, and anything else
/// refuses by name. A null reads as not standing only when
/// `nullable` stands.
fn opt_bool(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<bool>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    match (syntax, scalar_kind(node, syntax, what)?) {
        (_, ScalarKind::Null) if nullable => Ok(None),
        (_, ScalarKind::Null) => Err(format!("{what} is null, and the member takes a boolean")),
        (Syntax::Yaml, ScalarKind::Text("true")) | (Syntax::Json, ScalarKind::Token("true")) => {
            Ok(Some(true))
        }
        (Syntax::Yaml, ScalarKind::Text("false")) | (Syntax::Json, ScalarKind::Token("false")) => {
            Ok(Some(false))
        }
        (_, ScalarKind::Text(text) | ScalarKind::Token(text)) => Err(format!(
            "{what} carries the value {text}, which is not a boolean"
        )),
    }
}

/// An optional list of strings: absent reads as not standing, a
/// sequence of strings reads as their texts, and a non-string
/// entry refuses by name. A null reads as not standing only
/// when `nullable` stands.
fn opt_text_list(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<Vec<String>>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    if matches!(scalar_kind(node, syntax, what), Ok(ScalarKind::Null)) {
        if nullable {
            return Ok(None);
        }
        return Err(format!("{what} is null, and the member takes a list"));
    }
    let Some(items) = node.as_list() else {
        return Err(format!("{what} is not a list"));
    };
    let mut values = Vec::new();
    for item in items {
        values.push(text_of(item, syntax, what)?);
    }
    Ok(Some(values))
}

/// A required list of strings, standing even when empty. A null
/// reads as the member not standing, as a required string
/// member's null does, and the refusal names it as missing.
fn req_text_list(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<Vec<String>, String> {
    match opt_text_list(entries, key, syntax, what, true)? {
        Some(values) => Ok(values),
        None => Err(format!("{what} carries no {key}")),
    }
}

/// Refuse when a mapping carries a member outside its allowed
/// set, the closedness the schema fixes at that level.
fn check_closed(entries: &[(String, Node)], allowed: &[&str], what: &str) -> Result<(), String> {
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) {
            return Err(format!(
                "{what} carries the member {key}, which the format does not define for it"
            ));
        }
    }
    Ok(())
}

/// Refuse when a text is longer than the format's cap for it,
/// counted in characters.
fn check_cap(text: &str, cap: usize, what: &str) -> Result<(), String> {
    let length = text.chars().count();
    if length > cap {
        return Err(format!(
            "{what} is {length} characters long, past the format's limit of {cap}"
        ));
    }
    Ok(())
}

/// Refuse when a list repeats an entry.
fn check_no_repeat(values: &[String], what: &str) -> Result<(), String> {
    for (index, value) in values.iter().enumerate() {
        if values[..index].contains(value) {
            return Err(format!("{what} repeats the entry {value}"));
        }
    }
    Ok(())
}

/// Separator-check every entry of a list of names.
fn check_names(values: &[String], what: &str) -> Result<(), String> {
    for value in values {
        check_name(value, what)?;
    }
    Ok(())
}

/// The span of a custom member, which must stand as an object:
/// absent reads as not standing, an object reads as its exact
/// source span, and any other shape refuses by name, a null
/// among them, because the format types no custom member as
/// nullable.
fn custom_span(
    entries: &[(String, Node)],
    syntax: Syntax,
    what: &str,
) -> Result<Option<String>, String> {
    let Some(node) = child(entries, "custom") else {
        return Ok(None);
    };
    if matches!(scalar_kind(node, syntax, what), Ok(ScalarKind::Null)) || node.as_map().is_none() {
        return Err(format!("the custom data of {what} is not an object"));
    }
    Ok(Some(node.span.clone()))
}

// ----------------------------------------------------------------
// The extracted model.
//
// The model the extraction builds, one struct per construct of
// the format, carrying exactly what the rendering and the
// validation read. A member the format types as free data, the
// custom member wherever it stands, is carried as its exact
// source span and nothing else.
// ----------------------------------------------------------------

/// An extracted ontology model.
struct Model {
    /// The syntax the document stands in.
    syntax: Syntax,
    /// The declared schema address.
    schema: String,
    /// The document's own version string.
    version: String,
    /// The model's id, from which the concept path derives.
    id: String,
    /// The model's name, when it stands.
    name: Option<String>,
    /// The model's description, when it stands.
    description: Option<String>,
    /// The declared nodes, in document order.
    nodes: Vec<NodeDef>,
    /// The declared relationships, in document order.
    relationships: Vec<RelationshipDef>,
    /// The model's extensions, when they stand.
    extensions: Option<ModelExtensions>,
}

/// An extracted node.
struct NodeDef {
    /// The node's id, its key in the nodes map.
    id: String,
    /// The label shorthand, when it stands.
    label: Option<String>,
    /// The expanded labels, when they stand.
    labels: Option<Labels>,
    /// The node's properties, in document order.
    properties: Vec<Property>,
    /// The node's constraints, in document order.
    constraints: Vec<Constraint>,
    /// The node's indexes, in document order.
    indexes: Vec<Index>,
    /// The node's display data, when it stands.
    display: Option<Display>,
    /// The node extensions envelope's custom data span, when it
    /// stands.
    extensions_custom: Option<String>,
    /// The node's description, when it stands.
    description: Option<String>,
    /// The node's aliases.
    aliases: Vec<String>,
    /// The node's reference, when it stands.
    reference: Option<String>,
}

/// An extracted expanded labels object.
struct Labels {
    /// The identifier label, when it stands.
    identifier: Option<String>,
    /// The implied labels.
    implied: Vec<String>,
    /// The optional labels.
    optional: Vec<String>,
    /// The labels extensions' custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted property, of a node or a relationship.
struct Property {
    /// The property's id, its key in the properties map.
    id: String,
    /// The property's Neo4j type, when it stands.
    kind: Option<String>,
    /// The property's dimension, when it stands, carried as its
    /// source token beside its parsed value: the rendering
    /// prints the token and the rules read the value.
    dimension: Option<(String, i64)>,
    /// The `must_exist` flag, when it stands.
    must_exist: Option<bool>,
    /// The unique flag, when it stands.
    unique: Option<bool>,
    /// The key flag, when it stands.
    key: Option<bool>,
    /// The property's database name, when it stands.
    name: Option<String>,
    /// The property's description, when it stands.
    description: Option<String>,
    /// The property's aliases.
    aliases: Vec<String>,
    /// The property's reference, when it stands.
    reference: Option<String>,
    /// The property's pattern, when it stands.
    pattern: Option<String>,
    /// The property's `one_of` list, when it stands.
    one_of: Option<Vec<String>>,
    /// The property extensions' custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted constraint, of a node or a relationship.
struct Constraint {
    /// The constraint's id, its key in the constraints map.
    id: String,
    /// The constraint's type.
    kind: String,
    /// The properties the constraint covers.
    properties: Vec<String>,
    /// The constraint's database name, when it stands.
    name: Option<String>,
    /// The constraint extensions' custom data span, when it
    /// stands.
    custom: Option<String>,
}

/// An extracted index, of a node or a relationship.
struct Index {
    /// The index's id, its key in the indexes map.
    id: String,
    /// The index's type.
    kind: String,
    /// The index's labels, standing only on a node index.
    labels: Option<Vec<String>>,
    /// The properties the index covers.
    properties: Vec<String>,
    /// The index's options, when they stand.
    options: Option<IndexOptions>,
    /// The index's database name, when it stands.
    name: Option<String>,
    /// The index's custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted index options object.
struct IndexOptions {
    /// The options' type, matching the index's type.
    options_type: String,
    /// The options' members in document order, each carried in
    /// the kind its definition types it as.
    entries: Vec<(String, OptValue)>,
}

/// One index option value, in the kind its definition types it.
enum OptValue {
    /// A string value.
    Text(String),
    /// An integer value.
    Integer(i64),
    /// A boolean value.
    Bool(bool),
    /// A number value, carried as its source token.
    Number(String),
    /// A list of numbers, carried as their source tokens.
    Numbers(Vec<String>),
}

/// An extracted node display object.
struct Display {
    /// The x coordinate, as its source token.
    x: String,
    /// The y coordinate, as its source token.
    y: String,
    /// The colour, when it stands.
    colour: Option<String>,
    /// The display's custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted relationship.
struct RelationshipDef {
    /// The relationship's id, its key in the relationships map.
    id: String,
    /// The relationship's type.
    relationship_type: String,
    /// The relationship's from end.
    from: Target,
    /// The relationship's to end.
    to: Target,
    /// The relationship's properties, in document order.
    properties: Vec<Property>,
    /// The relationship's constraints, in document order.
    constraints: Vec<Constraint>,
    /// The relationship's indexes, in document order.
    indexes: Vec<Index>,
    /// The relationship extensions envelope's custom data span,
    /// when it stands.
    extensions_custom: Option<String>,
    /// The relationship's description, when it stands.
    description: Option<String>,
    /// The relationship's aliases.
    aliases: Vec<String>,
    /// The relationship's reference, when it stands.
    reference: Option<String>,
}

/// An extracted relationship end.
struct Target {
    /// The node the end names, when it names one.
    node: Option<String>,
    /// The label the end names, when it names one.
    label: Option<String>,
    /// The end's exact count, when it stands, carried as its
    /// source token beside its parsed value.
    count: Option<(String, i64)>,
    /// The end's minimum count, when it stands, in the same
    /// two forms.
    min_count: Option<(String, i64)>,
    /// The end's maximum count, when it stands, in the same
    /// two forms.
    max_count: Option<(String, i64)>,
}

/// An extracted model extensions object.
struct ModelExtensions {
    /// The data source tables, in document order.
    tables: Vec<Table>,
    /// The data source mapping sets, in document order, each a
    /// set name and its mappings.
    mapping_sets: Vec<(String, Vec<Mapping>)>,
    /// The extensions' custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted data source table.
struct Table {
    /// The table's id, its key in the tables map.
    id: String,
    /// The table's source.
    source: String,
    /// The table's columns, in document order.
    columns: Vec<Column>,
    /// The table's primary key columns.
    primary_keys: Vec<String>,
    /// The table's foreign keys, in document order.
    foreign_keys: Vec<ForeignKey>,
    /// The table's custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted table column.
struct Column {
    /// The column's name, when it stands.
    name: Option<String>,
    /// The column's database type, when it stands.
    kind: Option<String>,
    /// The column's size, when it stands.
    size: Option<i64>,
    /// The column's suggested Neo4j type, when it stands.
    suggested: Option<String>,
    /// The column's supported Neo4j types, when the member
    /// stands.
    supported: Option<Vec<String>>,
    /// The column's nullable flag, when it stands.
    nullable: Option<bool>,
    /// The column's dimension, when it stands, carried as its
    /// source token beside its parsed value.
    dimension: Option<(String, i64)>,
    /// The column's custom data span, when it stands.
    custom: Option<String>,
}

/// An extracted foreign key.
struct ForeignKey {
    /// The foreign key's id, its key in the foreign keys map.
    id: String,
    /// The columns on this table's side, carried unchecked.
    columns: Vec<String>,
    /// The table the key references.
    references_table: String,
    /// The columns on the referenced side, carried unchecked.
    references_columns: Vec<String>,
    /// The reference's custom data span, when it stands.
    references_custom: Option<String>,
    /// The foreign key's custom data span, when it stands.
    custom: Option<String>,
}

/// The kind of a data source mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MappingKind {
    /// A node mapping.
    Node,
    /// A query mapping.
    Query,
    /// A relationship mapping.
    Relationship,
}

impl MappingKind {
    /// The kind's token in the format.
    fn token(self) -> &'static str {
        match self {
            MappingKind::Node => "NODE",
            MappingKind::Query => "QUERY",
            MappingKind::Relationship => "RELATIONSHIP",
        }
    }
}

/// An extracted data source mapping, of any of the three kinds;
/// the members a kind does not carry stand empty.
struct Mapping {
    /// The mapping's kind.
    kind: MappingKind,
    /// The mapped node, on a node mapping.
    node: Option<String>,
    /// The mapped relationship, on a relationship mapping.
    relationship: Option<String>,
    /// The mapping's table.
    table: String,
    /// The mapping's query, on a query mapping.
    query: Option<String>,
    /// The from node target, on a relationship mapping.
    from_node: Option<TargetMapping>,
    /// The to node target, on a relationship mapping.
    to_node: Option<TargetMapping>,
    /// The mapping's property mappings, in document order.
    properties: Vec<(String, String)>,
    /// The mapping's mode, when it stands.
    mode: Option<String>,
    /// The mapping's match label, when it stands.
    match_label: Option<String>,
    /// The mapping's key properties.
    key: Vec<String>,
    /// The mapping's `depends_on`, when it stands.
    depends_on: Option<String>,
    /// The mapping's own id member, when it stands.
    own_id: Option<String>,
}

/// An extracted mapping target, a relationship mapping's end.
struct TargetMapping {
    /// The target's label, when it stands.
    label: Option<String>,
    /// The target's property mappings, in document order.
    properties: Vec<(String, String)>,
}

/// The entries of an optional mapping member: absent reads as
/// not standing. A null reads as not standing only when
/// `nullable` stands; no mapping member the format defines is
/// typed nullable, so the callers pass it false and a null
/// refuses by name.
fn opt_map<'a>(
    entries: &'a [(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<&'a [(String, Node)]>, String> {
    let Some(node) = child(entries, key) else {
        return Ok(None);
    };
    if matches!(scalar_kind(node, syntax, what), Ok(ScalarKind::Null)) {
        if nullable {
            return Ok(None);
        }
        return Err(format!("{what} is null, and the member takes a mapping"));
    }
    Ok(Some(entries_of(node, what)?))
}

/// The entries of a required mapping member: absent and null
/// refuse as the member not standing.
fn req_map<'a>(
    entries: &'a [(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<&'a [(String, Node)], String> {
    match opt_map(entries, key, syntax, what, true)? {
        Some(found) => Ok(found),
        None => Err(format!("{what} carries no {key}")),
    }
}

/// The entries of a map member of a model, a nodes or properties
/// map and its kin: absent reads as an empty map, a standing
/// member that is not a mapping refuses by name, and a null
/// refuses the same way, no map member being typed nullable.
fn member_map<'a>(
    entries: &'a [(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<Vec<(&'a str, &'a Node)>, String> {
    let Some(found) = opt_map(entries, key, syntax, what, false)? else {
        return Ok(Vec::new());
    };
    Ok(found.iter().map(|(k, v)| (k.as_str(), v)).collect())
}

/// The custom span of an extensions envelope member: absent
/// reads as not standing, a standing envelope is closed to the
/// custom member alone, and its custom member reads as a span.
fn envelope_custom(
    entries: &[(String, Node)],
    key: &str,
    syntax: Syntax,
    what: &str,
) -> Result<Option<String>, String> {
    let Some(found) = opt_map(entries, key, syntax, what, false)? else {
        return Ok(None);
    };
    check_closed(found, &["custom"], what)?;
    custom_span(found, syntax, what)
}

// ----------------------------------------------------------------
// Extraction and validation.
//
// Extraction reads the tree into the model under the schema's
// closedness, required members and closed sets, and the format's
// own rules that speak of one construct at a time; the
// validation pass then reads the whole model for the rules that
// speak across constructs, the reference rules and the mapping
// discipline. Names at every level pass the separator check,
// because they render in backticks in authored lines.
// ----------------------------------------------------------------

/// Extract and validate the model at a document's root.
fn extract_model(entries: &[(String, Node)], syntax: Syntax) -> Result<Model, String> {
    check_closed(
        entries,
        &[
            "schema",
            "version",
            "id",
            "name",
            "description",
            "nodes",
            "relationships",
            "extensions",
        ],
        "the model",
    )?;
    let schema = req_text(entries, "schema", syntax, "the model")?;
    let version = req_text(entries, "version", syntax, "the model")?;
    let id = req_text(entries, "id", syntax, "the model")?;
    check_name(&id, "model id")?;
    let name = opt_text(entries, "name", syntax, "the model's name", false)?;
    if let Some(name) = &name {
        check_cap(name, 256, "the model's name")?;
    }
    let description = opt_text(
        entries,
        "description",
        syntax,
        "the model's description",
        false,
    )?;
    if let Some(description) = &description {
        check_cap(description, 65_536, "the model's description")?;
    }
    let mut nodes = Vec::new();
    for (key, node) in member_map(entries, "nodes", syntax, "the model's nodes")? {
        check_name(key, "node id")?;
        nodes.push(extract_node(key, node, syntax)?);
    }
    let mut relationships = Vec::new();
    for (key, node) in member_map(
        entries,
        "relationships",
        syntax,
        "the model's relationships",
    )? {
        check_name(key, "relationship id")?;
        relationships.push(extract_relationship(key, node, syntax)?);
    }
    let extensions = match opt_map(
        entries,
        "extensions",
        syntax,
        "the model's extensions",
        false,
    )? {
        Some(found) => Some(extract_model_extensions(found, syntax)?),
        None => None,
    };
    let model = Model {
        syntax,
        schema,
        version,
        id,
        name,
        description,
        nodes,
        relationships,
        extensions,
    };
    validate_model(&model)?;
    Ok(model)
}

/// Extract one node.
fn extract_node(id: &str, node: &Node, syntax: Syntax) -> Result<NodeDef, String> {
    let what = format!("node {id}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &[
            "label",
            "labels",
            "properties",
            "constraints",
            "extensions",
            "description",
            "aliases",
            "reference",
        ],
        &what,
    )?;
    let label = opt_text(
        entries,
        "label",
        syntax,
        &format!("the label of {what}"),
        true,
    )?;
    if let Some(label) = &label {
        check_name(label, "label")?;
    }
    let labels = match opt_map(
        entries,
        "labels",
        syntax,
        &format!("the labels of {what}"),
        false,
    )? {
        Some(found) => Some(extract_labels(found, syntax, &what)?),
        None => None,
    };
    let mut properties = Vec::new();
    for (key, item) in member_map(
        entries,
        "properties",
        syntax,
        &format!("the properties of {what}"),
    )? {
        check_name(key, "property id")?;
        properties.push(extract_property(key, item, syntax)?);
    }
    let mut constraints = Vec::new();
    for (key, item) in member_map(
        entries,
        "constraints",
        syntax,
        &format!("the constraints of {what}"),
    )? {
        check_name(key, "constraint id")?;
        constraints.push(extract_constraint(key, item, syntax)?);
    }
    let extensions = extract_node_extensions(entries, syntax, &what)?;
    let indexes = extensions.indexes;
    let display = extensions.display;
    let extensions_custom = extensions.custom;
    let (description, aliases, reference) = extract_meaning(entries, syntax, &what)?;
    Ok(NodeDef {
        id: id.to_string(),
        label,
        labels,
        properties,
        constraints,
        indexes,
        display,
        extensions_custom,
        description,
        aliases,
        reference,
    })
}

/// Extract one expanded labels object.
fn extract_labels(
    entries: &[(String, Node)],
    syntax: Syntax,
    owner: &str,
) -> Result<Labels, String> {
    let what = format!("the labels of {owner}");
    check_closed(
        entries,
        &["identifier", "implied", "optional", "extensions"],
        &what,
    )?;
    let identifier = opt_text(
        entries,
        "identifier",
        syntax,
        &format!("the identifier of {what}"),
        true,
    )?;
    if let Some(identifier) = &identifier {
        check_name(identifier, "label")?;
    }
    let implied = opt_text_list(
        entries,
        "implied",
        syntax,
        &format!("the implied labels of {owner}"),
        false,
    )?
    .unwrap_or_default();
    check_no_repeat(&implied, &format!("the implied labels of {owner}"))?;
    check_names(&implied, "label")?;
    let optional = opt_text_list(
        entries,
        "optional",
        syntax,
        &format!("the optional labels of {owner}"),
        false,
    )?
    .unwrap_or_default();
    check_no_repeat(&optional, &format!("the optional labels of {owner}"))?;
    check_names(&optional, "label")?;
    let custom = envelope_custom(
        entries,
        "extensions",
        syntax,
        &format!("the labels extensions of {owner}"),
    )?;
    Ok(Labels {
        identifier,
        implied,
        optional,
        custom,
    })
}

/// The meaning fields a node, a relationship and a property
/// share, as a tuple of description, aliases and reference.
type Meaning = (Option<String>, Vec<String>, Option<String>);

/// Extract the meaning fields of one construct: its description
/// under the format's cap for element descriptions, its aliases
/// with the no-repeat rule, and its reference.
fn extract_meaning(
    entries: &[(String, Node)],
    syntax: Syntax,
    what: &str,
) -> Result<Meaning, String> {
    let description = opt_text(
        entries,
        "description",
        syntax,
        &format!("the description of {what}"),
        false,
    )?;
    if let Some(description) = &description {
        check_cap(description, 1024, &format!("the description of {what}"))?;
    }
    let aliases = opt_text_list(
        entries,
        "aliases",
        syntax,
        &format!("the aliases of {what}"),
        false,
    )?
    .unwrap_or_default();
    check_no_repeat(&aliases, &format!("the aliases of {what}"))?;
    check_names(&aliases, "alias")?;
    let reference = opt_text(
        entries,
        "reference",
        syntax,
        &format!("the reference of {what}"),
        false,
    )?;
    Ok((description, aliases, reference))
}

/// The three constraint flags a property carries, gathered by
/// `extract_property_flags` so the property read stands shorter.
struct PropertyFlags {
    /// The `must_exist` flag, when it stands.
    must_exist: Option<bool>,
    /// The unique flag, when it stands.
    unique: Option<bool>,
    /// The key flag, when it stands.
    key: Option<bool>,
}

/// Extract a property's three constraint flags, each typed
/// nullable by the format.
fn extract_property_flags(
    entries: &[(String, Node)],
    syntax: Syntax,
    what: &str,
) -> Result<PropertyFlags, String> {
    let must_exist = opt_bool(
        entries,
        "must_exist",
        syntax,
        &format!("the must_exist flag of {what}"),
        true,
    )?;
    let unique = opt_bool(
        entries,
        "unique",
        syntax,
        &format!("the unique flag of {what}"),
        true,
    )?;
    let key = opt_bool(
        entries,
        "key",
        syntax,
        &format!("the key flag of {what}"),
        true,
    )?;
    Ok(PropertyFlags {
        must_exist,
        unique,
        key,
    })
}

/// Extract one property of a node or a relationship.
fn extract_property(id: &str, node: &Node, syntax: Syntax) -> Result<Property, String> {
    let what = format!("property {id}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &[
            "type",
            "dimension",
            "must_exist",
            "unique",
            "key",
            "extensions",
            "name",
            "description",
            "aliases",
            "reference",
            "pattern",
            "one_of",
        ],
        &what,
    )?;
    let property_type = opt_text(
        entries,
        "type",
        syntax,
        &format!("the type of {what}"),
        false,
    )?;
    if let Some(kind) = &property_type
        && !NEO4J_TYPES.contains(&kind.as_str())
    {
        return Err(format!(
            "{what} carries the type {kind}, which is not a Neo4j type the format defines"
        ));
    }
    let dimension = opt_integer_token(
        entries,
        "dimension",
        syntax,
        &format!("the dimension of {what}"),
        true,
    )?;
    let flags = extract_property_flags(entries, syntax, &what)?;
    let name = opt_text(
        entries,
        "name",
        syntax,
        &format!("the name of {what}"),
        true,
    )?;
    if let Some(name) = &name {
        check_cap(name, 256, &format!("the name of {what}"))?;
        check_name(name, "property name")?;
    }
    let (description, aliases, reference) = extract_meaning(entries, syntax, &what)?;
    let pattern = opt_text(
        entries,
        "pattern",
        syntax,
        &format!("the pattern of {what}"),
        false,
    )?;
    let one_of = opt_text_list(
        entries,
        "one_of",
        syntax,
        &format!("the one_of list of {what}"),
        false,
    )?;
    if let Some(values) = &one_of {
        check_names(values, "one_of entry")?;
    }
    if pattern.is_some() && one_of.is_some() {
        return Err(format!(
            "{what} carries both a pattern and a one_of list, and a property carries at most one of them"
        ));
    }
    let custom = envelope_custom(
        entries,
        "extensions",
        syntax,
        &format!("the extensions of {what}"),
    )?;
    Ok(Property {
        id: id.to_string(),
        kind: property_type,
        dimension,
        must_exist: flags.must_exist,
        unique: flags.unique,
        key: flags.key,
        name,
        description,
        aliases,
        reference,
        pattern,
        one_of,
        custom,
    })
}

/// Extract one constraint of a node or a relationship.
fn extract_constraint(id: &str, node: &Node, syntax: Syntax) -> Result<Constraint, String> {
    let what = format!("constraint {id}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &["type", "properties", "extensions", "name"],
        &what,
    )?;
    let constraint_type = req_text(entries, "type", syntax, &what)?;
    if !CONSTRAINT_TYPES.contains(&constraint_type.as_str()) {
        return Err(format!(
            "{what} carries the type {constraint_type}, which is not a constraint type the format defines"
        ));
    }
    let properties = req_text_list(
        entries,
        "properties",
        syntax,
        &format!("the properties of {what}"),
    )?;
    check_no_repeat(&properties, &format!("the properties of {what}"))?;
    check_names(&properties, "property id")?;
    if (constraint_type == "EXISTS" || constraint_type == "PROPERTY_TYPE") && properties.len() != 1
    {
        return Err(format!(
            "{what} is a constraint of type {constraint_type} covering {} properties, and a constraint of that type covers exactly one property",
            properties.len()
        ));
    }
    let name = opt_text(
        entries,
        "name",
        syntax,
        &format!("the name of {what}"),
        true,
    )?;
    if let Some(name) = &name {
        check_cap(name, 800, &format!("the name of {what}"))?;
        check_name(name, "constraint name")?;
    }
    let custom = envelope_custom(
        entries,
        "extensions",
        syntax,
        &format!("the extensions of {what}"),
    )?;
    Ok(Constraint {
        id: id.to_string(),
        kind: constraint_type,
        properties,
        name,
        custom,
    })
}

/// A node's extracted extensions envelope.
struct NodeExtensions {
    /// The envelope's indexes.
    indexes: Vec<Index>,
    /// The envelope's display, when it stands.
    display: Option<Display>,
    /// The envelope's custom data span, when it stands.
    custom: Option<String>,
}

/// Extract a node's extensions envelope: its indexes, its
/// display and its custom span.
fn extract_node_extensions(
    entries: &[(String, Node)],
    syntax: Syntax,
    owner: &str,
) -> Result<NodeExtensions, String> {
    let what = format!("the extensions of {owner}");
    let Some(found) = opt_map(entries, "extensions", syntax, &what, false)? else {
        return Ok(NodeExtensions {
            indexes: Vec::new(),
            display: None,
            custom: None,
        });
    };
    check_closed(found, &["indexes", "display", "custom"], &what)?;
    let mut indexes = Vec::new();
    for (key, item) in member_map(found, "indexes", syntax, &format!("the indexes of {owner}"))? {
        check_name(key, "index id")?;
        indexes.push(extract_index(key, item, syntax, true)?);
    }
    let display = match opt_map(
        found,
        "display",
        syntax,
        &format!("the display of {owner}"),
        false,
    )? {
        Some(display_entries) => Some(extract_display(display_entries, syntax, owner)?),
        None => None,
    };
    let custom = custom_span(found, syntax, &what)?;
    Ok(NodeExtensions {
        indexes,
        display,
        custom,
    })
}

/// A relationship's extracted extensions envelope.
struct RelationshipExtensions {
    /// The envelope's indexes.
    indexes: Vec<Index>,
    /// The envelope's custom data span, when it stands.
    custom: Option<String>,
}

/// Extract a relationship's extensions envelope: its indexes and
/// its custom span.
fn extract_relationship_extensions(
    entries: &[(String, Node)],
    syntax: Syntax,
    owner: &str,
) -> Result<RelationshipExtensions, String> {
    let what = format!("the extensions of {owner}");
    let Some(found) = opt_map(entries, "extensions", syntax, &what, false)? else {
        return Ok(RelationshipExtensions {
            indexes: Vec::new(),
            custom: None,
        });
    };
    check_closed(found, &["indexes", "custom"], &what)?;
    let mut indexes = Vec::new();
    for (key, item) in member_map(found, "indexes", syntax, &format!("the indexes of {owner}"))? {
        check_name(key, "index id")?;
        indexes.push(extract_index(key, item, syntax, false)?);
    }
    let custom = custom_span(found, syntax, &what)?;
    Ok(RelationshipExtensions { indexes, custom })
}

/// Extract one index of a node or a relationship; a node index
/// carries labels and a relationship index does not.
fn extract_index(
    id: &str,
    node: &Node,
    syntax: Syntax,
    with_labels: bool,
) -> Result<Index, String> {
    let what = format!("index {id}");
    let entries = entries_of(node, &what)?;
    if with_labels {
        check_closed(
            entries,
            &["type", "labels", "properties", "options", "custom", "name"],
            &what,
        )?;
    } else {
        check_closed(
            entries,
            &["type", "properties", "options", "custom", "name"],
            &what,
        )?;
    }
    let index_type = req_text(entries, "type", syntax, &what)?;
    if !INDEX_TYPES.contains(&index_type.as_str()) {
        return Err(format!(
            "{what} carries the type {index_type}, which is not an index type the format defines"
        ));
    }
    let labels = if with_labels {
        let values = req_text_list(entries, "labels", syntax, &format!("the labels of {what}"))?;
        check_no_repeat(&values, &format!("the labels of {what}"))?;
        check_names(&values, "label")?;
        Some(values)
    } else {
        None
    };
    let properties = req_text_list(
        entries,
        "properties",
        syntax,
        &format!("the properties of {what}"),
    )?;
    check_no_repeat(&properties, &format!("the properties of {what}"))?;
    check_names(&properties, "property id")?;
    let options = match opt_map(
        entries,
        "options",
        syntax,
        &format!("the options of {what}"),
        false,
    )? {
        Some(found) => Some(extract_options(found, syntax, &what, &index_type)?),
        None => None,
    };
    let name = opt_text(
        entries,
        "name",
        syntax,
        &format!("the name of {what}"),
        true,
    )?;
    if let Some(name) = &name {
        check_cap(name, 800, &format!("the name of {what}"))?;
        check_name(name, "index name")?;
    }
    let custom = custom_span(entries, syntax, &what)?;
    Ok(Index {
        id: id.to_string(),
        kind: index_type,
        labels,
        properties,
        options,
        name,
        custom,
    })
}

/// The members of one options definition: each member the
/// definition admits, the kind it types the member's value as,
/// and whether it types the member as nullable, the three read
/// from the published schema's own definitions.
fn options_def(options_type: &str) -> Option<Vec<(&'static str, OptKind, bool)>> {
    let def = match options_type {
        "FULLTEXT" => vec![
            ("type", OptKind::Text, false),
            ("fulltext.analyzer", OptKind::Text, true),
            ("fulltext.default_analyzer", OptKind::Text, false),
            ("fulltext.eventually_consistent", OptKind::Bool, false),
            (
                "fulltext.eventually_consistent_apply_parallelism",
                OptKind::Integer,
                false,
            ),
            (
                "fulltext.eventually_consistent_refresh_interval",
                OptKind::Text,
                false,
            ),
            (
                "fulltext.eventually_consistent_refresh_parallelism",
                OptKind::Integer,
                false,
            ),
            (
                "fulltext.eventually_consistent_index_update_queue_max_length",
                OptKind::Integer,
                false,
            ),
        ],
        "POINT" => vec![
            ("type", OptKind::Text, false),
            ("spatial.wgs-84.min", OptKind::Numbers, false),
            ("spatial.wgs-84.max", OptKind::Numbers, false),
            ("spatial.wgs-84-3d.min", OptKind::Numbers, false),
            ("spatial.wgs-84-3d.max", OptKind::Numbers, false),
            ("spatial.cartesian.min", OptKind::Numbers, false),
            ("spatial.cartesian.max", OptKind::Numbers, false),
            ("spatial.cartesian-3d.min", OptKind::Numbers, false),
            ("spatial.cartesian-3d.max", OptKind::Numbers, false),
        ],
        "VECTOR" => vec![
            ("type", OptKind::Text, false),
            ("vector.dimensions", OptKind::Integer, true),
            ("vector.similarity_function", OptKind::Text, false),
            (
                "vector.default_search_expansion_factor",
                OptKind::Number,
                true,
            ),
            ("vector.quantization.enabled", OptKind::Bool, false),
            ("vector.quantization.type", OptKind::Text, false),
            ("vector.hnsw.m", OptKind::Integer, false),
            ("vector.hnsw.ef_construction", OptKind::Integer, false),
        ],
        _ => return None,
    };
    Some(def)
}

/// The kind an options definition types one member's value as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptKind {
    /// A string value.
    Text,
    /// An integer value.
    Integer,
    /// A boolean value.
    Bool,
    /// A number value, carried as its source token.
    Number,
    /// A list of numbers, carried as their source tokens.
    Numbers,
}

/// Extract one index options object, checking its type against
/// the index's own type and each member against its definition.
fn extract_options(
    entries: &[(String, Node)],
    syntax: Syntax,
    owner: &str,
    index_type: &str,
) -> Result<IndexOptions, String> {
    let what = format!("the options of {owner}");
    let options_type = req_text(entries, "type", syntax, &what)?;
    if options_type != index_type {
        return Err(format!(
            "{what} carry the type {options_type}, which does not match the index's type {index_type}"
        ));
    }
    let Some(def) = options_def(&options_type) else {
        return Err(format!(
            "the format defines no options for an index of type {index_type}"
        ));
    };
    let allowed: Vec<&str> = def.iter().map(|(key, _, _)| *key).collect();
    check_closed(entries, &allowed, &what)?;
    let mut values = Vec::new();
    for (key, node) in entries {
        if key == "type" {
            continue;
        }
        // The closedness check above has refused every key
        // outside the definition, so the lookup cannot miss; a
        // miss would refuse with the closedness refusal rather
        // than pass in silence.
        let Some(&(_, kind, nullable)) = def.iter().find(|(member, _, _)| *member == key.as_str())
        else {
            return Err(format!(
                "{what} carries the member {key}, which the format does not define for it"
            ));
        };
        if let Some(value) = opt_value(node, kind, syntax, &what, nullable)? {
            values.push((key.clone(), value));
        }
    }
    Ok(IndexOptions {
        options_type,
        entries: values,
    })
}

/// Read one options member's value in the kind its definition
/// types it as; a null reads as the member not standing only
/// when the definition types the member as nullable, and
/// refuses by name anywhere else.
fn opt_value(
    node: &Node,
    kind: OptKind,
    syntax: Syntax,
    what: &str,
    nullable: bool,
) -> Result<Option<OptValue>, String> {
    if matches!(kind, OptKind::Numbers) {
        if matches!(scalar_kind(node, syntax, what), Ok(ScalarKind::Null)) {
            if nullable {
                return Ok(None);
            }
            return Err(format!("{what} carry a null, which is not a list"));
        }
        let Some(items) = node.as_list() else {
            return Err(format!("{what} carry a member that is not a list"));
        };
        let mut numbers = Vec::new();
        for item in items {
            match (syntax, scalar_kind(item, syntax, what)?) {
                (Syntax::Yaml, ScalarKind::Text(text))
                | (Syntax::Json, ScalarKind::Token(text)) => {
                    if !is_number_token(text) {
                        return Err(format!(
                            "{what} carry the value {text}, which is not a number"
                        ));
                    }
                    numbers.push(text.to_string());
                }
                (_, ScalarKind::Null) => {
                    return Err(format!("{what} carry a null, which is not a number"));
                }
                (_, ScalarKind::Text(text) | ScalarKind::Token(text)) => {
                    return Err(format!(
                        "{what} carry the value {text}, which is not a number"
                    ));
                }
            }
        }
        return Ok(Some(OptValue::Numbers(numbers)));
    }
    let scalar = scalar_kind(node, syntax, what)?;
    if matches!(kind, OptKind::Text) {
        return match scalar {
            ScalarKind::Null if nullable => Ok(None),
            ScalarKind::Null => Err(format!("{what} carry a null, which is not a string")),
            ScalarKind::Text(text) => Ok(Some(OptValue::Text(text.to_string()))),
            ScalarKind::Token(token) => Err(format!(
                "{what} carry the value {token}, which is not a string"
            )),
        };
    }
    let typed_text = match (syntax, scalar) {
        (_, ScalarKind::Null) => {
            if nullable {
                return Ok(None);
            }
            let kind_name = match kind {
                OptKind::Integer => "an integer",
                OptKind::Bool => "a boolean",
                OptKind::Number => "a number",
                OptKind::Text | OptKind::Numbers => {
                    unreachable!("the text and numbers kinds read above")
                }
            };
            return Err(format!("{what} carry a null, which is not {kind_name}"));
        }
        (Syntax::Yaml, ScalarKind::Text(text)) | (Syntax::Json, ScalarKind::Token(text)) => text,
        (_, ScalarKind::Text(text) | ScalarKind::Token(text)) => {
            return Err(format!(
                "{what} carry the value {text}, which is not the kind its definition types it as"
            ));
        }
    };
    let value = match kind {
        OptKind::Text => unreachable!("the text kind reads above"),
        OptKind::Integer => match parse_integer(typed_text) {
            Some(value) => OptValue::Integer(value),
            None => {
                return Err(format!(
                    "{what} carry the value {typed_text}, which is not an integer"
                ));
            }
        },
        OptKind::Bool => match typed_text {
            "true" => OptValue::Bool(true),
            "false" => OptValue::Bool(false),
            _ => {
                return Err(format!(
                    "{what} carry the value {typed_text}, which is not a boolean"
                ));
            }
        },
        OptKind::Number => {
            if !is_number_token(typed_text) {
                return Err(format!(
                    "{what} carry the value {typed_text}, which is not a number"
                ));
            }
            OptValue::Number(typed_text.to_string())
        }
        OptKind::Numbers => unreachable!("the numbers kind reads above"),
    };
    Ok(Some(value))
}

/// Extract one node display object.
fn extract_display(
    entries: &[(String, Node)],
    syntax: Syntax,
    owner: &str,
) -> Result<Display, String> {
    let what = format!("the display of {owner}");
    check_closed(entries, &["x", "y", "colour", "custom"], &what)?;
    let x = req_number(entries, "x", syntax, &what)?;
    let y = req_number(entries, "y", syntax, &what)?;
    let colour = opt_text(
        entries,
        "colour",
        syntax,
        &format!("the colour of {what}"),
        true,
    )?;
    let custom = custom_span(entries, syntax, &what)?;
    Ok(Display {
        x,
        y,
        colour,
        custom,
    })
}

/// Extract one relationship.
fn extract_relationship(id: &str, node: &Node, syntax: Syntax) -> Result<RelationshipDef, String> {
    let what = format!("relationship {id}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &[
            "type",
            "from",
            "to",
            "properties",
            "constraints",
            "extensions",
            "description",
            "aliases",
            "reference",
        ],
        &what,
    )?;
    let relationship_type = req_text(entries, "type", syntax, &what)?;
    check_name(&relationship_type, "relationship type")?;
    let from_entries = req_map(entries, "from", syntax, &what)?;
    let from = extract_target(from_entries, syntax, &format!("the from end of {what}"))?;
    let to_entries = req_map(entries, "to", syntax, &what)?;
    let to = extract_target(to_entries, syntax, &format!("the to end of {what}"))?;
    let mut properties = Vec::new();
    for (key, item) in member_map(
        entries,
        "properties",
        syntax,
        &format!("the properties of {what}"),
    )? {
        check_name(key, "property id")?;
        properties.push(extract_property(key, item, syntax)?);
    }
    let mut constraints = Vec::new();
    for (key, item) in member_map(
        entries,
        "constraints",
        syntax,
        &format!("the constraints of {what}"),
    )? {
        check_name(key, "constraint id")?;
        constraints.push(extract_constraint(key, item, syntax)?);
    }
    let extensions = extract_relationship_extensions(entries, syntax, &what)?;
    let indexes = extensions.indexes;
    let extensions_custom = extensions.custom;
    let (description, aliases, reference) = extract_meaning(entries, syntax, &what)?;
    Ok(RelationshipDef {
        id: id.to_string(),
        relationship_type,
        from,
        to,
        properties,
        constraints,
        indexes,
        extensions_custom,
        description,
        aliases,
        reference,
    })
}

/// Extract one relationship end, with the cardinality rules: an
/// exact count never stands beside a minimum or a maximum, no
/// count is negative, and a minimum never exceeds a maximum.
fn extract_target(
    entries: &[(String, Node)],
    syntax: Syntax,
    what: &str,
) -> Result<Target, String> {
    check_closed(
        entries,
        &["node", "label", "count", "min_count", "max_count"],
        what,
    )?;
    let node = opt_text(
        entries,
        "node",
        syntax,
        &format!("the node of {what}"),
        false,
    )?;
    if let Some(node) = &node {
        check_name(node, "node id")?;
    }
    let label = opt_text(
        entries,
        "label",
        syntax,
        &format!("the label of {what}"),
        false,
    )?;
    if let Some(label) = &label {
        check_name(label, "label")?;
    }
    let count = opt_integer_token(
        entries,
        "count",
        syntax,
        &format!("the count of {what}"),
        true,
    )?;
    let min_count = opt_integer_token(
        entries,
        "min_count",
        syntax,
        &format!("the minimum count of {what}"),
        true,
    )?;
    let max_count = opt_integer_token(
        entries,
        "max_count",
        syntax,
        &format!("the maximum count of {what}"),
        true,
    )?;
    if count.is_some() && (min_count.is_some() || max_count.is_some()) {
        return Err(format!(
            "{what} carries a count beside a minimum or maximum count"
        ));
    }
    for (value, member) in [
        (count.as_ref().map(|(_, value)| *value), "count"),
        (min_count.as_ref().map(|(_, value)| *value), "minimum count"),
        (max_count.as_ref().map(|(_, value)| *value), "maximum count"),
    ] {
        if let Some(value) = value
            && value < 0
        {
            return Err(format!(
                "{what} carries a {member} of {value}, and counts are not negative"
            ));
        }
    }
    if let (Some((_, minimum)), Some((_, maximum))) = (&min_count, &max_count)
        && minimum > maximum
    {
        return Err(format!(
            "{what} carries a minimum count of {minimum} above its maximum count of {maximum}"
        ));
    }
    Ok(Target {
        node,
        label,
        count,
        min_count,
        max_count,
    })
}

/// Extract the model's extensions: its data source tables, its
/// data source mapping sets and its custom span.
fn extract_model_extensions(
    entries: &[(String, Node)],
    syntax: Syntax,
) -> Result<ModelExtensions, String> {
    check_closed(
        entries,
        &["data_source_tables", "data_source_mappings", "custom"],
        "the model's extensions",
    )?;
    let mut tables = Vec::new();
    for (key, item) in member_map(
        entries,
        "data_source_tables",
        syntax,
        "the data source tables",
    )? {
        check_name(key, "table id")?;
        tables.push(extract_table(key, item, syntax)?);
    }
    let mut mapping_sets = Vec::new();
    for (key, node) in member_map(
        entries,
        "data_source_mappings",
        syntax,
        "the data source mappings",
    )? {
        check_name(key, "mapping set")?;
        let what = format!("mapping set {key}");
        let Some(items) = node.as_list() else {
            return Err(format!("{what} is not a list"));
        };
        let mut mappings = Vec::new();
        for item in items {
            mappings.push(extract_mapping(item, syntax)?);
        }
        mapping_sets.push((key.to_string(), mappings));
    }
    let custom = custom_span(entries, syntax, "the model's extensions")?;
    Ok(ModelExtensions {
        tables,
        mapping_sets,
        custom,
    })
}

/// Extract one data source table.
fn extract_table(id: &str, node: &Node, syntax: Syntax) -> Result<Table, String> {
    let what = format!("table {id}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &[
            "source",
            "columns",
            "primary_keys",
            "foreign_keys",
            "custom",
        ],
        &what,
    )?;
    let source = req_text(entries, "source", syntax, &what)?;
    check_name(&source, "table source")?;
    let mut columns = Vec::new();
    if let Some(found) = child(entries, "columns") {
        let Some(items) = found.as_list() else {
            return Err(format!("the columns of {what} are not a list"));
        };
        for item in items {
            columns.push(extract_column(item, syntax, &what)?);
        }
    }
    let primary_keys = opt_text_list(
        entries,
        "primary_keys",
        syntax,
        &format!("the primary keys of {what}"),
        false,
    )?
    .unwrap_or_default();
    check_names(&primary_keys, "column name")?;
    let mut foreign_keys = Vec::new();
    for (key, item) in member_map(
        entries,
        "foreign_keys",
        syntax,
        &format!("the foreign keys of {what}"),
    )? {
        check_name(key, "foreign key id")?;
        foreign_keys.push(extract_foreign_key(key, item, syntax)?);
    }
    let custom = custom_span(entries, syntax, &what)?;
    Ok(Table {
        id: id.to_string(),
        source,
        columns,
        primary_keys,
        foreign_keys,
        custom,
    })
}

/// Extract one table column.
fn extract_column(node: &Node, syntax: Syntax, owner: &str) -> Result<Column, String> {
    let what = format!("a column of {owner}");
    let entries = entries_of(node, &what)?;
    check_closed(
        entries,
        &[
            "name",
            "type",
            "size",
            "suggested",
            "supported",
            "nullable",
            "dimension",
            "custom",
        ],
        &what,
    )?;
    let name = opt_text(
        entries,
        "name",
        syntax,
        &format!("the name of {what}"),
        false,
    )?;
    if let Some(name) = &name {
        check_name(name, "column name")?;
    }
    let column_type = opt_text(
        entries,
        "type",
        syntax,
        &format!("the type of {what}"),
        false,
    )?;
    let size = opt_integer(
        entries,
        "size",
        syntax,
        &format!("the size of {what}"),
        false,
    )?;
    let suggested = opt_text(
        entries,
        "suggested",
        syntax,
        &format!("the suggested type of {what}"),
        false,
    )?;
    if let Some(kind) = &suggested
        && !NEO4J_TYPES.contains(&kind.as_str())
    {
        return Err(format!(
            "{what} carries the suggested type {kind}, which is not a Neo4j type the format defines"
        ));
    }
    let supported = opt_text_list(
        entries,
        "supported",
        syntax,
        &format!("the supported types of {what}"),
        false,
    )?;
    if let Some(kinds) = &supported {
        for kind in kinds {
            if !NEO4J_TYPES.contains(&kind.as_str()) {
                return Err(format!(
                    "{what} carries the supported type {kind}, which is not a Neo4j type the format defines"
                ));
            }
        }
        check_no_repeat(kinds, &format!("the supported types of {what}"))?;
    }
    let nullable = opt_bool(
        entries,
        "nullable",
        syntax,
        &format!("the nullable flag of {what}"),
        false,
    )?;
    let dimension = opt_integer_token(
        entries,
        "dimension",
        syntax,
        &format!("the dimension of {what}"),
        true,
    )?;
    let custom = custom_span(entries, syntax, &what)?;
    Ok(Column {
        name,
        kind: column_type,
        size,
        suggested,
        supported,
        nullable,
        dimension,
        custom,
    })
}

/// Extract one foreign key. The key's own columns and the
/// reference's columns are carried unchecked, as the format's
/// rules name no membership for them; only the referenced table
/// is a reference, checked in the validation pass.
fn extract_foreign_key(id: &str, node: &Node, syntax: Syntax) -> Result<ForeignKey, String> {
    let what = format!("foreign key {id}");
    let entries = entries_of(node, &what)?;
    check_closed(entries, &["columns", "references", "custom"], &what)?;
    let columns = req_text_list(
        entries,
        "columns",
        syntax,
        &format!("the columns of {what}"),
    )?;
    check_names(&columns, "column name")?;
    let reference = req_map(entries, "references", syntax, &what)?;
    check_closed(
        reference,
        &["table", "columns", "custom"],
        &format!("the references of {what}"),
    )?;
    let references_table = req_text(
        reference,
        "table",
        syntax,
        &format!("the references of {what}"),
    )?;
    check_name(&references_table, "table id")?;
    let references_columns = opt_text_list(
        reference,
        "columns",
        syntax,
        &format!("the reference columns of {what}"),
        false,
    )?
    .unwrap_or_default();
    check_names(&references_columns, "column name")?;
    let references_custom = custom_span(reference, syntax, &format!("the references of {what}"))?;
    let custom = custom_span(entries, syntax, &what)?;
    Ok(ForeignKey {
        id: id.to_string(),
        columns,
        references_table,
        references_columns,
        references_custom,
        custom,
    })
}

/// Extract the property mappings of a mapping member: a map of
/// property id to an object whose one member names the column.
fn extract_property_mappings(
    entries: &[(String, Node)],
    required: bool,
    syntax: Syntax,
    what: &str,
) -> Result<Vec<(String, String)>, String> {
    let found = if required {
        Some(req_map(entries, "properties", syntax, what)?)
    } else {
        opt_map(entries, "properties", syntax, what, false)?
    };
    let Some(found) = found else {
        return Ok(Vec::new());
    };
    let mut mappings = Vec::new();
    for (key, item) in found {
        check_name(key, "property id")?;
        let item_what = format!("the property mapping for {key} in {what}");
        let item_entries = entries_of(item, &item_what)?;
        check_closed(item_entries, &["column"], &item_what)?;
        let column = req_text(item_entries, "column", syntax, &item_what)?;
        check_name(&column, "column name")?;
        mappings.push((key.clone(), column));
    }
    Ok(mappings)
}

/// Extract one mapping target, a relationship mapping's end.
fn extract_target_mapping(
    entries: &[(String, Node)],
    syntax: Syntax,
    what: &str,
) -> Result<TargetMapping, String> {
    check_closed(entries, &["label", "properties"], what)?;
    let label = opt_text(
        entries,
        "label",
        syntax,
        &format!("the label of {what}"),
        false,
    )?;
    if let Some(label) = &label {
        check_name(label, "label")?;
    }
    let properties = extract_property_mappings(entries, false, syntax, what)?;
    Ok(TargetMapping { label, properties })
}

/// Extract one data source mapping, of whichever kind its type
/// member names; each kind is closed to its own members, so a
/// query mapping carrying a mode refuses as an undefined member.
fn extract_mapping(node: &Node, syntax: Syntax) -> Result<Mapping, String> {
    let entries = entries_of(node, "a data source mapping")?;
    let kind_text = req_text(entries, "type", syntax, "a data source mapping")?;
    let kind = match kind_text.as_str() {
        "NODE" => MappingKind::Node,
        "QUERY" => MappingKind::Query,
        "RELATIONSHIP" => MappingKind::Relationship,
        _ => {
            return Err(format!(
                "a data source mapping carries the type {kind_text}, which is not a mapping kind the format defines"
            ));
        }
    };
    let what = format!("a {} mapping", kind.token());
    check_mapping_closed(entries, kind, &what)?;
    let parts = extract_mapping_parts(entries, kind, syntax, &what)?;
    let table = req_text(entries, "table", syntax, &what)?;
    check_name(&table, "table id")?;
    let mode = opt_text(
        entries,
        "mode",
        syntax,
        &format!("the mode of {what}"),
        false,
    )?;
    if let Some(mode) = &mode
        && !MAPPING_MODES.contains(&mode.as_str())
    {
        return Err(format!(
            "{what} carries the mode {mode}, which the format does not define"
        ));
    }
    let match_label = opt_text(
        entries,
        "match_label",
        syntax,
        &format!("the match label of {what}"),
        true,
    )?;
    if let Some(match_label) = &match_label {
        check_name(match_label, "label")?;
    }
    let key = opt_text_list(entries, "key", syntax, &format!("the key of {what}"), false)?
        .unwrap_or_default();
    check_no_repeat(&key, &format!("the key of {what}"))?;
    check_names(&key, "property id")?;
    let depends_on = opt_text(
        entries,
        "depends_on",
        syntax,
        &format!("the depends_on of {what}"),
        false,
    )?;
    let mapping_id = opt_text(entries, "id", syntax, &format!("the id of {what}"), false)?;
    Ok(Mapping {
        kind,
        node: parts.node,
        relationship: parts.relationship,
        table,
        query: parts.query,
        from_node: parts.from_node,
        to_node: parts.to_node,
        properties: parts.properties,
        mode,
        match_label,
        key,
        depends_on,
        own_id: mapping_id,
    })
}

/// Check one mapping's closedness against its own kind's member
/// set, so a member of another kind refuses as undefined here.
fn check_mapping_closed(
    entries: &[(String, Node)],
    kind: MappingKind,
    what: &str,
) -> Result<(), String> {
    match kind {
        MappingKind::Node => check_closed(
            entries,
            &[
                "type",
                "node",
                "table",
                "properties",
                "mode",
                "match_label",
                "key",
                "depends_on",
                "id",
            ],
            what,
        ),
        MappingKind::Query => check_closed(
            entries,
            &["type", "table", "query", "depends_on", "id"],
            what,
        ),
        MappingKind::Relationship => check_closed(
            entries,
            &[
                "type",
                "relationship",
                "table",
                "from_node",
                "to_node",
                "match_label",
                "properties",
                "mode",
                "key",
                "depends_on",
                "id",
            ],
            what,
        ),
    }
}

/// The kind-specific members of a mapping, gathered by
/// `extract_mapping_parts` so the shared reads stand together.
struct MappingParts {
    /// The mapped node, on a node mapping.
    node: Option<String>,
    /// The mapped relationship, on a relationship mapping.
    relationship: Option<String>,
    /// The mapping's query, on a query mapping.
    query: Option<String>,
    /// The from node target, on a relationship mapping.
    from_node: Option<TargetMapping>,
    /// The to node target, on a relationship mapping.
    to_node: Option<TargetMapping>,
    /// The mapping's property mappings.
    properties: Vec<(String, String)>,
}

/// Read the kind-specific members of one mapping: what it maps,
/// its ends for a relationship mapping, and its property
/// mappings.
fn extract_mapping_parts(
    entries: &[(String, Node)],
    kind: MappingKind,
    syntax: Syntax,
    what: &str,
) -> Result<MappingParts, String> {
    let node = match kind {
        MappingKind::Node => {
            let value = req_text(entries, "node", syntax, what)?;
            check_name(&value, "node id")?;
            Some(value)
        }
        _ => None,
    };
    let relationship = match kind {
        MappingKind::Relationship => {
            let value = req_text(entries, "relationship", syntax, what)?;
            check_name(&value, "relationship id")?;
            Some(value)
        }
        _ => None,
    };
    let query = match kind {
        MappingKind::Query => Some(req_text(entries, "query", syntax, what)?),
        _ => None,
    };
    let (from_node, to_node) = match kind {
        MappingKind::Relationship => {
            let from = req_map(entries, "from_node", syntax, what)?;
            let from = extract_target_mapping(from, syntax, &format!("the from node of {what}"))?;
            let to = req_map(entries, "to_node", syntax, what)?;
            let to = extract_target_mapping(to, syntax, &format!("the to node of {what}"))?;
            (Some(from), Some(to))
        }
        _ => (None, None),
    };
    let properties = match kind {
        MappingKind::Node => extract_property_mappings(entries, true, syntax, what)?,
        MappingKind::Relationship => extract_property_mappings(entries, false, syntax, what)?,
        MappingKind::Query => Vec::new(),
    };
    Ok(MappingParts {
        node,
        relationship,
        query,
        from_node,
        to_node,
        properties,
    })
}

/// Validate the extracted model against the rules that speak
/// across constructs: the six reference rules of the rules page
/// and the reference discipline of the data source mappings and
/// foreign keys.
fn validate_model(model: &Model) -> Result<(), String> {
    let node_ids: Vec<&str> = model.nodes.iter().map(|node| node.id.as_str()).collect();
    let table_ids: Vec<&str> = model
        .extensions
        .as_ref()
        .map_or_else(Vec::new, |extensions| {
            extensions
                .tables
                .iter()
                .map(|table| table.id.as_str())
                .collect()
        });
    for node in &model.nodes {
        let property_ids: Vec<&str> = node
            .properties
            .iter()
            .map(|property| property.id.as_str())
            .collect();
        validate_property_references(
            &node
                .constraints
                .iter()
                .map(|constraint| (constraint.id.as_str(), constraint.properties.as_slice()))
                .collect::<Vec<_>>(),
            &property_ids,
            &format!("node {}", node.id),
            "constraint",
        )?;
        validate_property_references(
            &node
                .indexes
                .iter()
                .map(|index| (index.id.as_str(), index.properties.as_slice()))
                .collect::<Vec<_>>(),
            &property_ids,
            &format!("node {}", node.id),
            "index",
        )?;
    }
    for relationship in &model.relationships {
        for (end, side) in [(&relationship.from, "from"), (&relationship.to, "to")] {
            if let Some(named) = &end.node
                && !node_ids.contains(&named.as_str())
            {
                return Err(format!(
                    "relationship {} names the node {named} in its {side} end, which the document does not declare",
                    relationship.id
                ));
            }
        }
        let property_ids: Vec<&str> = relationship
            .properties
            .iter()
            .map(|property| property.id.as_str())
            .collect();
        validate_property_references(
            &relationship
                .constraints
                .iter()
                .map(|constraint| (constraint.id.as_str(), constraint.properties.as_slice()))
                .collect::<Vec<_>>(),
            &property_ids,
            &format!("relationship {}", relationship.id),
            "constraint",
        )?;
        validate_property_references(
            &relationship
                .indexes
                .iter()
                .map(|index| (index.id.as_str(), index.properties.as_slice()))
                .collect::<Vec<_>>(),
            &property_ids,
            &format!("relationship {}", relationship.id),
            "index",
        )?;
    }
    if let Some(extensions) = &model.extensions {
        validate_extensions(model, extensions, &node_ids, &table_ids)?;
    }
    Ok(())
}

/// Check the constraints or the indexes of one node or
/// relationship against its property ids, the rules page's
/// second to fifth rules: every property a constraint or an
/// index names is one the owner declares. The pairs carry each
/// construct's id beside its properties, and `noun` names the
/// construct in the refusal, so the two rules share one body
/// and cannot drift apart.
fn validate_property_references(
    references: &[(&str, &[String])],
    property_ids: &[&str],
    owner: &str,
    noun: &str,
) -> Result<(), String> {
    for (id, properties) in references {
        for property in *properties {
            if !property_ids.contains(&property.as_str()) {
                return Err(format!(
                    "the {noun} {id} of {owner} names the property {property}, which {owner} does not declare"
                ));
            }
        }
    }
    Ok(())
}

/// Check the model extensions' references: every foreign key's
/// referenced table declared, and every mapping's node,
/// relationship and table declared, with a relationship
/// mapping's key naming properties of the mapped relationship.
fn validate_extensions(
    model: &Model,
    extensions: &ModelExtensions,
    node_ids: &[&str],
    table_ids: &[&str],
) -> Result<(), String> {
    for table in &extensions.tables {
        for foreign_key in &table.foreign_keys {
            if !table_ids.contains(&foreign_key.references_table.as_str()) {
                return Err(format!(
                    "the foreign key {} of table {} names the table {} in its references, which the document does not declare",
                    foreign_key.id, table.id, foreign_key.references_table
                ));
            }
        }
    }
    for (_, mappings) in &extensions.mapping_sets {
        for mapping in mappings {
            validate_mapping(model, mapping, node_ids, table_ids)?;
        }
    }
    Ok(())
}

/// Check one mapping's references against the declared nodes,
/// relationships and tables.
fn validate_mapping(
    model: &Model,
    mapping: &Mapping,
    node_ids: &[&str],
    table_ids: &[&str],
) -> Result<(), String> {
    if let Some(node) = &mapping.node
        && !node_ids.contains(&node.as_str())
    {
        return Err(format!(
            "a NODE mapping names the node {node}, which the document does not declare"
        ));
    }
    if !table_ids.contains(&mapping.table.as_str()) {
        return Err(format!(
            "a {} mapping names the table {}, which the document does not declare",
            mapping.kind.token(),
            mapping.table
        ));
    }
    if let Some(relationship) = &mapping.relationship {
        let Some(found) = model
            .relationships
            .iter()
            .find(|standing| standing.id == *relationship)
        else {
            return Err(format!(
                "a RELATIONSHIP mapping names the relationship {relationship}, which the document does not declare"
            ));
        };
        let property_ids: Vec<&str> = found
            .properties
            .iter()
            .map(|property| property.id.as_str())
            .collect();
        for key in &mapping.key {
            if !property_ids.contains(&key.as_str()) {
                return Err(format!(
                    "the key of the mapping for relationship {relationship} names the property {key}, which the relationship does not declare"
                ));
            }
        }
    }
    Ok(())
}

// ----------------------------------------------------------------
// Rendering.
//
// The concept renders the model in the OSI concept's shape: a
// head naming the model by id with its declared schema and its
// own revision, then the nodes, the relationships and the
// extensions, each construct's members in a fixed authored
// order. Shorthand and expanded forms render as they stand and
// are never normalized into one another. Defined extension
// members render structurally; a custom member renders verbatim
// by its exact source span inside the blockquoted fence. Every
// document string passes through the neutralization helpers, so
// document text can never forge bundle grammar.
// ----------------------------------------------------------------

/// Render a model's full concept file text.
fn render_concept(write: &ModelWrite<'_>, preserved: &[String]) -> String {
    let frontmatter = render_frontmatter(
        write.model,
        write.stored_rel,
        write.names_lockfile.then_some(write.lock_rel),
        write.origin,
        write.at,
        preserved,
    );
    format!(
        "{frontmatter}{}",
        body_in_file(write.model, write.stored_rel)
    )
}

/// Render a model's concept frontmatter, with the marker triple
/// and any preserved blocks a re-import carries.
fn render_frontmatter(
    model: &Model,
    stored_rel: &str,
    lock_rel: Option<&str>,
    origin: &str,
    at: &str,
    preserved: &[String],
) -> String {
    use std::fmt::Write as _;
    let title = model.name.as_deref().unwrap_or(&model.id);
    let description = model.description.clone().unwrap_or_else(|| {
        format!(
            "Ontology model {}, an OGS import under declared schema {}",
            model.id, model.schema
        )
    });
    let mut out = format!(
        "---\ntype: Curated Memory\ntitle: {}\ndescription: {}\ngenerated: {{ by: \"process:{PROFILE_NAME}\", at: \"{}\" }}\nsources:\n  - id: ogs-document\n    resource: {}\n    title: Ontology document imported into this concept\n",
        render_scalar(title),
        render_scalar(&description),
        escape_quoted(at),
        render_scalar(stored_rel),
    );
    if let Some(lock_rel) = lock_rel {
        let _ = writeln!(
            out,
            "  - id: lockfile\n    resource: {}\n    title: Fetch lockfile recorded as provenance",
            render_scalar(lock_rel),
        );
    }
    let _ = writeln!(
        out,
        "x-looseleaf-ogs-schema: {}\nx-looseleaf-ogs-model: {}\nx-looseleaf-ogs-source: {}",
        render_scalar(&model.schema),
        render_scalar(&model.id),
        render_scalar(origin),
    );
    if let Some(lock_rel) = lock_rel {
        let _ = writeln!(out, "x-looseleaf-ogs-lockfile: {}", render_scalar(lock_rel));
    }
    for block in preserved {
        out.push_str(block);
        out.push('\n');
    }
    out.push_str("---\n");
    out
}

/// The body of a model's concept as it stands in the file, the
/// leading blank line and the rendered body.
fn body_in_file(model: &Model, stored_rel: &str) -> String {
    format!("\n{}", render_body(model, stored_rel))
}

/// Render a model's concept body.
fn render_body(model: &Model, stored_rel: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("# Imported ontology model".to_string());
    lines.push(String::new());
    lines.push(format!("- Model: `{}`", model.id));
    push_labelled(&mut lines, "- Declared schema:", &model.schema);
    push_labelled(&mut lines, "- Document version:", &model.version);
    lines.push(format!("- Stored document: `{stored_rel}`"));
    if let Some(description) = &model.description {
        lines.push(String::new());
        push_text(&mut lines, description);
    }
    if !model.nodes.is_empty() {
        lines.push(String::new());
        lines.push("## Nodes".to_string());
        for node in &model.nodes {
            render_node(&mut lines, node);
        }
    }
    if !model.relationships.is_empty() {
        lines.push(String::new());
        lines.push("## Relationships".to_string());
        for relationship in &model.relationships {
            render_relationship(&mut lines, relationship);
        }
    }
    if let Some(extensions) = &model.extensions
        && (!extensions.tables.is_empty()
            || !extensions.mapping_sets.is_empty()
            || extensions.custom.is_some())
    {
        lines.push(String::new());
        lines.push("## Extensions".to_string());
        render_model_extensions(&mut lines, extensions);
    }
    lines.push(String::new());
    lines.join("\n")
}

/// Render one node.
fn render_node(lines: &mut Vec<String>, node: &NodeDef) {
    lines.push("### Node".to_string());
    lines.push(format!("- Id: `{}`", node.id));
    if let Some(label) = &node.label {
        lines.push(format!("- Label: `{label}`"));
    }
    if let Some(labels) = &node.labels {
        render_labels(lines, labels);
    }
    render_meaning(
        lines,
        node.description.as_deref(),
        &node.aliases,
        node.reference.as_deref(),
    );
    if !node.properties.is_empty() {
        lines.push("#### Properties".to_string());
        for property in &node.properties {
            render_property(lines, property);
        }
    }
    if !node.constraints.is_empty() {
        lines.push("#### Constraints".to_string());
        for constraint in &node.constraints {
            render_constraint(lines, constraint);
        }
    }
    if !node.indexes.is_empty() || node.display.is_some() || node.extensions_custom.is_some() {
        lines.push("#### Extensions".to_string());
        for index in &node.indexes {
            render_index(lines, index);
        }
        if let Some(display) = &node.display {
            render_display(lines, display);
        }
        if let Some(span) = &node.extensions_custom {
            render_custom(lines, span);
        }
    }
}

/// Render the meaning fields a node, a relationship and a
/// property share: the description, the aliases and the
/// reference, each when it stands.
fn render_meaning(
    lines: &mut Vec<String>,
    description: Option<&str>,
    aliases: &[String],
    reference: Option<&str>,
) {
    if let Some(description) = description {
        push_labelled(lines, "- Description:", description);
    }
    if !aliases.is_empty() {
        lines.push(format!("- Aliases: {}", backticked(aliases)));
    }
    if let Some(reference) = reference {
        push_labelled(lines, "- Reference:", reference);
    }
}

/// Render one expanded labels object as it stands.
fn render_labels(lines: &mut Vec<String>, labels: &Labels) {
    lines.push("- Labels:".to_string());
    if let Some(identifier) = &labels.identifier {
        lines.push(format!("  - Identifier: `{identifier}`"));
    }
    if !labels.implied.is_empty() {
        lines.push(format!("  - Implied: {}", backticked(&labels.implied)));
    }
    if !labels.optional.is_empty() {
        lines.push(format!("  - Optional: {}", backticked(&labels.optional)));
    }
    if let Some(span) = &labels.custom {
        lines.push("  - Custom data:".to_string());
        push_fence(lines, span);
    }
}

/// Render one property of a node or a relationship.
fn render_property(lines: &mut Vec<String>, property: &Property) {
    lines.push("##### Property".to_string());
    lines.push(format!("- Id: `{}`", property.id));
    if let Some(kind) = &property.kind {
        lines.push(format!("- Type: {kind}"));
    }
    if let Some((token, _)) = &property.dimension {
        lines.push(format!("- Dimension: {token}"));
    }
    if let Some(flag) = property.must_exist {
        lines.push(format!("- Must exist: {flag}"));
    }
    if let Some(flag) = property.unique {
        lines.push(format!("- Unique: {flag}"));
    }
    if let Some(flag) = property.key {
        lines.push(format!("- Key: {flag}"));
    }
    if let Some(name) = &property.name {
        lines.push(format!("- Name: `{name}`"));
    }
    render_meaning(
        lines,
        property.description.as_deref(),
        &property.aliases,
        property.reference.as_deref(),
    );
    if let Some(pattern) = &property.pattern {
        push_code(lines, "- Pattern:", pattern);
    }
    if let Some(one_of) = &property.one_of
        && !one_of.is_empty()
    {
        lines.push(format!("- One of: {}", backticked(one_of)));
    }
    if let Some(span) = &property.custom {
        render_custom(lines, span);
    }
}

/// Render one constraint of a node or a relationship.
fn render_constraint(lines: &mut Vec<String>, constraint: &Constraint) {
    lines.push("##### Constraint".to_string());
    lines.push(format!("- Id: `{}`", constraint.id));
    lines.push(format!("- Type: {}", constraint.kind));
    if !constraint.properties.is_empty() {
        lines.push(format!(
            "- Properties: {}",
            backticked(&constraint.properties)
        ));
    }
    if let Some(name) = &constraint.name {
        lines.push(format!("- Name: `{name}`"));
    }
    if let Some(span) = &constraint.custom {
        render_custom(lines, span);
    }
}

/// Render one index of a node or a relationship, its options
/// structurally by member.
fn render_index(lines: &mut Vec<String>, index: &Index) {
    lines.push("##### Index".to_string());
    lines.push(format!("- Id: `{}`", index.id));
    lines.push(format!("- Type: {}", index.kind));
    if let Some(labels) = &index.labels
        && !labels.is_empty()
    {
        lines.push(format!("- Labels: {}", backticked(labels)));
    }
    if !index.properties.is_empty() {
        lines.push(format!("- Properties: {}", backticked(&index.properties)));
    }
    if let Some(options) = &index.options {
        lines.push("- Options:".to_string());
        lines.push(format!("  - Type: {}", options.options_type));
        for (key, value) in &options.entries {
            match value {
                OptValue::Text(text) => {
                    push_labelled(lines, &format!("  - `{key}`:"), text);
                }
                OptValue::Integer(value) => {
                    lines.push(format!("  - `{key}`: {value}"));
                }
                OptValue::Bool(value) => {
                    lines.push(format!("  - `{key}`: {value}"));
                }
                OptValue::Number(token) => {
                    lines.push(format!("  - `{key}`: {token}"));
                }
                OptValue::Numbers(tokens) => {
                    lines.push(format!("  - `{key}`: {}", tokens.join(", ")));
                }
            }
        }
    }
    if let Some(name) = &index.name {
        lines.push(format!("- Name: `{name}`"));
    }
    if let Some(span) = &index.custom {
        render_custom(lines, span);
    }
}

/// Render one node display object.
fn render_display(lines: &mut Vec<String>, display: &Display) {
    lines.push("##### Display".to_string());
    lines.push(format!("- X: {}", display.x));
    lines.push(format!("- Y: {}", display.y));
    if let Some(colour) = &display.colour {
        push_labelled(lines, "- Colour:", colour);
    }
    if let Some(span) = &display.custom {
        render_custom(lines, span);
    }
}

/// Render a custom member verbatim by its source span, under
/// the blockquoted fence discipline.
fn render_custom(lines: &mut Vec<String>, span: &str) {
    lines.push("- Custom data:".to_string());
    push_fence(lines, span);
}

/// Render one relationship.
fn render_relationship(lines: &mut Vec<String>, relationship: &RelationshipDef) {
    lines.push("### Relationship".to_string());
    lines.push(format!("- Id: `{}`", relationship.id));
    lines.push(format!("- Type: `{}`", relationship.relationship_type));
    render_meaning(
        lines,
        relationship.description.as_deref(),
        &relationship.aliases,
        relationship.reference.as_deref(),
    );
    render_target(lines, "- From:", &relationship.from);
    render_target(lines, "- To:", &relationship.to);
    if !relationship.properties.is_empty() {
        lines.push("#### Properties".to_string());
        for property in &relationship.properties {
            render_property(lines, property);
        }
    }
    if !relationship.constraints.is_empty() {
        lines.push("#### Constraints".to_string());
        for constraint in &relationship.constraints {
            render_constraint(lines, constraint);
        }
    }
    if !relationship.indexes.is_empty() || relationship.extensions_custom.is_some() {
        lines.push("#### Extensions".to_string());
        for index in &relationship.indexes {
            render_index(lines, index);
        }
        if let Some(span) = &relationship.extensions_custom {
            render_custom(lines, span);
        }
    }
}

/// Render one relationship end: the node and label it names and
/// the cardinality it carries, each when it stands.
fn render_target(lines: &mut Vec<String>, label: &str, target: &Target) {
    lines.push(label.to_string());
    let mut any = false;
    if let Some(node) = &target.node {
        lines.push(format!("  - Node: `{node}`"));
        any = true;
    }
    if let Some(label) = &target.label {
        lines.push(format!("  - Label: `{label}`"));
        any = true;
    }
    if let Some((token, _)) = &target.count {
        lines.push(format!("  - Count: {token}"));
        any = true;
    }
    if let Some((token, _)) = &target.min_count {
        lines.push(format!("  - Min count: {token}"));
        any = true;
    }
    if let Some((token, _)) = &target.max_count {
        lines.push(format!("  - Max count: {token}"));
        any = true;
    }
    if !any {
        lines.push("  - Neither a node nor a label named, and no cardinality set".to_string());
    }
}

/// Render the model's extensions: its data source tables, its
/// mapping sets and its custom span.
fn render_model_extensions(lines: &mut Vec<String>, extensions: &ModelExtensions) {
    for table in &extensions.tables {
        render_table(lines, table);
    }
    if !extensions.mapping_sets.is_empty() {
        lines.push("### Data source mappings".to_string());
        for (set, mappings) in &extensions.mapping_sets {
            lines.push("#### Mapping set".to_string());
            lines.push(format!("- Set: `{set}`"));
            for mapping in mappings {
                render_mapping(lines, mapping);
            }
        }
    }
    if let Some(span) = &extensions.custom {
        render_custom(lines, span);
    }
}

/// Render one data source table.
fn render_table(lines: &mut Vec<String>, table: &Table) {
    lines.push("### Data source table".to_string());
    lines.push(format!("- Id: `{}`", table.id));
    lines.push(format!("- Source: `{}`", table.source));
    if !table.columns.is_empty() {
        lines.push("#### Columns".to_string());
        for column in &table.columns {
            render_column(lines, column);
        }
    }
    if !table.primary_keys.is_empty() {
        lines.push(format!(
            "- Primary keys: {}",
            backticked(&table.primary_keys)
        ));
    }
    if !table.foreign_keys.is_empty() {
        lines.push("#### Foreign keys".to_string());
        for foreign_key in &table.foreign_keys {
            render_foreign_key(lines, foreign_key);
        }
    }
    if let Some(span) = &table.custom {
        render_custom(lines, span);
    }
}

/// Render one table column.
fn render_column(lines: &mut Vec<String>, column: &Column) {
    lines.push("##### Column".to_string());
    if let Some(name) = &column.name {
        lines.push(format!("- Name: `{name}`"));
    }
    if let Some(kind) = &column.kind {
        push_labelled(lines, "- Type:", kind);
    }
    if let Some(size) = column.size {
        lines.push(format!("- Size: {size}"));
    }
    if let Some(suggested) = &column.suggested {
        lines.push(format!("- Suggested: {suggested}"));
    }
    if let Some(supported) = &column.supported
        && !supported.is_empty()
    {
        lines.push(format!("- Supported: {}", backticked(supported)));
    }
    if let Some(nullable) = column.nullable {
        lines.push(format!("- Nullable: {nullable}"));
    }
    if let Some((token, _)) = &column.dimension {
        lines.push(format!("- Dimension: {token}"));
    }
    if let Some(span) = &column.custom {
        render_custom(lines, span);
    }
}

/// Render one foreign key, its columns on both sides carried as
/// they stand.
fn render_foreign_key(lines: &mut Vec<String>, foreign_key: &ForeignKey) {
    lines.push("##### Foreign key".to_string());
    lines.push(format!("- Id: `{}`", foreign_key.id));
    if !foreign_key.columns.is_empty() {
        lines.push(format!("- Columns: {}", backticked(&foreign_key.columns)));
    }
    lines.push(format!(
        "- References table: `{}`",
        foreign_key.references_table
    ));
    if !foreign_key.references_columns.is_empty() {
        lines.push(format!(
            "- References columns: {}",
            backticked(&foreign_key.references_columns)
        ));
    }
    if let Some(span) = &foreign_key.references_custom {
        render_custom(lines, span);
    }
    if let Some(span) = &foreign_key.custom {
        render_custom(lines, span);
    }
}

/// Render one data source mapping, of whichever kind it stands
/// in, with the members its kind carries.
fn render_mapping(lines: &mut Vec<String>, mapping: &Mapping) {
    lines.push("##### Mapping".to_string());
    lines.push(format!("- Kind: {}", mapping.kind.token()));
    if let Some(node) = &mapping.node {
        lines.push(format!("- Node: `{node}`"));
    }
    if let Some(relationship) = &mapping.relationship {
        lines.push(format!("- Relationship: `{relationship}`"));
    }
    lines.push(format!("- Table: `{}`", mapping.table));
    if let Some(query) = &mapping.query {
        push_code(lines, "- Query:", query);
    }
    if let Some(target) = &mapping.from_node {
        render_target_mapping(lines, "- From node:", target);
    }
    if let Some(target) = &mapping.to_node {
        render_target_mapping(lines, "- To node:", target);
    }
    if let Some(match_label) = &mapping.match_label {
        lines.push(format!("- Match label: `{match_label}`"));
    }
    if !mapping.properties.is_empty() {
        lines.push("- Properties:".to_string());
        for (property, column) in &mapping.properties {
            lines.push(format!("  - `{property}`: column `{column}`"));
        }
    }
    if let Some(mode) = &mapping.mode {
        lines.push(format!("- Mode: {mode}"));
    }
    if !mapping.key.is_empty() {
        lines.push(format!("- Key: {}", backticked(&mapping.key)));
    }
    if let Some(depends_on) = &mapping.depends_on {
        push_labelled(lines, "- Depends on:", depends_on);
    }
    if let Some(mapping_id) = &mapping.own_id {
        push_labelled(lines, "- Id:", mapping_id);
    }
}

/// Render one mapping target, a relationship mapping's end.
fn render_target_mapping(lines: &mut Vec<String>, label: &str, target: &TargetMapping) {
    lines.push(label.to_string());
    let mut any = false;
    if let Some(label) = &target.label {
        lines.push(format!("  - Label: `{label}`"));
        any = true;
    }
    for (property, column) in &target.properties {
        lines.push(format!("  - `{property}`: column `{column}`"));
        any = true;
    }
    if !any {
        lines.push("  - Neither a label nor property mappings named".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_reader_carries_spans_and_scalar_kinds() {
        let root = parse_json("{\"a\": \"x\\ny\", \"b\": 42, \"c\": true, \"d\": null}")
            .expect("a small document parses");
        let entries = root.as_map().expect("the root is an object");
        let a = child(entries, "a").expect("a stands");
        assert_eq!(a.as_scalar(), Some("x\ny"));
        assert_eq!(a.span, "\"x\\ny\"");
        assert_eq!(
            scalar_kind(a, Syntax::Json, "a"),
            Ok(ScalarKind::Text("x\ny"))
        );
        let b = child(entries, "b").expect("b stands");
        assert_eq!(b.span, "42");
        assert_eq!(
            scalar_kind(b, Syntax::Json, "b"),
            Ok(ScalarKind::Token("42"))
        );
        let c = child(entries, "c").expect("c stands");
        assert_eq!(
            scalar_kind(c, Syntax::Json, "c"),
            Ok(ScalarKind::Token("true"))
        );
        let d = child(entries, "d").expect("d stands");
        assert_eq!(scalar_kind(d, Syntax::Json, "d"), Ok(ScalarKind::Null));
    }

    #[test]
    fn json_reader_spans_are_exact_source_substrings() {
        let root = parse_json(" { \"list\": [1,  2.5] , \"obj\": {\"k\": []} } ")
            .expect("a nested document parses");
        assert_eq!(root.span, "{ \"list\": [1,  2.5] , \"obj\": {\"k\": []} }");
        let entries = root.as_map().expect("the root is an object");
        let list = child(entries, "list").expect("list stands");
        assert_eq!(list.span, "[1,  2.5]");
        let obj = child(entries, "obj").expect("obj stands");
        assert_eq!(obj.span, "{\"k\": []}");
    }

    #[test]
    fn json_reader_decodes_escapes_and_surrogate_pairs() {
        let root = parse_json("{\"a\": \"\\u0041\\uD83D\\uDE00\"}").expect("escapes parse");
        let entries = root.as_map().expect("the root is an object");
        let a = child(entries, "a").expect("a stands");
        assert_eq!(a.as_scalar(), Some("A\u{1f600}"));
    }

    #[test]
    fn json_reader_refuses_trailing_content() {
        let error = parse_json("{} {}").expect_err("trailing content refuses");
        assert!(error.contains("trailing content"), "unexpected: {error}");
    }

    #[test]
    fn json_reader_refuses_duplicate_keys_after_decoding() {
        let error = parse_json("{\"id\": \"a\", \"\\u0069d\": \"b\"}")
            .expect_err("a duplicate key under another spelling refuses");
        assert!(error.contains("duplicate key id"), "unexpected: {error}");
    }

    #[test]
    fn json_reader_refuses_nesting_past_the_cap() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        let error = parse_json(&deep).expect_err("deep nesting refuses");
        assert!(error.contains("nests past"), "unexpected: {error}");
    }

    #[test]
    fn json_reader_refuses_malformed_tokens_by_name() {
        let cases: [(&str, &str); 6] = [
            ("{\"a\": \"open}", "never closes"),
            ("{\"a\": \"bad \\q\"}", "invalid escape"),
            ("{\"a\": \"\\uD83D lone\"}", "lone surrogate"),
            ("{\"a\": 01}", "malformed number"),
            ("{\"a\": tru}", "malformed token"),
            ("{\"a\" 1}", "no colon"),
        ];
        for (document, phrase) in cases {
            let error = parse_json(document).expect_err("a malformed document refuses");
            assert!(
                error.contains(phrase),
                "expected {phrase:?} in the refusal of {document}, got: {error}"
            );
        }
    }

    #[test]
    fn syntax_determination_reads_the_first_character() {
        assert_eq!(syntax_of("  \n\t {\"a\": 1}"), Syntax::Json);
        assert_eq!(syntax_of("schema: x"), Syntax::Yaml);
        assert_eq!(syntax_of(""), Syntax::Yaml);
        assert_eq!(syntax_of("  \n"), Syntax::Yaml);
    }

    #[test]
    fn number_grammar_accepts_and_refuses_by_form() {
        for token in ["0", "-0", "42", "-12.5", "1e10", "1.5E-3", "0.25"] {
            assert!(is_number_token(token), "{token} is a number token");
        }
        for token in ["", "-", "01", "1.", ".5", "1e", "+1", "0x1", "1_000"] {
            assert!(!is_number_token(token), "{token} is not a number token");
        }
        assert_eq!(parse_integer("-42"), Some(-42));
        assert_eq!(parse_integer("42"), Some(42));
        assert_eq!(parse_integer("4.0"), None);
        assert_eq!(parse_integer("4e2"), None);
    }
}
