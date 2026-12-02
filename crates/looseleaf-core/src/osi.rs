//! Importing OSI semantic models as curated concepts.
//!
//! The Open Semantic Interchange (OSI) specification describes a
//! semantic model, datasets with fields and metrics, relationships
//! between datasets, and vendor extension areas, as a YAML document.
//! This module is the import the programme chose for OSI support, a
//! reader. It parses one document in a bounded YAML subset, checks
//! the structural carriage faithful rendering requires, and writes
//! one curated concept per model into a bundle, with the document's
//! own bytes stored beside the concept as its provenance. It never
//! parses or evaluates an expression, and it authors no claims.
//!
//! Three document shapes are carried, dispatched by shape first. A
//! document whose root carries a `semantic_model` key is read under
//! the wrapped rules of the released shape, version 0.1.1, whose
//! extension area is `custom_extensions` with its data a JSON string
//! and whose expressions are dialect lists. A flat document declares
//! its version. Version 0.3.0.dev0 is the current shape, extension
//! area `nonportable_extensions` with object data and expressions in
//! a sql form or dialects. Version 0.2.0.dev0 is the earlier flat
//! shape, `custom_extensions` with string data, recorded under the
//! version it declares. Any other version, and a flat document
//! declaring 0.1.1, is refused by name.
//!
//! Every document-derived string renders through the neutralization
//! rule in `push_text`, `push_labelled` and `push_code`. A string
//! carrying line breaks renders blockquoted in full, so no document
//! line ever stands at the start of a body line where the claim
//! grammar, the superseded-section grammar or a heading could take
//! hold of it, and extension data renders verbatim, as its exact
//! source span, because a fenced block alone would not stop the
//! claim scanner, which reads fences as ordinary lines, so the
//! fence stands blockquoted with the rest of the quotation.
//!
//! A second document family stands beside the semantic model. A
//! flat document whose root carries an `ontology` key and no
//! `datasets` key is an ontology document, read under the Apache
//! Ossie ontology shape, whose member shape this import pins at
//! the 0.3.0.dev0 schema while accepting the 0.2.0.dev0 label the
//! hub's catalog stands under. Dispatch is on the root member,
//! never the version string: a document carrying both `ontology`
//! and `datasets` stands valid under neither root schema and is
//! refused as its own case, and a mapping document, carrying
//! `concept_mappings` with `ontology_ref` and
//! `semantic_model_ref`, is a third family this import does not
//! carry. An ontology lands as one curated concept under its
//! root name, through the same occupancy, preservation and
//! lockfile discipline as a semantic model, and every import
//! writes the `x-looseleaf-osi-form` marker naming its family,
//! so a standing import of one family is never silently
//! re-imported as the other: a same-name import across the
//! families refuses as a collision, and a standing concept with
//! no form marker stands as a semantic model, every import
//! before the marker being one.

use std::path::Path;

use crate::frontmatter::{Frontmatter, Value, parse_document};
use crate::indexes::frontmatter_span;
use crate::registry::escape_quoted;
use crate::stamps::stamp_parts;
use crate::write::{invalid_input, render_scalar, write_bytes_via_temp, write_via_temp};
use crate::{PROFILE_NAME, SEPARATOR_CHARS};

/// What one model's import did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportOutcome {
    /// The concept and its stored copy were written by this call.
    Imported,
    /// A standing import of the same model holds a stored copy
    /// byte-identical to the document handed in, and nothing was
    /// written, whatever the stated time.
    AlreadyImported,
    /// A standing import of the same model held a different stored
    /// copy, and the concept was rewritten under the preservation
    /// rules. The two flags name the stamps the rewrite dropped,
    /// because verification attests content that has changed.
    Reimported {
        /// Whether a standing `verified` stamp was dropped.
        dropped_verified: bool,
        /// Whether a standing `stale_after` date was dropped.
        dropped_stale_after: bool,
    },
}

/// What an import does with the fetch's lockfile for one model,
/// decided in planning beside the concept's own plan, so a refusal
/// anywhere refuses the document whole before any write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockfileAction {
    /// No lockfile stands for the model and none was handed in;
    /// the concept names none and no file is written.
    None,
    /// A lockfile stands for the model and the import hands in
    /// none; its file, its marker and its sources entry stand
    /// exactly as they are, because the fetch happened and a later
    /// import of the same model does not unhappen it.
    Standing,
    /// The handed-in lockfile's bytes are written at the derived
    /// path and the concept names them.
    Write,
}

/// The bundle-relative path of the lockfile a concept carries,
/// the concept's own path with its extension replaced by
/// `.lock.json`, so one concept carries at most one lockfile and
/// its place derives from the concept alone.
pub(crate) fn lockfile_rel(concept_rel: &str) -> String {
    let stem = concept_rel.strip_suffix(".md").unwrap_or(concept_rel);
    format!("{stem}.lock.json")
}

/// One model's import result, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedModel {
    /// The model's name, as the document carries it.
    pub name: String,
    /// The bundle-relative path of the concept.
    pub path: String,
    /// What the import did for this model.
    pub outcome: ImportOutcome,
}

/// Import one OSI document into a bundle, one curated concept per
/// semantic model the document carries, or the one concept of an
/// ontology document.
///
/// The document is parsed, validated and occupancy-checked whole
/// before the first write, and any failure refuses the document
/// whole with nothing written. The writes themselves run in two
/// phases, every stored copy before any concept, so a failure
/// partway cannot leave a concept standing beside a copy that is
/// not its own document. Each model lands at the curated path
/// its name derives, with the document's bytes stored verbatim
/// beside it at the same path with the `.md` extension replaced by
/// `.osi.yaml`, and the concept's `sources` naming that stored copy.
/// A standing import of the same model whose stored copy is
/// byte-identical to the document is reported already imported and
/// written nothing. A standing import whose stored copy differs is
/// rewritten under the preservation rules, unknown frontmatter keys
/// carried over untouched, the `verified` stamp and any `stale_after`
/// dropped and reported in the outcome, a standing `superseded_by`
/// refusing outright, and a body differing from the stored copy's
/// rendering refusing as a human edit the import will not overwrite.
/// Anything else standing at the derived path is refused by name.
///
/// The caller may hand in the bytes of the lockfile that pinned
/// the document's fetch, as `lockfile`. A handed-in lockfile is
/// stored verbatim for each model at the concept's path with its
/// extension replaced by `.lock.json`, and the concept names it in
/// a second `sources` entry and in the `x-looseleaf-osi-lockfile`
/// marker, so the concept itself records the fetch's provenance.
/// Its bytes are never parsed or rendered. A re-import handing in
/// no lockfile leaves a standing lockfile, its file and its naming
/// exactly as they stand. A handed-in lockfile whose bytes differ
/// from the standing file's, where the document itself is
/// unchanged, is a provenance-only change: the concept is
/// rewritten with its naming renewed and the re-import reported
/// with no stamps dropped, because the drops answer a material
/// change in the model and a lockfile change is not one. A
/// standing lockfile marker whose file is missing, and a lockfile
/// file no concept names, each refuse as state the import cannot
/// read. With no lockfile handed in and none standing, the import
/// behaves exactly as it did before the lockfile was carried.
///
/// An ontology document lands through the same discipline, its
/// one concept under the ontology's root name, its markers
/// carrying the version the document declares. Every import
/// writes the `x-looseleaf-osi-form` marker naming its family,
/// `semantic-model` or `ontology`; a standing concept with no
/// form marker stands as a semantic model. An import of one
/// family over a standing same-name import of the other refuses
/// as a collision, on every path, because the two families
/// derive the same paths from the same name and neither
/// overwrites the other.
///
/// # Errors
///
/// Returns an error when the stamp is not a real calendar date with
/// an optional real time, when the origin names nothing, when the
/// document does not parse in the carried YAML subset or fails a
/// carriage check, when the document is a mapping document or
/// carries both families' root members, when an ontology fails a
/// carriage or reference check, when two models derive the same
/// path or a path is reserved or underivable, when what stands at
/// a derived path is not this model's import or is the other
/// family's import of the same name, when the lockfile state at a
/// derived path cannot be read, or when a write fails.
pub fn import_osi(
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
        return Err(invalid_input("the origin names nothing".to_owned()));
    }
    let parsed = parse_family(document).map_err(invalid_input)?;
    let units = units_of(&parsed);
    let DerivedPaths { paths, lock_rels } = derive_all_paths(&units)?;
    let mut plans = Vec::new();
    for (index, unit) in units.iter().enumerate() {
        let (concept_rel, stored_rel) = &paths[index];
        plans.push(plan_model(
            root,
            *unit,
            concept_rel,
            stored_rel,
            &lock_rels[index],
            document,
            lockfile,
        )?);
    }
    if plans.iter().any(|plan| !matches!(plan, Plan::Already)) {
        std::fs::create_dir_all(root.join("curated"))?;
    }
    let mut writes: Vec<ModelWrite<'_>> = Vec::new();
    let mut outcomes = Vec::new();
    for (index, plan) in plans.iter().enumerate() {
        let unit = units[index];
        let (concept_rel, stored_rel) = &paths[index];
        let (preserved, outcome, action, write_document): (
            &[String],
            ImportOutcome,
            LockfileAction,
            bool,
        ) = match plan {
            Plan::Already => (
                &[],
                ImportOutcome::AlreadyImported,
                LockfileAction::None,
                false,
            ),
            Plan::Fresh { lockfile } => (&[], ImportOutcome::Imported, *lockfile, true),
            Plan::Reimport {
                dropped_verified,
                dropped_stale_after,
                preserved,
                lockfile,
                rewrite_document,
            } => (
                preserved.as_slice(),
                ImportOutcome::Reimported {
                    dropped_verified: *dropped_verified,
                    dropped_stale_after: *dropped_stale_after,
                },
                *lockfile,
                *rewrite_document,
            ),
        };
        if !matches!(plan, Plan::Already) {
            writes.push(ModelWrite {
                unit,
                origin,
                at,
                concept_rel,
                stored_rel,
                lock_rel: &lock_rels[index],
                document,
                lockfile: match action {
                    LockfileAction::Write => lockfile,
                    LockfileAction::None | LockfileAction::Standing => None,
                },
                names_lockfile: !matches!(action, LockfileAction::None),
                write_document,
                preserved,
            });
        }
        outcomes.push(ImportedModel {
            name: unit.name().to_owned(),
            path: concept_rel.clone(),
            outcome,
        });
    }
    for write in &writes {
        if write.write_document {
            write_stored_copy(root, write)?;
        }
        if let Some(bytes) = write.lockfile {
            write_lockfile(root, write, bytes)?;
        }
    }
    for write in &writes {
        write_concept(root, write)?;
    }
    Ok(outcomes)
}

/// One importable unit of a document, a semantic model under its
/// shape or an ontology under its declared version, the sum the
/// planning and writing machinery works over so the two families
/// share the occupancy, preservation and lockfile discipline.
#[derive(Clone, Copy)]
enum Unit<'a> {
    /// A semantic model, with the shape that governs it.
    Semantic {
        /// The model.
        model: &'a Model,
        /// The document shape the model was extracted under.
        shape: Shape,
    },
    /// An ontology document's one ontology.
    Ontology {
        /// The ontology.
        model: &'a Ontology,
    },
}

impl Unit<'_> {
    /// The unit's name, the identity its paths and markers carry.
    fn name(&self) -> &str {
        match self {
            Unit::Semantic { model, .. } => &model.name,
            Unit::Ontology { model } => &model.name,
        }
    }

    /// The family the unit belongs to, the value the
    /// `x-looseleaf-osi-form` marker carries for its import.
    fn form(&self) -> &'static str {
        match self {
            Unit::Semantic { .. } => "semantic-model",
            Unit::Ontology { .. } => "ontology",
        }
    }

    /// The body of the unit's concept as it stands in the file,
    /// the leading blank line after the frontmatter fence
    /// included.
    fn rendered_body(&self, stored_rel: &str) -> String {
        match self {
            Unit::Semantic { model, shape } => body_in_file(model, *shape, stored_rel),
            Unit::Ontology { model } => ontology_body_in_file(model, stored_rel),
        }
    }
}

/// The units a parsed document carries, in document order: its
/// semantic models under their shape, or an ontology document's
/// one ontology.
fn units_of(parsed: &ParsedDocument) -> Vec<Unit<'_>> {
    match parsed {
        ParsedDocument::Semantic { shape, models } => models
            .iter()
            .map(|model| Unit::Semantic {
                model,
                shape: *shape,
            })
            .collect(),
        ParsedDocument::Ontology { ontology } => vec![Unit::Ontology { model: ontology }],
    }
}

/// The prose label a form value names, for the collision
/// refusal. A value the import never wrote names itself.
fn form_label(form: &str) -> &str {
    match form {
        "semantic-model" => "semantic model",
        "ontology" => "ontology",
        "" => "unmarked import",
        other => other,
    }
}

/// The paths one document's models derive, in the models' order.
struct DerivedPaths {
    /// Each model's concept path and stored copy path.
    paths: Vec<(String, String)>,
    /// Each model's lockfile path, in the same order.
    lock_rels: Vec<String>,
}

/// Derive every unit's concept and stored copy paths from the
/// document's units, refusing a collision between two units,
/// with each concept's lockfile path derived beside it.
fn derive_all_paths(units: &[Unit<'_>]) -> std::io::Result<DerivedPaths> {
    let mut paths: Vec<(String, String)> = Vec::new();
    for unit in units {
        let derived = derived_paths(unit.name()).map_err(invalid_input)?;
        if paths.iter().any(|(concept, _)| *concept == derived.0) {
            return Err(invalid_input(format!(
                "two models in the document derive the same path {}, and the import writes one concept per path",
                derived.0
            )));
        }
        paths.push(derived);
    }
    let lock_rels = paths
        .iter()
        .map(|(concept_rel, _)| lockfile_rel(concept_rel))
        .collect();
    Ok(DerivedPaths { paths, lock_rels })
}

/// The fixed facts of one model's write, bundled so the write
/// helper takes the bundle root and this one record.
struct ModelWrite<'a> {
    /// The unit being written.
    unit: Unit<'a>,
    /// The origin as handed to the command.
    origin: &'a str,
    /// The import's stated time.
    at: &'a str,
    /// The concept's bundle-relative path.
    concept_rel: &'a str,
    /// The stored copy's bundle-relative path.
    stored_rel: &'a str,
    /// The lockfile's bundle-relative path.
    lock_rel: &'a str,
    /// The document's bytes, stored verbatim.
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
    /// The preserved unknown-key frontmatter blocks, for a
    /// re-import, empty for a fresh import.
    preserved: &'a [String],
}

/// Write one model's stored copy, the document's bytes verbatim.
/// Every model's copy is written before any model's concept, so a
/// concept never stands in the bundle naming a copy that is not
/// there yet, and a failure partway through the copies leaves no
/// concept standing beside a stale copy.
fn write_stored_copy(root: &Path, write: &ModelWrite<'_>) -> std::io::Result<()> {
    write_via_temp(&root.join(write.stored_rel), write.document)
}

/// Write one model's lockfile, the handed-in bytes verbatim. The
/// lockfiles land in the same phase as the stored copies, before
/// any concept, so a concept never stands naming a lockfile that
/// is not there yet.
fn write_lockfile(root: &Path, write: &ModelWrite<'_>, bytes: &[u8]) -> std::io::Result<()> {
    write_bytes_via_temp(&root.join(write.lock_rel), bytes)
}

/// Write one model's concept, its frontmatter and rendered body.
fn write_concept(root: &Path, write: &ModelWrite<'_>) -> std::io::Result<()> {
    let frontmatter = render_frontmatter(
        write.unit,
        write.origin,
        write.at,
        write.stored_rel,
        write.names_lockfile.then_some(write.lock_rel),
        write.preserved,
    );
    let text = format!(
        "{frontmatter}{}",
        write.unit.rendered_body(write.stored_rel)
    );
    write_via_temp(&root.join(write.concept_rel), &text)
}

/// What the occupancy check decided for one model, before any
/// write, so a refusal anywhere refuses the document whole.
enum Plan {
    /// Nothing stands at the derived path.
    Fresh {
        /// What the write does with the handed-in lockfile.
        lockfile: LockfileAction,
    },
    /// The standing import's stored copy is byte-identical to the
    /// document handed in, and the standing body still stands as
    /// that copy renders it.
    Already,
    /// The standing import's stored copy differs, and the concept
    /// may be rewritten under the preservation rules. A
    /// provenance-only change, where the document stands identical
    /// and only the handed-in lockfile differs, takes this plan
    /// too, with no stamps dropped, the standing stamps carried
    /// over in the preserved blocks, and the stored copy left
    /// standing untouched.
    Reimport {
        /// Whether a standing `verified` stamp will be dropped.
        dropped_verified: bool,
        /// Whether a standing `stale_after` date will be dropped.
        dropped_stale_after: bool,
        /// The raw frontmatter blocks of the unknown keys the
        /// rewrite carries over untouched.
        preserved: Vec<String>,
        /// What the write does with the lockfile.
        lockfile: LockfileAction,
        /// Whether the write stores the document copy again. A
        /// provenance-only re-import does not, its standing copy
        /// being byte-identical to the document already.
        rewrite_document: bool,
    },
}

/// Decide one model's act from what stands at its derived path,
/// following the occupancy rule. The marker keys identify an
/// import, and the stored copy's bytes decide between the no-op
/// and the changed re-import.
fn plan_model(
    root: &Path,
    unit: Unit<'_>,
    concept_rel: &str,
    stored_rel: &str,
    lock_rel: &str,
    document: &str,
    lockfile: Option<&[u8]>,
) -> std::io::Result<Plan> {
    let concept_path = root.join(concept_rel);
    let stored_path = root.join(stored_rel);
    let lock_path = root.join(lock_rel);
    if !concept_path.exists() {
        if stored_path.exists() {
            return Err(invalid_input(format!(
                "a stored OSI copy stands at {stored_rel} with no import concept beside it, and the import cannot tell what it belongs to"
            )));
        }
        if lock_path.exists() {
            return Err(invalid_input(format!(
                "a lockfile stands at {lock_rel} with no import concept beside it, and the import cannot tell what it belongs to"
            )));
        }
        return Ok(Plan::Fresh {
            lockfile: if lockfile.is_some() {
                LockfileAction::Write
            } else {
                LockfileAction::None
            },
        });
    }
    let text = std::fs::read_to_string(&concept_path)?;
    let parsed = parse_document(&text);
    let Some(frontmatter) = parsed.frontmatter.as_ref() else {
        return Err(invalid_input(format!(
            "{concept_rel} already carries a concept the import did not write, and the import overwrites nothing it does not own"
        )));
    };
    check_standing_ownership(frontmatter, unit, concept_rel, stored_rel)?;
    if !stored_path.exists() {
        return Err(invalid_input(format!(
            "the stored copy at {stored_rel} is missing, so the import cannot tell whether {concept_rel} was edited"
        )));
    }
    let standing_lockfile =
        check_lockfile_standing(frontmatter, &lock_path, concept_rel, lock_rel)?;
    let stored_bytes = std::fs::read(&stored_path)?;
    if stored_bytes == document.as_bytes() {
        check_body_untouched(&parsed.body, unit, stored_rel, &stored_bytes)?;
        let Some(bytes) = lockfile else {
            return Ok(Plan::Already);
        };
        if standing_lockfile.as_deref() == Some(bytes) {
            return Ok(Plan::Already);
        }
        return Ok(Plan::Reimport {
            dropped_verified: false,
            dropped_stale_after: false,
            preserved: preserved_blocks_keeping(&text, frontmatter, &KEPT_STAMPS, &MANAGED_KEYS),
            lockfile: LockfileAction::Write,
            rewrite_document: false,
        });
    }
    let action = if lockfile.is_some() {
        LockfileAction::Write
    } else if standing_lockfile.is_some() {
        LockfileAction::Standing
    } else {
        LockfileAction::None
    };
    plan_reimport(
        &text,
        frontmatter,
        &parsed.body,
        unit,
        stored_rel,
        &stored_bytes,
        action,
    )
}

/// Refuse a standing concept the import does not own: one whose
/// markers do not name this model and this stored copy, one whose
/// form marker names the other family, a standing concept with
/// no form marker standing as a semantic model, and one carrying
/// a `superseded_by` pointer, whose deprecation no import
/// reverses, on every path and before any write.
fn check_standing_ownership(
    frontmatter: &Frontmatter,
    unit: Unit<'_>,
    concept_rel: &str,
    stored_rel: &str,
) -> std::io::Result<()> {
    let not_owned = || {
        invalid_input(format!(
            "{concept_rel} already carries a concept the import did not write, and the import overwrites nothing it does not own"
        ))
    };
    match frontmatter.get_scalar("x-looseleaf-osi-model") {
        None => return Err(not_owned()),
        Some(other) if other != unit.name() => {
            return Err(invalid_input(format!(
                "{concept_rel} already carries the import of the model {other}, and the import overwrites nothing it does not own"
            )));
        }
        Some(_) => {}
    }
    let standing_form = frontmatter
        .get_scalar("x-looseleaf-osi-form")
        .unwrap_or("semantic-model");
    if standing_form != unit.form() {
        return Err(invalid_input(format!(
            "{concept_rel} already carries the import of an OSI {} named {}, and the document carries an OSI {} of that name, and the import never re-imports across the two families",
            form_label(standing_form),
            unit.name(),
            form_label(unit.form())
        )));
    }
    if frontmatter.get_scalar("x-looseleaf-osi-version").is_none() {
        return Err(not_owned());
    }
    if !sources_name(frontmatter, stored_rel) {
        return Err(invalid_input(format!(
            "{concept_rel} is an import of the model {} from a different stored copy than {stored_rel}, and the import overwrites nothing it does not own",
            unit.name()
        )));
    }
    if frontmatter.get("superseded_by").is_some() {
        return Err(invalid_input(format!(
            "the concept for the model {} carries a superseded_by pointer, and the import reverses no deprecation",
            unit.name()
        )));
    }
    Ok(())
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
    frontmatter: &Frontmatter,
    lock_path: &Path,
    concept_rel: &str,
    lock_rel: &str,
) -> std::io::Result<Option<Vec<u8>>> {
    match frontmatter.get_scalar("x-looseleaf-osi-lockfile") {
        Some(named) if named != lock_rel => Err(invalid_input(format!(
            "{concept_rel} names the lockfile {named}, not the lockfile at {lock_rel}, and the import overwrites nothing it does not own"
        ))),
        Some(_) => {
            let unreadable = || {
                invalid_input(format!(
                    "the lockfile at {lock_rel} named by {concept_rel} is not a readable file, and the import cannot tell what state the bundle is in"
                ))
            };
            let metadata = match std::fs::metadata(lock_path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Err(invalid_input(format!(
                        "the lockfile at {lock_rel} named by {concept_rel} is missing, and the import cannot tell what state the bundle is in"
                    )));
                }
                Err(_) => return Err(unreadable()),
            };
            if !metadata.is_file() {
                return Err(unreadable());
            }
            let bytes = std::fs::read(lock_path).map_err(|_| unreadable())?;
            if !sources_name(frontmatter, lock_rel) {
                return Err(invalid_input(format!(
                    "{concept_rel} names the lockfile at {lock_rel} in its markers but carries no sources entry naming it, so its lockfile naming was altered, and the import cannot certify it"
                )));
            }
            Ok(Some(bytes))
        }
        None => {
            if lock_path.exists() {
                Err(invalid_input(format!(
                    "a lockfile stands at {lock_rel} with no marker naming it in {concept_rel}, and the import cannot tell what it belongs to"
                )))
            } else {
                Ok(None)
            }
        }
    }
}

/// The changed re-import's checks and preservation plan, for a
/// standing import whose stored copy differs from the document
/// handed in.
fn plan_reimport(
    text: &str,
    frontmatter: &Frontmatter,
    body: &str,
    unit: Unit<'_>,
    stored_rel: &str,
    stored_bytes: &[u8],
    lockfile: LockfileAction,
) -> std::io::Result<Plan> {
    if frontmatter.get("superseded_by").is_some() {
        return Err(invalid_input(format!(
            "the concept for the model {} carries a superseded_by pointer, and the import reverses no deprecation",
            unit.name()
        )));
    }
    check_body_untouched(body, unit, stored_rel, stored_bytes)?;
    Ok(Plan::Reimport {
        dropped_verified: frontmatter.get("verified").is_some(),
        dropped_stale_after: frontmatter.get("stale_after").is_some(),
        preserved: preserved_blocks(text, frontmatter, &MANAGED_KEYS),
        lockfile,
        rewrite_document: true,
    })
}

/// Check the standing body still stands as the stored copy renders
/// it, the test that separates an untouched import from a human
/// edit. Both re-import paths run it, the changed path before it
/// rewrites and the no-op path before it certifies the import as
/// already standing, so a stored copy left ahead of its concept
/// by an interrupted write is refused loudly instead of certified.
fn check_body_untouched(
    body: &str,
    unit: Unit<'_>,
    stored_rel: &str,
    stored_bytes: &[u8],
) -> std::io::Result<()> {
    let stored_text = String::from_utf8(stored_bytes.to_vec()).map_err(|_| {
        invalid_input(format!(
            "the stored copy at {stored_rel} is not UTF-8 text, so the import cannot tell whether the concept was edited"
        ))
    })?;
    let parsed = parse_family(&stored_text).map_err(|error| {
        invalid_input(format!(
            "the stored copy at {stored_rel} no longer parses, {error}"
        ))
    })?;
    let stored_body = match (&parsed, unit) {
        (ParsedDocument::Semantic { shape, models }, Unit::Semantic { .. }) => models
            .iter()
            .find(|stored| stored.name == unit.name())
            .map(|stored| {
                Unit::Semantic {
                    model: stored,
                    shape: *shape,
                }
                .rendered_body(stored_rel)
            }),
        (ParsedDocument::Ontology { ontology }, Unit::Ontology { .. })
            if ontology.name == unit.name() =>
        {
            Some(Unit::Ontology { model: ontology }.rendered_body(stored_rel))
        }
        _ => None,
    };
    let Some(stored_body) = stored_body else {
        return Err(invalid_input(format!(
            "the stored copy at {stored_rel} carries no model named {}, so the import cannot tell whether the concept was edited",
            unit.name()
        )));
    };
    if stored_body != body {
        return Err(invalid_input(format!(
            "the concept for the model {} has been edited since its import, and the import writes only a concept that still stands as it rendered it; reconcile the edits by hand",
            unit.name()
        )));
    }
    Ok(())
}

/// Whether the standing concept's `sources` name the derived
/// stored copy, the test that separates this import's own concept
/// from an import of the same model made from a different copy.
fn sources_name(frontmatter: &Frontmatter, stored_rel: &str) -> bool {
    let Some(Value::List(items)) = frontmatter.get("sources") else {
        return false;
    };
    items.iter().any(|item| match item {
        Value::Scalar(text) => text == stored_rel,
        Value::Map(_) => item.get("resource").and_then(Value::as_scalar) == Some(stored_rel),
        Value::List(_) => false,
    })
}

/// The frontmatter keys the import itself writes or drops on a
/// re-import. Every other standing key is an unknown key, and the
/// profile's rule carries unknown keys over untouched.
const MANAGED_KEYS: [&str; 13] = [
    "type",
    "title",
    "description",
    "generated",
    "sources",
    "verified",
    "stale_after",
    "superseded_by",
    "x-looseleaf-osi-version",
    "x-looseleaf-osi-model",
    "x-looseleaf-osi-source",
    "x-looseleaf-osi-form",
    "x-looseleaf-osi-lockfile",
];

/// The managed stamp blocks a provenance-only re-import keeps,
/// the standing `verified` and `stale_after` blocks, named once
/// for the whole importer family.
pub(crate) const KEPT_STAMPS: [&str; 2] = ["verified", "stale_after"];

/// The raw frontmatter blocks of the standing concept's unknown
/// keys, in their standing order, carried byte for byte into the
/// rewritten concept's frontmatter. The managed keys are the
/// calling importer's own, passed in because each importer in
/// the family manages a different set.
pub(crate) fn preserved_blocks(
    text: &str,
    frontmatter: &Frontmatter,
    managed: &[&str],
) -> Vec<String> {
    preserved_blocks_keeping(text, frontmatter, &[], managed)
}

/// The preserved blocks with named managed keys carried over too,
/// for the provenance-only re-import, which keeps the standing
/// `verified` and `stale_after` blocks because the model's content
/// has not materially changed.
pub(crate) fn preserved_blocks_keeping(
    text: &str,
    frontmatter: &Frontmatter,
    keep: &[&str],
    managed: &[&str],
) -> Vec<String> {
    let wanted: Vec<&str> = frontmatter
        .entries()
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| !managed.contains(key) || keep.contains(key))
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

/// The key of a top-level frontmatter entry line, when the line is
/// one. The key rule is the frontmatter parser's own, shared
/// through `is_valid_key`, so this reader cannot diverge from it.
pub(crate) fn top_entry_key(line: &str) -> Option<String> {
    if line.starts_with([' ', '\t']) {
        return None;
    }
    let colon = line.find(':')?;
    let key = &line[..colon];
    if crate::frontmatter::is_valid_key(key) {
        Some(key.to_owned())
    } else {
        None
    }
}

/// The concept and stored-copy paths a model name derives, under
/// the slug rule. A derivation landing on a reserved name or on no
/// name at all is refused by name.
fn derived_paths(model_name: &str) -> Result<(String, String), String> {
    let slug = slug_of(model_name);
    if slug.is_empty() {
        return Err(format!(
            "the model name {model_name} derives no path in the curated layer"
        ));
    }
    if slug == "index" || slug == "log" {
        return Err(format!(
            "the model name {model_name} derives the reserved path curated/{slug}.md"
        ));
    }
    Ok((
        format!("curated/{slug}.md"),
        format!("curated/{slug}.osi.yaml"),
    ))
}

/// The slug a model name derives. The name is lowercased, runs of
/// characters outside lowercase letters, digits and dashes collapse
/// to single dashes, and leading and trailing dashes are trimmed.
pub(crate) fn slug_of(name: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' {
            slug.push(ch);
            last_was_dash = ch == '-';
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    slug.trim_matches('-').to_owned()
}

// ---------------------------------------------------------------------
// The bounded YAML reader.
//
// The reader carries the subset the OSI grammar needs, block
// mappings, block sequences including sequences of mappings, flow
// sequences of scalars, empty flow collections, plain scalars with
// their continuation lines folded as YAML folds them, single and
// double quoted scalars, block scalars in their literal and folded
// forms with plain or strip chomping, and comments. Constructs
// outside the subset are refused with a named error rather than
// misread, anchors and aliases, tags, non-empty flow mappings,
// multi-document streams, keep chomping, block scalar indentation
// indicators and duplicate mapping keys among them. A plain
// scalar whose whole text is `null` or the tilde is read as a
// null, the same node an empty value produces, while a quoted
// scalar or a block scalar carrying those words remains the
// text it is. Every node retains the exact source span of its
// value, which the extension rendering relies on for its
// verbatim duty.
// ---------------------------------------------------------------------

/// One source line, its number and indentation precomputed.
#[derive(Debug, Clone)]
struct Line {
    /// The 1-based line number, for refusal messages.
    number: usize,
    /// The count of leading spaces.
    indent: usize,
    /// The line past its indentation.
    content: String,
    /// The line as written, without its ending.
    raw: String,
}

impl Line {
    /// Whether the line carries nothing but indentation.
    fn blank(&self) -> bool {
        self.content.is_empty()
    }

    /// Whether the line is a comment and nothing else.
    fn comment(&self) -> bool {
        self.content.starts_with('#')
    }

    /// Whether the line is structurally invisible, blank or a
    /// comment.
    fn ignorable(&self) -> bool {
        self.blank() || self.comment()
    }

    /// Whether the line opens a block sequence item.
    fn is_dash(&self) -> bool {
        is_dash(&self.content)
    }
}

/// Split a document into its lines, folding CRLF endings to LF.
fn logical_lines(text: &str) -> Vec<Line> {
    text.split('\n')
        .enumerate()
        .map(|(index, raw)| {
            let raw = raw.strip_suffix('\r').unwrap_or(raw);
            let indent = raw.len() - raw.trim_start_matches(' ').len();
            Line {
                number: index + 1,
                indent,
                content: raw[indent..].to_owned(),
                raw: raw.to_owned(),
            }
        })
        .collect()
}

/// Refuse a line whose indentation carries a tab, the frontmatter
/// subset's own refusal, so the two readers agree on the shape.
fn check_indentation(line: &Line) -> Result<(), String> {
    let prefix_len = line.raw.len() - line.raw.trim_start().len();
    if line.raw[..prefix_len].contains('\t') {
        return Err(format!(
            "line {} uses a tab, which is outside the subset",
            line.number
        ));
    }
    Ok(())
}

/// A parsed YAML node. The span is the exact source text of the
/// value, the raw token for an inline value and the raw lines for
/// a block value, which extension data renders verbatim.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Node {
    /// The exact source text of the value.
    pub(crate) span: String,
    /// The node's shape and content.
    pub(crate) kind: NodeKind,
}

/// The shape of a parsed YAML node.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NodeKind {
    /// A scalar, decoded.
    Scalar(String),
    /// A sequence, in document order.
    List(Vec<Node>),
    /// A mapping, entries in document order.
    Map(Vec<(String, Node)>),
}

impl Node {
    /// A scalar node with its decoded text and source span.
    pub(crate) fn scalar(text: String, span: String) -> Node {
        Node {
            span,
            kind: NodeKind::Scalar(text),
        }
    }

    /// The entries when this node is a mapping.
    pub(crate) fn as_map(&self) -> Option<&[(String, Node)]> {
        match &self.kind {
            NodeKind::Map(entries) => Some(entries),
            NodeKind::Scalar(_) | NodeKind::List(_) => None,
        }
    }

    /// The items when this node is a sequence.
    pub(crate) fn as_list(&self) -> Option<&[Node]> {
        match &self.kind {
            NodeKind::List(items) => Some(items),
            NodeKind::Scalar(_) | NodeKind::Map(_) => None,
        }
    }

    /// The text when this node is a scalar.
    pub(crate) fn as_scalar(&self) -> Option<&str> {
        match &self.kind {
            NodeKind::Scalar(text) => Some(text),
            NodeKind::List(_) | NodeKind::Map(_) => None,
        }
    }

    /// Look up a key in a mapping node.
    pub(crate) fn get(&self, key: &str) -> Option<&Node> {
        self.as_map().and_then(|entries| child(entries, key))
    }
}

/// Look up a key in mapping entries.
pub(crate) fn child<'a>(entries: &'a [(String, Node)], key: &str) -> Option<&'a Node> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, node)| node)
}

/// The deepest nesting the YAML reader carries. The JSON
/// reader of the ontology import fixes the same bound for its
/// tree, so the two syntaxes stand under one resource
/// discipline: a document nesting past it refuses by name
/// instead of consuming memory without limit, every block node
/// retaining its full source span.
const MAX_YAML_DEPTH: usize = 128;

/// Parse a document in the carried subset. Document markers and
/// directives are refused up front, because a block scalar's
/// content lines are read raw further down and a marker at
/// column zero can only be a marker.
pub(crate) fn parse_yaml(text: &str) -> Result<Node, String> {
    let lines = logical_lines(text);
    for line in &lines {
        if line.indent == 0 {
            if line.content == "---" || line.content == "..." || line.content.starts_with("--- ") {
                return Err(format!(
                    "line {} carries a document marker, and multi-document streams are outside the subset",
                    line.number
                ));
            }
            if line.content.starts_with('%') {
                return Err(format!(
                    "line {} carries a YAML directive, which is outside the subset",
                    line.number
                ));
            }
        }
    }
    let mut parser = Parser { lines, pos: 0 };
    let node = parser.parse_block(1)?;
    if let Some(index) = parser.peek()? {
        let line = &parser.lines[index];
        return Err(format!(
            "line {} does not fit the document above it",
            line.number
        ));
    }
    Ok(node)
}

/// The recursive descent over the document's lines. `pos` is the
/// next unconsumed line; structural reads go through `peek`, which
/// skips blank and comment lines and checks the indentation of the
/// line it lands on, while block scalars consume raw lines directly
/// because their content is literal.
struct Parser {
    /// Every line of the document.
    lines: Vec<Line>,
    /// The next unconsumed line index.
    pos: usize,
}

impl Parser {
    /// The index of the next structural line, skipping blank and
    /// comment lines, without consuming it.
    fn peek(&self) -> Result<Option<usize>, String> {
        let mut index = self.pos;
        while index < self.lines.len() {
            let line = &self.lines[index];
            if line.ignorable() {
                index += 1;
                continue;
            }
            check_indentation(line)?;
            return Ok(Some(index));
        }
        Ok(None)
    }

    /// Advance `pos` to the next structural line.
    fn skip_ignorable(&mut self) -> Result<(), String> {
        match self.peek()? {
            Some(index) => self.pos = index,
            None => self.pos = self.lines.len(),
        }
        Ok(())
    }

    /// The raw lines from `start` to the current position, joined,
    /// with trailing blank and comment lines trimmed, the span of a
    /// block value. A comment standing after a value is not part of
    /// the value, and a verbatim span must not swallow it.
    fn span_lines(&self, start: usize) -> String {
        let mut raws: Vec<&str> = self.lines[start..self.pos]
            .iter()
            .map(|line| line.raw.as_str())
            .collect();
        while raws
            .last()
            .is_some_and(|raw| raw.trim().is_empty() || raw.trim_start().starts_with('#'))
        {
            raws.pop();
        }
        raws.join("\n")
    }

    /// Parse the block node standing at the next structural line, a
    /// sequence, a mapping or a bare scalar. `depth` is the node's
    /// nesting depth, the root standing at 1, and a node past the
    /// reader's bound refuses by name.
    fn parse_block(&mut self, depth: usize) -> Result<Node, String> {
        if depth > MAX_YAML_DEPTH {
            return Err(format!("the document nests past {MAX_YAML_DEPTH} levels"));
        }
        let Some(index) = self.peek()? else {
            return Ok(Node::scalar(String::new(), String::new()));
        };
        let (indent, content) = {
            let line = &self.lines[index];
            (line.indent, line.content.clone())
        };
        if is_dash(&content) {
            self.parse_sequence(indent, None, depth)
        } else if split_key(&content).is_some() {
            self.parse_mapping(indent, None, depth)
        } else {
            self.pos = index + 1;
            let (text, span) = self.parse_plain_scalar(&content, indent)?;
            Ok(plain_scalar(text, span))
        }
    }

    /// Parse a block mapping at `indent`. `first` carries an entry
    /// that rides on a sequence dash line, its content, number and
    /// line index, so a sequence of mappings parses through the
    /// same code as a standing mapping.
    fn parse_mapping(
        &mut self,
        indent: usize,
        first: Option<(String, usize, usize)>,
        depth: usize,
    ) -> Result<Node, String> {
        if depth > MAX_YAML_DEPTH {
            return Err(format!("the document nests past {MAX_YAML_DEPTH} levels"));
        }
        let mut entries: Vec<(String, Node)> = Vec::new();
        let mut first = first;
        let mut start: Option<usize> = None;
        loop {
            let (content, number, index) = if let Some(entry) = first.take() {
                entry
            } else {
                self.skip_ignorable()?;
                let Some(index) = self.peek()? else { break };
                let line = &self.lines[index];
                if line.indent < indent {
                    break;
                }
                if line.indent > indent {
                    return Err(format!("line {} is indented past its mapping", line.number));
                }
                if line.is_dash() {
                    break;
                }
                self.pos = index + 1;
                (line.content.clone(), line.number, index)
            };
            if start.is_none() {
                start = Some(index);
            }
            let Some((key, rest)) = split_key(&content) else {
                return Err(format!("line {number} is not a mapping entry"));
            };
            if entries.iter().any(|(name, _)| *name == key) {
                return Err(format!("duplicate key {key} in one mapping"));
            }
            let value = self.parse_value(&rest, indent, number, depth + 1)?;
            entries.push((key, value));
        }
        let span = start.map_or_else(String::new, |start| self.span_lines(start));
        Ok(Node {
            span,
            kind: NodeKind::Map(entries),
        })
    }

    /// Parse a block sequence at `indent`. `first` carries an item
    /// that rides on an outer dash line, for a sequence of sequences.
    fn parse_sequence(
        &mut self,
        indent: usize,
        first: Option<(String, usize, usize)>,
        depth: usize,
    ) -> Result<Node, String> {
        if depth > MAX_YAML_DEPTH {
            return Err(format!("the document nests past {MAX_YAML_DEPTH} levels"));
        }
        let mut items: Vec<Node> = Vec::new();
        let mut first = first;
        let mut start: Option<usize> = None;
        loop {
            let (text, number, index) = if let Some(item) = first.take() {
                item
            } else {
                self.skip_ignorable()?;
                let Some(index) = self.peek()? else { break };
                let line = &self.lines[index];
                if line.indent < indent {
                    break;
                }
                if line.indent > indent {
                    return Err(format!(
                        "line {} is indented past its sequence",
                        line.number
                    ));
                }
                if !line.is_dash() {
                    break;
                }
                self.pos = index + 1;
                (dash_text(&line.content).to_owned(), line.number, index)
            };
            if start.is_none() {
                start = Some(index);
            }
            items.push(self.parse_sequence_item(&text, indent, number, index, depth)?);
        }
        let span = start.map_or_else(String::new, |start| self.span_lines(start));
        Ok(Node {
            span,
            kind: NodeKind::List(items),
        })
    }

    /// Parse one sequence item from the text after its dash. A key
    /// on the dash line opens a mapping item at the content column,
    /// a dash opens a nested sequence there, and anything else is
    /// an inline value or a block standing below the dash.
    fn parse_sequence_item(
        &mut self,
        text: &str,
        dash_indent: usize,
        number: usize,
        dash_index: usize,
        depth: usize,
    ) -> Result<Node, String> {
        let content_col = dash_indent + 2;
        let text = text.trim();
        if text.is_empty() || text.starts_with('#') {
            if let Some(index) = self.peek()?
                && self.lines[index].indent > dash_indent
            {
                return self.parse_block(depth + 1);
            }
            return Ok(Node::scalar(String::new(), String::new()));
        }
        if text.starts_with('|') || text.starts_with('>') {
            return self.parse_block_scalar(text, dash_indent, number);
        }
        if is_dash(text) {
            let inner = dash_text(text).to_owned();
            return self.parse_sequence(content_col, Some((inner, number, dash_index)), depth + 1);
        }
        if split_key(text).is_some() {
            return self.parse_mapping(
                content_col,
                Some((text.to_owned(), number, dash_index)),
                depth + 1,
            );
        }
        self.parse_inline(text, dash_indent, number, depth + 1)
    }

    /// Parse the value of a mapping entry, from the text after its
    /// key on the same line or from the block standing below it. A
    /// sequence may stand at the key's own indent under its key,
    /// as YAML allows.
    fn parse_value(
        &mut self,
        rest: &str,
        key_indent: usize,
        number: usize,
        depth: usize,
    ) -> Result<Node, String> {
        let rest = rest.trim();
        if rest.is_empty() || rest.starts_with('#') {
            let Some(index) = self.peek()? else {
                return Ok(Node::scalar(String::new(), String::new()));
            };
            let line = &self.lines[index];
            if line.indent > key_indent {
                let mut node = self.parse_block(depth)?;
                node.span = self.span_lines(index);
                return Ok(node);
            }
            if line.indent == key_indent && line.is_dash() {
                let mut node = self.parse_sequence(key_indent, None, depth)?;
                node.span = self.span_lines(index);
                return Ok(node);
            }
            return Ok(Node::scalar(String::new(), String::new()));
        }
        if rest.starts_with('|') || rest.starts_with('>') {
            return self.parse_block_scalar(rest, key_indent, number);
        }
        self.parse_inline(rest, key_indent, number, depth)
    }

    /// Parse a value written on one line, a flow collection, a
    /// quoted scalar that may run over following lines, or a plain
    /// scalar with its continuation lines. Anchors, aliases and
    /// tags are refused by name, as are non-empty flow mappings.
    fn parse_inline(
        &mut self,
        text: &str,
        cont_threshold: usize,
        number: usize,
        depth: usize,
    ) -> Result<Node, String> {
        let text = text.trim();
        let Some(first) = text.chars().next() else {
            return Ok(Node::scalar(String::new(), String::new()));
        };
        match first {
            '[' => flow_sequence(text, number, depth),
            '{' => {
                let (head, _) = split_comment(text);
                if head.trim() == "{}" {
                    Ok(Node {
                        span: "{}".to_owned(),
                        kind: NodeKind::Map(Vec::new()),
                    })
                } else {
                    Err(format!(
                        "line {number} carries a flow mapping, which is outside the subset"
                    ))
                }
            }
            '"' | '\'' => self.parse_quoted(text, first, cont_threshold, number),
            '&' => Err(format!(
                "line {number} carries an anchor, which is outside the subset"
            )),
            '*' => Err(format!(
                "line {number} carries an alias, which is outside the subset"
            )),
            '!' => Err(format!(
                "line {number} carries a tag, which is outside the subset"
            )),
            '|' | '>' => Err(format!(
                "line {number} carries a block scalar where a value on the line was expected"
            )),
            _ => {
                let (value, span) = self.parse_plain_scalar(text, cont_threshold)?;
                Ok(plain_scalar(value, span))
            }
        }
    }

    /// Parse a plain scalar, folding in its continuation lines as
    /// YAML folds them. A following line folds in when it stands
    /// deeper than the scalar's own threshold, with blank and
    /// comment lines looked through, a single break folding to a
    /// space and each blank line standing as one line break.
    fn parse_plain_scalar(
        &mut self,
        first: &str,
        cont_threshold: usize,
    ) -> Result<(String, String), String> {
        let (head, _) = split_comment(first);
        let mut value = head.trim().to_owned();
        let mut span = first.to_owned();
        loop {
            let mut probe = self.pos;
            let mut blanks = 0usize;
            while probe < self.lines.len() {
                let line = &self.lines[probe];
                if line.blank() {
                    blanks += 1;
                    probe += 1;
                } else if line.comment() {
                    probe += 1;
                } else {
                    break;
                }
            }
            let Some(line) = self.lines.get(probe) else {
                break;
            };
            check_indentation(line)?;
            if line.indent <= cont_threshold {
                break;
            }
            if split_key(&line.content).is_some() {
                return Err(format!(
                    "line {} is a mapping entry folded into a plain scalar, which is outside the subset",
                    line.number
                ));
            }
            self.pos = probe + 1;
            if blanks == 0 {
                value.push(' ');
            } else {
                value.push_str(&"\n".repeat(blanks));
            }
            let (head, _) = split_comment(&line.content);
            value.push_str(head.trim());
            span.push('\n');
            span.push_str(&line.raw);
        }
        Ok((value, span))
    }

    /// Parse a quoted scalar, consuming following lines until the
    /// closing quote stands, because the released shape's own
    /// examples write extension data as a quoted string over
    /// several lines. Text after the closing quote other than a
    /// comment is refused.
    fn parse_quoted(
        &mut self,
        first: &str,
        quote: char,
        cont_threshold: usize,
        number: usize,
    ) -> Result<Node, String> {
        let mut segments: Vec<String> = vec![first.to_owned()];
        loop {
            let joined = segments.join("\n");
            if let Some((value, end)) = scan_quoted(&joined, quote, number)? {
                let trailing = joined[end..].trim();
                if !trailing.is_empty() && !trailing.starts_with('#') {
                    return Err(format!("line {number} carries text after a quoted scalar"));
                }
                return Ok(Node {
                    span: joined[..end].to_owned(),
                    kind: NodeKind::Scalar(value),
                });
            }
            let Some(line) = self.lines.get(self.pos) else {
                return Err(format!(
                    "line {number} carries a quoted scalar that never closes"
                ));
            };
            if !line.blank() && line.indent < cont_threshold {
                return Err(format!(
                    "line {number} carries a quoted scalar that never closes"
                ));
            }
            segments.push(line.raw.clone());
            self.pos += 1;
        }
    }

    /// Parse a block scalar under its indicator line. The content
    /// lines are read raw, comment lines among them being content
    /// here, and the block ends at the first line standing at or
    /// outside the parent indent. Keep chomping and indentation
    /// indicators are refused by name.
    fn parse_block_scalar(
        &mut self,
        indicator: &str,
        parent_indent: usize,
        number: usize,
    ) -> Result<Node, String> {
        let folded = indicator.starts_with('>');
        let rest = &indicator[1..];
        let (strip, rest) = match rest.chars().next() {
            Some('-') => (true, &rest[1..]),
            Some('+') => {
                return Err(format!(
                    "line {number} carries keep chomping, which is outside the subset"
                ));
            }
            _ => (false, rest),
        };
        if rest.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
            return Err(format!(
                "line {number} carries a block scalar indentation indicator, which is outside the subset"
            ));
        }
        let rest = rest.trim();
        if !rest.is_empty() && !rest.starts_with('#') {
            return Err(format!(
                "line {number} carries text after a block scalar indicator"
            ));
        }
        let mut collected: Vec<String> = Vec::new();
        let mut raw_lines: Vec<String> = Vec::new();
        let mut block_indent: Option<usize> = None;
        while self.pos < self.lines.len() {
            let line = &self.lines[self.pos];
            if line.blank() {
                collected.push(String::new());
                raw_lines.push(line.raw.clone());
                self.pos += 1;
                continue;
            }
            if line.indent <= parent_indent {
                break;
            }
            let indent = *block_indent.get_or_insert(line.indent);
            if line.indent < indent {
                break;
            }
            collected.push(line.raw[indent..].to_owned());
            raw_lines.push(line.raw.clone());
            self.pos += 1;
        }
        while collected.last().is_some_and(String::is_empty) {
            collected.pop();
            raw_lines.pop();
        }
        let value = if folded {
            fold_block_lines(&collected, strip)
        } else {
            literal_block(&collected, strip)
        };
        Ok(Node {
            span: raw_lines.join("\n"),
            kind: NodeKind::Scalar(value),
        })
    }
}

/// Whether a line's content opens a block sequence item.
fn is_dash(content: &str) -> bool {
    content == "-" || content.starts_with("- ")
}

/// The text after a sequence dash, empty for a bare dash.
fn dash_text(content: &str) -> &str {
    content.strip_prefix("- ").unwrap_or("")
}

/// Split a line at the comment a plain scalar may carry, the first
/// hash standing at the start or after a space. Returns the text
/// before the comment and the comment itself, if any.
fn split_comment(text: &str) -> (&str, Option<&str>) {
    let bytes = text.as_bytes();
    for index in 0..bytes.len() {
        if bytes[index] == b'#' && (index == 0 || bytes[index - 1] == b' ') {
            return (&text[..index], Some(&text[index..]));
        }
    }
    (text, None)
}

/// Split a mapping entry line into its key and the text after its
/// colon, when the line is an entry. A quoted key is decoded, a
/// plain key ends at the first colon followed by a space or the
/// end of the line, and a comment before any colon means the line
/// carries no entry at all.
fn split_key(content: &str) -> Option<(String, String)> {
    let content = content.trim_end();
    let first = content.chars().next()?;
    if first == '"' || first == '\'' {
        let (key, end) = scan_quoted(content, first, 0).ok()??;
        let rest = content[end..].strip_prefix(':')?;
        if rest.is_empty() {
            return Some((key, String::new()));
        }
        let rest = rest.strip_prefix(' ')?;
        return Some((key, rest.to_owned()));
    }
    let bytes = content.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b':' if index + 1 == bytes.len() || bytes[index + 1] == b' ' => {
                let key = content[..index].trim();
                if key.is_empty() || key.starts_with('#') {
                    return None;
                }
                let rest = if index + 1 == bytes.len() {
                    ""
                } else {
                    &content[index + 2..]
                };
                return Some((key.to_owned(), rest.to_owned()));
            }
            b'#' if index > 0 && bytes[index - 1] == b' ' => return None,
            _ => {}
        }
        index += 1;
    }
    None
}

/// Scan a quoted scalar at the start of `text`. Returns the decoded
/// value and the index just past the closing quote, `None` when the
/// quote never closes in the text given, and an error when an
/// escape names nothing the subset carries. Line breaks inside the
/// scalar fold as YAML folds them before escapes resolve.
fn scan_quoted(text: &str, quote: char, number: usize) -> Result<Option<(String, usize)>, String> {
    let mut index = quote.len_utf8();
    let bytes = text.as_bytes();
    while index < bytes.len() {
        let ch = text[index..].chars().next().expect("char boundary");
        if quote == '"' && ch == '\\' {
            let next = text[index + 1..].chars().next().map_or(0, char::len_utf8);
            index += 1 + next;
            continue;
        }
        if ch == quote {
            if quote == '\'' && bytes.get(index + 1) == Some(&b'\'') {
                index += 2;
                continue;
            }
            let raw = &text[quote.len_utf8()..index];
            let dropped;
            let raw = if quote == '"' {
                dropped = drop_escaped_breaks(raw);
                dropped.as_str()
            } else {
                raw
            };
            let folded = fold_breaks(raw);
            let value = if quote == '\'' {
                folded.replace("''", "'")
            } else {
                resolve_escapes(&folded, number)?
            };
            return Ok(Some((value, index + quote.len_utf8())));
        }
        index += ch.len_utf8();
    }
    Ok(None)
}

/// Drop the escaped line breaks from a double-quoted scalar's raw
/// text, before its breaks fold. A backslash standing immediately
/// before a break escapes the break, which then contributes
/// nothing, not even the space a folded break stands for, and the
/// continuation line's indentation falls away with it. A backslash
/// before anything else stands as written, in its pair, for the
/// escape resolution that follows the folding.
fn drop_escaped_breaks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('\n') => {
                for next in chars.by_ref() {
                    if next != ' ' && next != '\t' {
                        out.push(next);
                        break;
                    }
                }
            }
            Some(other) => {
                out.push(ch);
                out.push(other);
            }
            None => out.push(ch),
        }
    }
    out
}

/// Fold the line breaks inside a quoted scalar as YAML folds them.
/// A single break folds to a space, each further break stands as
/// one line break, a leading break is free, trailing breaks fall
/// away before the closing quote, and the whitespace around a
/// break, the trailing spaces of one line and the indentation of
/// the next, folds away with it.
fn fold_breaks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut breaks = 0usize;
    let mut spaces = 0usize;
    let mut started = false;
    for ch in text.chars() {
        match ch {
            '\n' => {
                breaks += 1;
                spaces = 0;
            }
            ' ' if breaks > 0 => {}
            ' ' => {
                spaces += 1;
            }
            _ => {
                if breaks == 1 && started {
                    out.push(' ');
                } else if breaks > 1 {
                    out.push_str(&"\n".repeat(breaks - 1));
                } else if breaks == 0 {
                    out.push_str(&" ".repeat(spaces));
                }
                breaks = 0;
                spaces = 0;
                started = true;
                out.push(ch);
            }
        }
    }
    out
}

/// Resolve the escapes of a double-quoted scalar, the common set
/// and the hex forms. An escape outside the set is refused by name
/// rather than guessed at.
fn resolve_escapes(text: &str, number: usize) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(esc) = chars.next() else {
            return Err(format!(
                "line {number} carries a trailing backslash in a quoted scalar"
            ));
        };
        match esc {
            '0' => out.push('\0'),
            'a' => out.push('\u{7}'),
            'b' => out.push('\u{8}'),
            't' | '\t' => out.push('\t'),
            'n' => out.push('\n'),
            'v' => out.push('\u{b}'),
            'f' => out.push('\u{c}'),
            'r' => out.push('\r'),
            'e' => out.push('\u{1b}'),
            '"' => out.push('"'),
            '/' => out.push('/'),
            '\\' => out.push('\\'),
            ' ' => out.push(' '),
            'x' | 'u' | 'U' => {
                let digits = match esc {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let mut value: u32 = 0;
                for _ in 0..digits {
                    let Some(digit_char) = chars.next() else {
                        return Err(format!(
                            "line {number} carries a short hex escape in a quoted scalar"
                        ));
                    };
                    let Some(digit) = digit_char.to_digit(16) else {
                        return Err(format!(
                            "line {number} carries a hex escape with a non-hex digit"
                        ));
                    };
                    value = value * 16 + digit;
                }
                let Some(decoded) = char::from_u32(value) else {
                    return Err(format!(
                        "line {number} carries an escape naming no character"
                    ));
                };
                out.push(decoded);
            }
            other => {
                return Err(format!(
                    "line {number} carries the escape \\{other}, which is outside the subset"
                ));
            }
        }
    }
    Ok(out)
}

/// The value of a folded block scalar's lines. Single breaks fold
/// to spaces, except the breaks standing next to a more-indented
/// line, which YAML's folded style keeps as breaks; blank lines
/// stand as line breaks, and clip chomping adds the one trailing
/// break strip chomping withholds. A line is more-indented when it
/// keeps leading spaces after the block's own indent is stripped.
fn fold_block_lines(lines: &[String], strip: bool) -> String {
    let mut out = String::new();
    let mut breaks = 0usize;
    let mut started = false;
    let mut previous_more_indented = false;
    for line in lines {
        if line.is_empty() {
            breaks += 1;
            continue;
        }
        let more_indented = line.starts_with(' ');
        if started {
            if breaks > 0 {
                out.push_str(&"\n".repeat(breaks));
            } else if more_indented || previous_more_indented {
                out.push('\n');
            } else {
                out.push(' ');
            }
        } else if breaks > 0 {
            out.push_str(&"\n".repeat(breaks));
        }
        breaks = 0;
        started = true;
        previous_more_indented = more_indented;
        out.push_str(line);
    }
    if !strip && started {
        out.push('\n');
    }
    out
}

/// The value of a literal block scalar's lines, joined as written,
/// with clip chomping's one trailing break.
fn literal_block(lines: &[String], strip: bool) -> String {
    let mut joined = lines.join("\n");
    if !strip && !joined.is_empty() {
        joined.push('\n');
    }
    joined
}

/// A plain scalar's node, the reader's one classification of a
/// plain scalar's text. A plain scalar whose whole text is one
/// of YAML's null tokens, `null` or the tilde, is the null an
/// empty value carries, produced as the very node an empty
/// value produces, so every null rule in both importers takes
/// it as it takes an empty value. Any other plain scalar stands
/// as its decoded text with its source span. A quoted scalar
/// never reaches this classification, and a block scalar's
/// content is text however it reads, so both keep the words
/// `null` and the tilde as the text they are.
fn plain_scalar(value: String, span: String) -> Node {
    if value == "null" || value == "~" {
        Node::scalar(String::new(), String::new())
    } else {
        Node {
            span,
            kind: NodeKind::Scalar(value),
        }
    }
}

/// Parse a flow sequence, the one flow collection the subset
/// carries beyond the empty forms. Items are scalars or nested
/// flow sequences, and a quoted scalar must close on the same
/// line, flow style having no continuation lines in this subset.
/// The sequence stands at nesting depth `depth`, under the same
/// bound the block reader carries.
fn flow_sequence(text: &str, number: usize, depth: usize) -> Result<Node, String> {
    if depth > MAX_YAML_DEPTH {
        return Err(format!("the document nests past {MAX_YAML_DEPTH} levels"));
    }
    let Some((inner, end)) = scan_flow(text) else {
        return Err(format!(
            "line {number} carries a flow sequence that never closes"
        ));
    };
    let trailing = text[end..].trim();
    if !trailing.is_empty() && !trailing.starts_with('#') {
        return Err(format!("line {number} carries text after a flow sequence"));
    }
    let mut items = Vec::new();
    for part in split_flow(inner) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        items.push(flow_value(part, number, depth + 1)?);
    }
    Ok(Node {
        span: text[..end].to_owned(),
        kind: NodeKind::List(items),
    })
}

/// Find the extent of the flow collection opening at the start of
/// `text`, honouring quoted scalars and nesting. Returns the inner
/// text and the index just past the closing bracket, or `None`
/// when the collection never closes on this line.
fn scan_flow(text: &str) -> Option<(&str, usize)> {
    let mut depth = 0usize;
    let mut index = 0usize;
    let bytes = text.as_bytes();
    while index < bytes.len() {
        match bytes[index] {
            b'[' | b'{' => {
                depth += 1;
                index += 1;
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                index += 1;
                if depth == 0 {
                    return Some((&text[1..index - 1], index));
                }
            }
            b'"' | b'\'' => {
                index = skip_flow_quoted(text, index)?;
            }
            _ => {
                index += 1;
            }
        }
    }
    None
}

/// Split flow collection text at its top-level commas, honouring
/// quoted scalars and nesting.
fn split_flow(inner: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut index = 0usize;
    let bytes = inner.as_bytes();
    while index < bytes.len() {
        match bytes[index] {
            b'[' | b'{' => {
                depth += 1;
                index += 1;
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                index += 1;
            }
            b'"' | b'\'' => match skip_flow_quoted(inner, index) {
                Some(next) => index = next,
                None => index = bytes.len(),
            },
            b',' if depth == 0 => {
                parts.push(&inner[start..index]);
                index += 1;
                start = index;
            }
            _ => {
                index += 1;
            }
        }
    }
    parts.push(&inner[start..]);
    parts
}

/// Advance past the quoted scalar opening at `index`, honouring
/// the doubled quote of the single form and the backslash escapes
/// of the double form. Returns `None` when it never closes.
fn skip_flow_quoted(text: &str, index: usize) -> Option<usize> {
    let quote = text.as_bytes()[index];
    let mut index = index + 1;
    let bytes = text.as_bytes();
    while index < bytes.len() {
        match bytes[index] {
            b'\\' if quote == b'"' => {
                index += 2;
            }
            b'\'' if quote == b'\'' && bytes.get(index + 1) == Some(&b'\'') => {
                index += 2;
            }
            ch if ch == quote => {
                return Some(index + 1);
            }
            _ => {
                index += 1;
            }
        }
    }
    None
}

/// Parse one item of a flow sequence, a scalar or a nested flow
/// sequence, under the same refusals as a standing inline value.
fn flow_value(text: &str, number: usize, depth: usize) -> Result<Node, String> {
    let text = text.trim();
    let Some(first) = text.chars().next() else {
        return Ok(Node::scalar(String::new(), String::new()));
    };
    match first {
        '[' => flow_sequence(text, number, depth),
        '{' => {
            if text == "{}" {
                Ok(Node {
                    span: "{}".to_owned(),
                    kind: NodeKind::Map(Vec::new()),
                })
            } else {
                Err(format!(
                    "line {number} carries a flow mapping, which is outside the subset"
                ))
            }
        }
        '"' | '\'' => {
            let Some((value, end)) = scan_quoted(text, first, number)? else {
                return Err(format!(
                    "line {number} carries a quoted scalar that never closes"
                ));
            };
            if end != text.len() {
                return Err(format!("line {number} carries text after a quoted scalar"));
            }
            Ok(Node {
                span: text.to_owned(),
                kind: NodeKind::Scalar(value),
            })
        }
        '&' => Err(format!(
            "line {number} carries an anchor, which is outside the subset"
        )),
        '*' => Err(format!(
            "line {number} carries an alias, which is outside the subset"
        )),
        '!' => Err(format!(
            "line {number} carries a tag, which is outside the subset"
        )),
        _ => {
            let (head, _) = split_comment(text);
            Ok(plain_scalar(head.trim().to_owned(), text.to_owned()))
        }
    }
}

// ---------------------------------------------------------------------
// Shape dispatch, model extraction and carriage validation.
//
// Validation is structural carriage, not grading. The importer
// checks what faithful rendering and the bundle's safety require,
// and a document failing any check is refused whole. Expression
// text is carried verbatim and never parsed or evaluated.
// ---------------------------------------------------------------------

/// The document shape, dispatched by shape first, which decides
/// the governing version, the extension area and its data form,
/// and the expression rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// The wrapped released shape, root `semantic_model` key.
    Released,
    /// The flat current shape, version 0.3.0.dev0.
    Current,
    /// The flat earlier shape, version 0.2.0.dev0.
    EarlierFlat,
}

impl Shape {
    /// The governing version recorded for the shape.
    fn version(self) -> &'static str {
        match self {
            Shape::Released => "0.1.1",
            Shape::Current => "0.3.0.dev0",
            Shape::EarlierFlat => "0.2.0.dev0",
        }
    }

    /// The extension area key the shape reads.
    fn extension_key(self) -> &'static str {
        match self {
            Shape::Released | Shape::EarlierFlat => "custom_extensions",
            Shape::Current => "nonportable_extensions",
        }
    }

    /// Whether the shape carries extension data as an object
    /// rather than as a JSON string.
    fn object_data(self) -> bool {
        matches!(self, Shape::Current)
    }
}

/// A semantic model, extracted and validated.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    /// The model's name.
    name: String,
    /// The model's description, when the document gives one.
    description: Option<String>,
    /// The model's AI context, when the document gives one.
    ai_context: Option<AiContext>,
    /// The model's datasets, in document order.
    datasets: Vec<Dataset>,
    /// The model's relationships, in document order.
    relationships: Vec<Relationship>,
    /// The model's own metrics, in document order.
    metrics: Vec<Metric>,
    /// The model's extension entries, in document order.
    extensions: Vec<Extension>,
}

/// One dataset of a model.
#[derive(Debug, Clone, PartialEq)]
struct Dataset {
    /// The dataset's name.
    name: String,
    /// The dataset's source, as the document names it.
    source: String,
    /// The dataset's description, when given.
    description: Option<String>,
    /// The dataset's AI context, when given.
    ai_context: Option<AiContext>,
    /// The dataset's primary key field names.
    primary_key: Vec<String>,
    /// The dataset's unique keys, each a list of field names.
    unique_keys: Vec<Vec<String>>,
    /// The dataset's fields, in document order.
    fields: Vec<Field>,
    /// The dataset's metrics, in document order.
    metrics: Vec<Metric>,
    /// The dataset's extension entries, in document order.
    extensions: Vec<Extension>,
}

/// One field of a dataset.
#[derive(Debug, Clone, PartialEq)]
struct Field {
    /// The field's name.
    name: String,
    /// The field's expression.
    expression: Expression,
    /// The field's datatype, when given.
    datatype: Option<String>,
    /// The field's label, when given.
    label: Option<String>,
    /// The field's dimension, pre-rendered as one line of text,
    /// when given.
    dimension: Option<String>,
    /// The field's description, when given.
    description: Option<String>,
    /// The field's AI context, when given.
    ai_context: Option<AiContext>,
    /// The field's extension entries, in document order.
    extensions: Vec<Extension>,
}

/// One metric, dataset-scoped or model-scoped.
#[derive(Debug, Clone, PartialEq)]
struct Metric {
    /// The metric's name.
    name: String,
    /// The metric's expression.
    expression: Expression,
    /// The metric's datatype, when given.
    datatype: Option<String>,
    /// The metric's description, when given.
    description: Option<String>,
    /// The metric's AI context, when given.
    ai_context: Option<AiContext>,
    /// The metric's extension entries, in document order.
    extensions: Vec<Extension>,
}

/// One relationship between two datasets of a model.
#[derive(Debug, Clone, PartialEq)]
struct Relationship {
    /// The relationship's name.
    name: String,
    /// The dataset the relationship runs from.
    from: String,
    /// The dataset the relationship runs to.
    to: String,
    /// The columns on the from dataset.
    from_columns: Vec<String>,
    /// The columns on the to dataset.
    to_columns: Vec<String>,
    /// The relationship's description, when given.
    description: Option<String>,
    /// The relationship's AI context, when given.
    ai_context: Option<AiContext>,
    /// The relationship's extension entries, in document order.
    extensions: Vec<Extension>,
}

/// An expression, carried verbatim. The sql form and the dialect
/// list are both optional at this level; the shape's rule, checked
/// at extraction, requires the combination the shape allows.
#[derive(Debug, Clone, PartialEq)]
struct Expression {
    /// The sql form, when the document gives one.
    sql: Option<String>,
    /// The dialect forms, dialect name and expression text, in
    /// document order.
    dialects: Vec<(String, String)>,
}

/// One extension entry. The data is not decoded; its exact source
/// span is what renders, under the specification's preservation
/// duty.
#[derive(Debug, Clone, PartialEq)]
struct Extension {
    /// The vendor name.
    vendor: String,
    /// The exact source span of the entry's data value.
    data_span: String,
    /// Whether the data stands in the object form, which renders
    /// in a fenced block, rather than the string form.
    object_form: bool,
}

/// An AI context value, a plain string or a mapping whose values
/// render generically.
#[derive(Debug, Clone, PartialEq)]
enum AiContext {
    /// A plain string context.
    Text(String),
    /// A mapping context, entries in document order.
    Entries(Vec<(String, AiValue)>),
}

/// One value inside an AI context mapping.
#[derive(Debug, Clone, PartialEq)]
enum AiValue {
    /// A scalar value.
    Text(String),
    /// A list of scalars.
    Items(Vec<String>),
    /// Any other shape, rendered from its source span.
    Raw(String),
}

/// An ontology document's ontology, extracted and validated.
/// The ontology family's unit: one document carries exactly one
/// ontology, under its root name.
#[derive(Debug, Clone, PartialEq)]
struct Ontology {
    /// The version the document declares, one of the two labels
    /// the ontology path accepts.
    version: String,
    /// The ontology's name, its identity.
    name: String,
    /// The ontology's description, when the document gives one.
    description: Option<String>,
    /// The ontology's AI context, when the document gives one.
    ai_context: Option<AiContext>,
    /// The ontology's requires expressions, carried verbatim.
    requires: Vec<String>,
    /// The namespace prefixes, prefix and IRI, in document order.
    prefixes: Vec<(String, String)>,
    /// The ontology's concepts, in document order.
    concepts: Vec<OntologyConcept>,
    /// The number of embedded ontology mappings the document
    /// carries. Their content is never extracted; the stored
    /// copy preserves it and the rendering counts it.
    mappings_count: usize,
    /// The exact source span of the ontology's annotations, when
    /// the document gives any. Annotations are an open object
    /// the specification does not interpret, so the span is what
    /// renders, as extension data renders.
    annotations: Option<String>,
}

/// The kind of an ontology concept, the schema's closed type
/// enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConceptKind {
    /// A real-world concept that must be referenced using other
    /// information.
    EntityType,
    /// A datatype with additional semantics.
    ValueType,
}

impl ConceptKind {
    /// The schema's token for the kind.
    fn as_str(self) -> &'static str {
        match self {
            ConceptKind::EntityType => "EntityType",
            ConceptKind::ValueType => "ValueType",
        }
    }
}

/// One concept of an ontology.
#[derive(Debug, Clone, PartialEq)]
struct OntologyConcept {
    /// The concept's name.
    name: String,
    /// The concept's kind.
    kind: ConceptKind,
    /// The concept's description, when given.
    description: Option<String>,
    /// The names the concept extends, in document order.
    extends: Vec<String>,
    /// The concept's `derived_by` expressions, carried verbatim.
    derived_by: Vec<String>,
    /// The names of the concept's own relationships named as its
    /// preferred identifiers.
    identify_by: Vec<String>,
    /// The concept's requires expressions, carried verbatim.
    requires: Vec<String>,
    /// The concept's relationships, in document order.
    relationships: Vec<OntologyRelationship>,
    /// The concept's global identifier, a full IRI or a `QName`,
    /// when given.
    iri: Option<String>,
    /// The exact source span of the concept's annotations, when
    /// given.
    annotations: Option<String>,
}

/// One relationship of an ontology concept.
#[derive(Debug, Clone, PartialEq)]
struct OntologyRelationship {
    /// The relationship's name.
    name: String,
    /// The relationship's description, when given.
    description: Option<String>,
    /// The relationship's additional roles, in document order.
    /// The first role of a relationship is always its containing
    /// concept, which the document never lists.
    roles: Vec<OntologyRole>,
    /// The relationship's multiplicity token, when given.
    multiplicity: Option<String>,
    /// The relationship's `derived_by` expressions, verbatim.
    derived_by: Vec<String>,
    /// The relationship's requires expressions, verbatim.
    requires: Vec<String>,
    /// The natural language expressions that verbalize the
    /// relationship.
    verbalizes: Vec<String>,
    /// The relationship's global identifier, when given.
    iri: Option<String>,
    /// The exact source span of the relationship's annotations,
    /// when given.
    annotations: Option<String>,
}

/// One additional role in an ontology relationship.
#[derive(Debug, Clone, PartialEq)]
struct OntologyRole {
    /// The name of the concept playing the role.
    concept: String,
    /// The role's own name, given when one concept plays two
    /// roles in the same relationship.
    name: Option<String>,
    /// The exact source span of the role's annotations, when
    /// given.
    annotations: Option<String>,
}

/// Refuse a name carrying a separator character, because names
/// render inside authored lines and print in command output. The
/// set is the crate's shared `SEPARATOR_CHARS`, the same set the
/// re-verification queue refuses in its paths.
pub(crate) fn check_name(name: &str, what: &str) -> Result<(), String> {
    if name.chars().any(|ch| SEPARATOR_CHARS.contains(&ch)) {
        return Err(format!(
            "the {what} {name} carries a separator character, which a name in the bundle cannot carry"
        ));
    }
    Ok(())
}

/// The entries of a node that must be a mapping.
pub(crate) fn entries_of<'a>(node: &'a Node, what: &str) -> Result<&'a [(String, Node)], String> {
    node.as_map()
        .ok_or_else(|| format!("{what} is not a mapping"))
}

/// An optional string field of a mapping, refused when the value
/// stands in any other shape.
fn optional_text(
    entries: &[(String, Node)],
    key: &str,
    what: &str,
) -> Result<Option<String>, String> {
    match child(entries, key) {
        None => Ok(None),
        Some(node) => match node.as_scalar() {
            Some(text) => Ok(Some(text.to_owned())),
            None => Err(format!("{what} carries a {key} that is not a string")),
        },
    }
}

/// A required non-empty string field of a mapping.
fn required_text(entries: &[(String, Node)], key: &str, what: &str) -> Result<String, String> {
    optional_text(entries, key, what)?
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("{what} carries no {key}"))
}

/// A list of strings, refused when the node is not a list or any
/// entry is not a string.
fn text_list(node: &Node, what: &str) -> Result<Vec<String>, String> {
    let Some(items) = node.as_list() else {
        return Err(format!("{what} is not a list"));
    };
    items
        .iter()
        .map(|item| {
            item.as_scalar()
                .map(str::to_owned)
                .ok_or_else(|| format!("{what} carries an entry that is not a string"))
        })
        .collect()
}

/// An optional list of strings under a key.
fn optional_text_list(
    entries: &[(String, Node)],
    key: &str,
    what: &str,
) -> Result<Vec<String>, String> {
    match child(entries, key) {
        None => Ok(Vec::new()),
        Some(node) => text_list(node, what),
    }
}

/// A parsed document, the family dispatch's result: a semantic
/// model document's models under their shape, or an ontology
/// document's ontology.
enum ParsedDocument {
    /// A semantic model document, wrapped or flat.
    Semantic {
        /// The governing shape.
        shape: Shape,
        /// The document's models, in document order.
        models: Vec<Model>,
    },
    /// An ontology document.
    Ontology {
        /// The document's ontology.
        ontology: Ontology,
    },
}

/// Parse a document into its family and its units, dispatching
/// on the root member first and validating carriage as
/// extraction proceeds. The dispatch never reads the version
/// string: a root `semantic_model` key takes the wrapped
/// released path, a root `ontology` key with no `datasets`
/// beside it takes the ontology path, and the flat semantic
/// path stands behind them. A document carrying both `ontology`
/// and `datasets` stands valid under neither Apache root schema
/// and refuses as its own case, and a mapping document refuses
/// as its own case rather than as a malformed ontology.
fn parse_family(document: &str) -> Result<ParsedDocument, String> {
    let root = parse_yaml(document)?;
    if root.as_map().is_none() {
        return Err("the document's root is not a mapping".to_owned());
    }
    if root.get("semantic_model").is_some() && root.get("ontology").is_some() {
        return Err(
            "the document carries both a semantic_model member and an ontology member, and no OSI document shape carries both"
                .to_owned(),
        );
    }
    if root.get("semantic_model").is_some() {
        let (shape, models) = parse_semantic_models(&root)?;
        return Ok(ParsedDocument::Semantic { shape, models });
    }
    if root.get("concept_mappings").is_some()
        && root.get("ontology_ref").is_some()
        && root.get("semantic_model_ref").is_some()
    {
        return Err(
            "the document carries concept_mappings with ontology_ref and semantic_model_ref, and it is a mapping document, which this import does not carry"
                .to_owned(),
        );
    }
    let has_ontology = root.get("ontology").is_some();
    let has_datasets = root.get("datasets").is_some();
    if has_ontology && has_datasets {
        return Err(
            "the document carries both an ontology member and a datasets member, and no OSI document shape carries both"
                .to_owned(),
        );
    }
    if has_ontology {
        let ontology = extract_ontology(&root)?;
        return Ok(ParsedDocument::Ontology { ontology });
    }
    let (shape, models) = parse_semantic_models(&root)?;
    Ok(ParsedDocument::Semantic { shape, models })
}

/// Parse the semantic model family from a parsed root, the
/// wrapped released shape when a `semantic_model` key stands
/// and the flat shapes behind their version dispatch.
fn parse_semantic_models(root: &Node) -> Result<(Shape, Vec<Model>), String> {
    if let Some(models_node) = root.get("semantic_model") {
        let shape = Shape::Released;
        let Some(items) = models_node.as_list() else {
            return Err("the document's semantic_model is not an array".to_owned());
        };
        if items.is_empty() {
            return Err(
                "the document's semantic_model array is empty, and an empty array carries no model"
                    .to_owned(),
            );
        }
        let mut models = Vec::new();
        for item in items {
            let model = extract_model(item, shape)?;
            if models
                .iter()
                .any(|standing: &Model| standing.name == model.name)
            {
                return Err(format!(
                    "the document carries two models named {}",
                    model.name
                ));
            }
            models.push(model);
        }
        return Ok((shape, models));
    }
    let Some(version_node) = root.get("version") else {
        return Err("the flat document declares no version".to_owned());
    };
    let Some(version) = version_node.as_scalar() else {
        return Err("the flat document declares a version that is not a string".to_owned());
    };
    let shape = match version {
        "0.3.0.dev0" => Shape::Current,
        "0.2.0.dev0" => Shape::EarlierFlat,
        "0.1.1" => {
            return Err(
                "the document declares version 0.1.1 in the flat shape, and the released shape wraps its models in a semantic_model array"
                    .to_owned(),
            );
        }
        other => {
            return Err(format!(
                "the document declares OSI version {other}, which this import does not carry"
            ));
        }
    };
    let model = extract_model(root, shape)?;
    Ok((shape, vec![model]))
}

/// Extract and validate one model from its node.
fn extract_model(node: &Node, shape: Shape) -> Result<Model, String> {
    let entries = entries_of(node, "a semantic model")?;
    let name = required_text(entries, "name", "the semantic model")?;
    check_name(&name, "model name")?;
    let description =
        optional_text(entries, "description", "the model")?.filter(|text| !text.is_empty());
    let ai_context = extract_ai_context(entries, "the model")?;
    let Some(datasets_node) = child(entries, "datasets") else {
        return Err(format!("the model {name} carries no datasets"));
    };
    let Some(dataset_nodes) = datasets_node.as_list() else {
        return Err(format!("the datasets of the model {name} are not a list"));
    };
    if dataset_nodes.is_empty() {
        return Err(format!("the model {name} carries no datasets"));
    }
    let mut datasets = Vec::new();
    for dataset_node in dataset_nodes {
        datasets.push(extract_dataset(dataset_node, shape)?);
    }
    let mut relationships = Vec::new();
    if let Some(node) = child(entries, "relationships") {
        let Some(items) = node.as_list() else {
            return Err(format!(
                "the relationships of the model {name} are not a list"
            ));
        };
        for item in items {
            relationships.push(extract_relationship(item, shape)?);
        }
    }
    let mut metrics = Vec::new();
    if let Some(node) = child(entries, "metrics") {
        let Some(items) = node.as_list() else {
            return Err(format!("the metrics of the model {name} are not a list"));
        };
        for item in items {
            metrics.push(extract_metric(item, shape, &format!("the model {name}"))?);
        }
    }
    let extensions = extract_extensions(entries, shape, &format!("the model {name}"))?;
    let model = Model {
        name,
        description,
        ai_context,
        datasets,
        relationships,
        metrics,
        extensions,
    };
    validate_model(&model, shape)?;
    Ok(model)
}

/// Extract one dataset from its node.
fn extract_dataset(node: &Node, shape: Shape) -> Result<Dataset, String> {
    let entries = entries_of(node, "a dataset")?;
    let name = required_text(entries, "name", "a dataset")?;
    check_name(&name, "dataset name")?;
    let owner = format!("dataset {name}");
    let source = required_text(entries, "source", &owner)?;
    check_name(&source, "dataset source")?;
    let description = optional_text(entries, "description", &owner)?;
    let ai_context = extract_ai_context(entries, &owner)?;
    let primary_key = optional_text_list(entries, "primary_key", &owner)?;
    for key in &primary_key {
        check_name(key, "primary key entry")?;
    }
    let mut unique_keys = Vec::new();
    if let Some(node) = child(entries, "unique_keys") {
        let Some(groups) = node.as_list() else {
            return Err(format!("the unique_keys of {owner} are not a list"));
        };
        for group in groups {
            let keys = text_list(group, &format!("a unique key of {owner}"))?;
            for key in &keys {
                check_name(key, "unique key entry")?;
            }
            unique_keys.push(keys);
        }
    }
    let mut fields = Vec::new();
    if let Some(node) = child(entries, "fields") {
        let Some(items) = node.as_list() else {
            return Err(format!("the fields of {owner} are not a list"));
        };
        for item in items {
            fields.push(extract_field(item, shape, &name)?);
        }
    }
    let mut metrics = Vec::new();
    if let Some(node) = child(entries, "metrics") {
        let Some(items) = node.as_list() else {
            return Err(format!("the metrics of {owner} are not a list"));
        };
        for item in items {
            metrics.push(extract_metric(item, shape, &owner)?);
        }
    }
    let extensions = extract_extensions(entries, shape, &owner)?;
    Ok(Dataset {
        name,
        source,
        description,
        ai_context,
        primary_key,
        unique_keys,
        fields,
        metrics,
        extensions,
    })
}

/// Extract one field from its node.
fn extract_field(node: &Node, shape: Shape, dataset_name: &str) -> Result<Field, String> {
    let entries = entries_of(node, "a field")?;
    let name = required_text(entries, "name", "a field")?;
    check_name(&name, "field name")?;
    let owner = format!("field {name} in dataset {dataset_name}");
    let Some(expression_node) = child(entries, "expression") else {
        return Err(format!("{owner} carries no expression"));
    };
    let expression = extract_expression(expression_node, shape, &owner)?;
    let datatype = optional_text(entries, "datatype", &owner)?;
    let label = optional_text(entries, "label", &owner)?;
    let dimension = child(entries, "dimension").map(extract_dimension);
    let description = optional_text(entries, "description", &owner)?;
    let ai_context = extract_ai_context(entries, &owner)?;
    let extensions = extract_extensions(entries, shape, &owner)?;
    Ok(Field {
        name,
        expression,
        datatype,
        label,
        dimension,
        description,
        ai_context,
        extensions,
    })
}

/// Extract one metric from its node. `owner` names the dataset or
/// model the metric stands in, for refusal messages.
fn extract_metric(node: &Node, shape: Shape, owner: &str) -> Result<Metric, String> {
    let entries = entries_of(node, "a metric")?;
    let name = required_text(entries, "name", "a metric")?;
    check_name(&name, "metric name")?;
    let metric_owner = format!("metric {name} in {owner}");
    let Some(expression_node) = child(entries, "expression") else {
        return Err(format!("{metric_owner} carries no expression"));
    };
    let expression = extract_expression(expression_node, shape, &metric_owner)?;
    let datatype = optional_text(entries, "datatype", &metric_owner)?;
    let description = optional_text(entries, "description", &metric_owner)?;
    let ai_context = extract_ai_context(entries, &metric_owner)?;
    let extensions = extract_extensions(entries, shape, &metric_owner)?;
    Ok(Metric {
        name,
        expression,
        datatype,
        description,
        ai_context,
        extensions,
    })
}

/// Extract one relationship from its node.
fn extract_relationship(node: &Node, shape: Shape) -> Result<Relationship, String> {
    let entries = entries_of(node, "a relationship")?;
    let name = required_text(entries, "name", "a relationship")?;
    check_name(&name, "relationship name")?;
    let owner = format!("relationship {name}");
    let from = required_text(entries, "from", &owner)?;
    let to = required_text(entries, "to", &owner)?;
    let from_columns = extract_columns(entries, "from_columns", &owner)?;
    let to_columns = extract_columns(entries, "to_columns", &owner)?;
    let description = optional_text(entries, "description", &owner)?;
    let ai_context = extract_ai_context(entries, &owner)?;
    let extensions = extract_extensions(entries, shape, &owner)?;
    Ok(Relationship {
        name,
        from,
        to,
        from_columns,
        to_columns,
        description,
        ai_context,
        extensions,
    })
}

/// Extract one required column array of a relationship, refused
/// when absent, not a list of strings, or empty.
fn extract_columns(
    entries: &[(String, Node)],
    key: &str,
    owner: &str,
) -> Result<Vec<String>, String> {
    let Some(node) = child(entries, key) else {
        return Err(format!("{owner} carries no {key}"));
    };
    let columns = text_list(node, &format!("the {key} of {owner}"))?;
    if columns.is_empty() {
        return Err(format!("{owner} carries no {key}"));
    }
    for column in &columns {
        check_name(column, "column name")?;
    }
    Ok(columns)
}

/// Extract an expression, enforcing the shape's own rule, the
/// current shape requiring a sql form or at least one dialect and
/// the earlier shapes requiring at least one dialect entry
/// carrying its dialect and expression keys. An sql value that is
/// empty text is no sql form, as a required field's empty text is
/// no value. The text is carried verbatim and never parsed.
fn extract_expression(node: &Node, shape: Shape, owner: &str) -> Result<Expression, String> {
    let what = format!("the expression of {owner}");
    let entries = entries_of(node, &what)?;
    let sql = optional_text(entries, "sql", &what)?.filter(|text| !text.is_empty());
    let mut dialects = Vec::new();
    if let Some(node) = child(entries, "dialects") {
        let Some(items) = node.as_list() else {
            return Err(format!("the dialects of {what} are not a list"));
        };
        for item in items {
            let item_entries = entries_of(item, "a dialect entry")?;
            let dialect = required_text(item_entries, "dialect", "a dialect entry")?;
            check_name(&dialect, "dialect name")?;
            let text = required_text(item_entries, "expression", "a dialect entry")?;
            dialects.push((dialect, text));
        }
    }
    match shape {
        Shape::Current => {
            if sql.is_none() && dialects.is_empty() {
                return Err(format!("{what} carries neither a sql form nor any dialect"));
            }
        }
        Shape::Released | Shape::EarlierFlat => {
            if dialects.is_empty() {
                return Err(format!(
                    "{what} carries no dialect entry, and this shape writes expressions as dialect lists"
                ));
            }
        }
    }
    Ok(Expression { sql, dialects })
}

/// Extract an AI context from its key in a mapping, a plain string
/// or a mapping whose values render generically. Keys are names
/// for rendering purposes and pass the separator check.
fn extract_ai_context(
    entries: &[(String, Node)],
    owner: &str,
) -> Result<Option<AiContext>, String> {
    let Some(node) = child(entries, "ai_context") else {
        return Ok(None);
    };
    if matches!(&node.kind, NodeKind::Scalar(text) if text.is_empty()) && node.span.is_empty() {
        return Ok(None);
    }
    match &node.kind {
        NodeKind::Scalar(text) => Ok(Some(AiContext::Text(text.clone()))),
        NodeKind::Map(entries) => {
            let mut out = Vec::new();
            for (key, value) in entries {
                check_name(key, "ai_context key")?;
                if matches!(&value.kind, NodeKind::Scalar(text) if text.is_empty())
                    && value.span.is_empty()
                {
                    continue;
                }
                let value = match &value.kind {
                    NodeKind::Scalar(text) => AiValue::Text(text.clone()),
                    NodeKind::List(items) => extract_ai_items(items, value),
                    NodeKind::Map(_) => AiValue::Raw(value.span.clone()),
                };
                out.push((key.clone(), value));
            }
            Ok(Some(AiContext::Entries(out)))
        }
        NodeKind::List(_) => Err(format!(
            "{owner} carries an ai_context that is neither a string nor a mapping"
        )),
    }
}

/// An AI context list value, its items when every item is a
/// scalar and its source span otherwise.
fn extract_ai_items(items: &[Node], node: &Node) -> AiValue {
    let mut texts = Vec::new();
    for item in items {
        match item.as_scalar() {
            Some(text) => texts.push(text.to_owned()),
            None => return AiValue::Raw(node.span.clone()),
        }
    }
    AiValue::Items(texts)
}

/// Render a dimension value as one line of text, its scalar
/// entries as key and value pairs and any other shape as its
/// source span, which the labelled rendering then quotes when it
/// carries line breaks.
fn extract_dimension(node: &Node) -> String {
    match &node.kind {
        NodeKind::Scalar(text) => text.clone(),
        NodeKind::Map(entries) => {
            let mut parts = Vec::new();
            for (key, value) in entries {
                match value.as_scalar() {
                    Some(text) => parts.push(format!("`{key}` {text}")),
                    None => return node.span.clone(),
                }
            }
            parts.join(", ")
        }
        NodeKind::List(_) => node.span.clone(),
    }
}

/// Extract the extension entries of one mapping, under the
/// shape's area key, checking the data stands in the shape's own
/// form. The data itself is never decoded; its span is carried.
fn extract_extensions(
    entries: &[(String, Node)],
    shape: Shape,
    owner: &str,
) -> Result<Vec<Extension>, String> {
    let Some(node) = child(entries, shape.extension_key()) else {
        return Ok(Vec::new());
    };
    let Some(items) = node.as_list() else {
        return Err(format!("the extension area of {owner} is not a list"));
    };
    let mut out = Vec::new();
    for item in items {
        let item_entries = entries_of(item, "an extension entry")?;
        let vendor = required_text(item_entries, "vendor_name", "an extension entry")?;
        check_name(&vendor, "extension vendor")?;
        let Some(data) = child(item_entries, "data") else {
            return Err(format!(
                "the extension entry of vendor {vendor} carries no data"
            ));
        };
        if shape.object_data() {
            if data.as_map().is_none() {
                return Err(format!(
                    "the extension data of vendor {vendor} is not an object, and this shape carries extension data as an object"
                ));
            }
        } else if data.as_scalar().is_none() {
            return Err(format!(
                "the extension data of vendor {vendor} is not a string, and this shape carries extension data as a JSON string"
            ));
        }
        out.push(Extension {
            vendor,
            data_span: data.span.clone(),
            object_form: shape.object_data(),
        });
    }
    Ok(out)
}

/// Whether two names are the same name under the shape's
/// resolution rule, the one place the rule lives. The current
/// shape resolves regular identifiers case-insensitively, as its
/// own text states, so its validation compares without case. The
/// earlier shapes resolve keys and columns against the source,
/// and their names compare as written.
fn names_match(shape: Shape, left: &str, right: &str) -> bool {
    match shape {
        Shape::Current => left.eq_ignore_ascii_case(right),
        Shape::Released | Shape::EarlierFlat => left == right,
    }
}

/// The cross-checks extraction cannot make locally, dataset name
/// uniqueness, field and key integrity within a dataset, and
/// relationship endpoints and columns among the model's datasets.
fn validate_model(model: &Model, shape: Shape) -> Result<(), String> {
    for (index, dataset) in model.datasets.iter().enumerate() {
        if model.datasets[..index]
            .iter()
            .any(|standing| names_match(shape, &standing.name, &dataset.name))
        {
            return Err(format!(
                "the model {} carries two datasets named {}",
                model.name, dataset.name
            ));
        }
        validate_dataset(dataset, shape)?;
    }
    let dataset_named = |name: &str| {
        model
            .datasets
            .iter()
            .find(|dataset| names_match(shape, &dataset.name, name))
    };
    for relationship in &model.relationships {
        let mut endpoints: Vec<&Dataset> = Vec::new();
        for endpoint in [&relationship.from, &relationship.to] {
            let Some(dataset) = dataset_named(endpoint) else {
                return Err(format!(
                    "relationship {} names the dataset {endpoint}, which the model {} does not carry",
                    relationship.name, model.name
                ));
            };
            endpoints.push(dataset);
        }
        if relationship.from_columns.len() != relationship.to_columns.len() {
            return Err(format!(
                "relationship {} carries {} from_columns against {} to_columns, and the two arrays must carry the same number of columns",
                relationship.name,
                relationship.from_columns.len(),
                relationship.to_columns.len()
            ));
        }
        if matches!(shape, Shape::Current) {
            check_relationship_columns(
                relationship,
                &relationship.from_columns,
                "from",
                endpoints[0],
                shape,
            )?;
            check_relationship_columns(
                relationship,
                &relationship.to_columns,
                "to",
                endpoints[1],
                shape,
            )?;
        }
    }
    Ok(())
}

/// Check one side of a relationship's columns against the fields
/// of the dataset they stand on. The check runs only under the
/// current shape, whose columns name dataset fields; the earlier
/// shapes' columns name source columns, which the importer does
/// not carry and so cannot check.
fn check_relationship_columns(
    relationship: &Relationship,
    columns: &[String],
    side: &str,
    dataset: &Dataset,
    shape: Shape,
) -> Result<(), String> {
    for column in columns {
        if !dataset
            .fields
            .iter()
            .any(|field| names_match(shape, &field.name, column))
        {
            return Err(format!(
                "relationship {} names the column {column} in its {side}_columns, which dataset {} does not declare",
                relationship.name, dataset.name
            ));
        }
    }
    Ok(())
}

/// The within-dataset cross-checks, field name uniqueness and the
/// field and metric name separation under the shape's resolution
/// rule, and, under the current shape only, keys naming fields
/// the dataset declares. The earlier shapes' keys name source
/// columns, which the importer does not carry and so cannot check.
fn validate_dataset(dataset: &Dataset, shape: Shape) -> Result<(), String> {
    for (index, field) in dataset.fields.iter().enumerate() {
        if dataset.fields[..index]
            .iter()
            .any(|standing| names_match(shape, &standing.name, &field.name))
        {
            return Err(format!(
                "dataset {} carries two fields named {}",
                dataset.name, field.name
            ));
        }
        if dataset
            .metrics
            .iter()
            .any(|metric| names_match(shape, &metric.name, &field.name))
        {
            return Err(format!(
                "dataset {} carries a field and a metric both named {}",
                dataset.name, field.name
            ));
        }
    }
    if matches!(shape, Shape::Current) {
        let declared = |name: &str| {
            dataset
                .fields
                .iter()
                .any(|field| names_match(shape, &field.name, name))
        };
        for key in &dataset.primary_key {
            if !declared(key) {
                return Err(format!(
                    "the primary key of dataset {} names {key}, which the dataset does not declare",
                    dataset.name
                ));
            }
        }
        for group in &dataset.unique_keys {
            for key in group {
                if !declared(key) {
                    return Err(format!(
                        "a unique key of dataset {} names {key}, which the dataset does not declare",
                        dataset.name
                    ));
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------
// Ontology extraction and validation.
//
// The ontology family's carriage, under the same discipline as
// the semantic family's: closed member sets at every level the
// schema defines, required members and closed enums at
// extraction, and the reference rules as a validation pass over
// the extracted ontology. Expression text is carried verbatim
// and never parsed or evaluated, and annotations, an open object
// the specification does not interpret, are carried as their
// exact source span and never extracted.
// ---------------------------------------------------------------------

/// The root members the ontology shape carries, its schema's
/// closed set.
const ONTOLOGY_ROOT_KEYS: [&str; 9] = [
    "version",
    "name",
    "description",
    "ai_context",
    "requires",
    "prefixes",
    "ontology",
    "ontology_mappings",
    "annotations",
];

/// The members an ontology concept carries, the schema's closed
/// set.
const ONTOLOGY_CONCEPT_KEYS: [&str; 10] = [
    "concept",
    "type",
    "description",
    "extends",
    "derived_by",
    "identify_by",
    "requires",
    "relationships",
    "iri",
    "annotations",
];

/// The members an ontology relationship carries, the schema's
/// closed set.
const ONTOLOGY_RELATIONSHIP_KEYS: [&str; 9] = [
    "name",
    "description",
    "roles",
    "multiplicity",
    "derived_by",
    "requires",
    "verbalizes",
    "iri",
    "annotations",
];

/// The members an ontology role carries, the schema's closed
/// set.
const ONTOLOGY_ROLE_KEYS: [&str; 3] = ["concept", "name", "annotations"];

/// Refuse a member outside a closed set, the ontology schema
/// standing closed at every level it defines.
fn check_closed(entries: &[(String, Node)], allowed: &[&str], what: &str) -> Result<(), String> {
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) {
            return Err(format!(
                "{what} carries the member {key}, which the ontology shape does not carry"
            ));
        }
    }
    Ok(())
}

/// Refuse a list carrying an entry twice, the schema's
/// unique-entry rule for its lists.
fn check_unique(list: &[String], key: &str, owner: &str) -> Result<(), String> {
    for (index, entry) in list.iter().enumerate() {
        if list[..index].contains(entry) {
            return Err(format!("{owner} carries the {key} entry {entry} twice"));
        }
    }
    Ok(())
}

/// An optional list of expressions under a key, carried
/// verbatim, each entry non-empty and listed once, as the
/// schema fixes for its expression lists.
fn expression_list(
    entries: &[(String, Node)],
    key: &str,
    owner: &str,
) -> Result<Vec<String>, String> {
    let list = optional_text_list(entries, key, owner)?;
    for entry in &list {
        if entry.is_empty() {
            return Err(format!("{owner} carries an empty {key} entry"));
        }
    }
    check_unique(&list, key, owner)?;
    Ok(list)
}

/// An optional list of names under a key, each entry non-empty,
/// separator-checked and listed once, as the schema fixes for
/// its name lists.
fn name_list(entries: &[(String, Node)], key: &str, owner: &str) -> Result<Vec<String>, String> {
    let list = expression_list(entries, key, owner)?;
    for entry in &list {
        check_name(entry, &format!("{key} entry"))?;
    }
    Ok(list)
}

/// The annotations of one mapping, carried as the exact source
/// span of their value, when the key stands. Annotations are an
/// open object the ontology specification does not interpret,
/// so nothing in them is extracted; the span is what renders,
/// under the same preservation treatment extension data gets.
fn extract_annotations(entries: &[(String, Node)], owner: &str) -> Result<Option<String>, String> {
    let Some(node) = child(entries, "annotations") else {
        return Ok(None);
    };
    if node.as_map().is_none() {
        return Err(format!(
            "{owner} carries annotations that are not a mapping"
        ));
    }
    Ok(Some(node.span.clone()))
}

/// An optional global identifier under the `iri` key, refused
/// when it stands empty, the schema fixing a minimum length of
/// one for it, and separator-checked as a name is, because it
/// renders inside an authored line.
fn optional_iri(entries: &[(String, Node)], owner: &str) -> Result<Option<String>, String> {
    let Some(iri) = optional_text(entries, "iri", owner)? else {
        return Ok(None);
    };
    if iri.is_empty() {
        return Err(format!("{owner} carries an empty iri"));
    }
    check_name(&iri, "iri")?;
    Ok(Some(iri))
}

/// Extract and validate one ontology from a document's root.
/// The ontology path accepts the two version labels that stand
/// over the pinned member shape, the current 0.3.0.dev0 and the
/// 0.2.0.dev0 the hub's catalog declares, and refuses any other
/// declared version by name.
fn extract_ontology(root: &Node) -> Result<Ontology, String> {
    let entries = entries_of(root, "an ontology")?;
    check_closed(entries, &ONTOLOGY_ROOT_KEYS, "the ontology")?;
    let version = required_text(entries, "version", "the ontology")?;
    if version != "0.3.0.dev0" && version != "0.2.0.dev0" {
        return Err(format!(
            "the ontology declares OSI version {version}, which this import does not carry"
        ));
    }
    let name = required_text(entries, "name", "the ontology")?;
    check_name(&name, "ontology name")?;
    let owner = format!("ontology {name}");
    let description =
        optional_text(entries, "description", "the ontology")?.filter(|text| !text.is_empty());
    let ai_context = extract_ai_context(entries, "the ontology")?;
    let requires = expression_list(entries, "requires", &owner)?;
    let prefixes = extract_prefixes(entries, &owner)?;
    let Some(concepts_node) = child(entries, "ontology") else {
        return Err(format!("the ontology {name} carries no ontology list"));
    };
    let Some(concept_nodes) = concepts_node.as_list() else {
        return Err(format!(
            "the ontology list of the ontology {name} is not a list"
        ));
    };
    if concept_nodes.is_empty() {
        return Err(format!(
            "the ontology {name} carries an empty ontology list"
        ));
    }
    let mut concepts = Vec::new();
    for concept_node in concept_nodes {
        concepts.push(extract_ontology_concept(concept_node)?);
    }
    let mut mappings_count = 0;
    if let Some(node) = child(entries, "ontology_mappings") {
        let Some(items) = node.as_list() else {
            return Err(format!(
                "the ontology_mappings of the ontology {name} are not a list"
            ));
        };
        mappings_count = items.len();
    }
    let annotations = extract_annotations(entries, &owner)?;
    let ontology = Ontology {
        version,
        name,
        description,
        ai_context,
        requires,
        prefixes,
        concepts,
        mappings_count,
        annotations,
    };
    validate_ontology(&ontology)?;
    Ok(ontology)
}

/// Extract an ontology's namespace prefixes, prefix and IRI
/// pairs in document order. Each prefix is a name and passes
/// the separator check; each IRI must stand non-empty, as the
/// schema fixes.
fn extract_prefixes(
    entries: &[(String, Node)],
    owner: &str,
) -> Result<Vec<(String, String)>, String> {
    let Some(node) = child(entries, "prefixes") else {
        return Ok(Vec::new());
    };
    let Some(mapping) = node.as_map() else {
        return Err(format!("the prefixes of {owner} are not a mapping"));
    };
    let mut out = Vec::new();
    for (prefix, value) in mapping {
        check_name(prefix, "prefix")?;
        let Some(iri) = value.as_scalar() else {
            return Err(format!(
                "the prefixes of {owner} carry a {prefix} that is not a string"
            ));
        };
        if iri.is_empty() {
            return Err(format!("the prefix {prefix} of {owner} carries no IRI"));
        }
        check_name(iri, "prefix IRI")?;
        out.push((prefix.clone(), iri.to_owned()));
    }
    Ok(out)
}

/// Extract one concept of an ontology.
fn extract_ontology_concept(node: &Node) -> Result<OntologyConcept, String> {
    let entries = entries_of(node, "a concept")?;
    check_closed(entries, &ONTOLOGY_CONCEPT_KEYS, "a concept")?;
    let name = required_text(entries, "concept", "a concept")?;
    check_name(&name, "concept name")?;
    let owner = format!("concept {name}");
    let type_text = required_text(entries, "type", &owner)?;
    let kind = match type_text.as_str() {
        "EntityType" => ConceptKind::EntityType,
        "ValueType" => ConceptKind::ValueType,
        other => {
            return Err(format!(
                "{owner} carries the type {other}, which the ontology shape does not carry"
            ));
        }
    };
    let description = optional_text(entries, "description", &owner)?;
    let extends = name_list(entries, "extends", &owner)?;
    let derived_by = expression_list(entries, "derived_by", &owner)?;
    let identify_by = name_list(entries, "identify_by", &owner)?;
    let requires = expression_list(entries, "requires", &owner)?;
    let mut relationships = Vec::new();
    if let Some(node) = child(entries, "relationships") {
        let Some(items) = node.as_list() else {
            return Err(format!("the relationships of {owner} are not a list"));
        };
        for item in items {
            relationships.push(extract_ontology_relationship(item)?);
        }
    }
    let iri = optional_iri(entries, &owner)?;
    let annotations = extract_annotations(entries, &owner)?;
    Ok(OntologyConcept {
        name,
        kind,
        description,
        extends,
        derived_by,
        identify_by,
        requires,
        relationships,
        iri,
        annotations,
    })
}

/// Extract one relationship of an ontology concept.
fn extract_ontology_relationship(node: &Node) -> Result<OntologyRelationship, String> {
    let entries = entries_of(node, "a relationship")?;
    check_closed(entries, &ONTOLOGY_RELATIONSHIP_KEYS, "a relationship")?;
    let name = required_text(entries, "name", "a relationship")?;
    check_name(&name, "relationship name")?;
    let owner = format!("relationship {name}");
    let description = optional_text(entries, "description", &owner)?;
    let mut roles = Vec::new();
    if let Some(node) = child(entries, "roles") {
        let Some(items) = node.as_list() else {
            return Err(format!("the roles of {owner} are not a list"));
        };
        for item in items {
            roles.push(extract_ontology_role(item)?);
        }
    }
    let multiplicity = optional_text(entries, "multiplicity", &owner)?;
    if let Some(token) = &multiplicity
        && token != "ManyToOne"
        && token != "OneToOne"
    {
        return Err(format!(
            "{owner} carries the multiplicity {token}, which the ontology shape does not carry"
        ));
    }
    let derived_by = expression_list(entries, "derived_by", &owner)?;
    let requires = expression_list(entries, "requires", &owner)?;
    let Some(verbalizes_node) = child(entries, "verbalizes") else {
        return Err(format!("{owner} carries no verbalizes"));
    };
    let verbalizes = text_list(verbalizes_node, &format!("the verbalizes of {owner}"))?;
    if verbalizes.is_empty() {
        return Err(format!("{owner} carries no verbalizes"));
    }
    for entry in &verbalizes {
        if entry.is_empty() {
            return Err(format!("{owner} carries an empty verbalizes entry"));
        }
    }
    check_unique(&verbalizes, "verbalizes", &owner)?;
    let iri = optional_iri(entries, &owner)?;
    let annotations = extract_annotations(entries, &owner)?;
    Ok(OntologyRelationship {
        name,
        description,
        roles,
        multiplicity,
        derived_by,
        requires,
        verbalizes,
        iri,
        annotations,
    })
}

/// Extract one additional role of an ontology relationship.
fn extract_ontology_role(node: &Node) -> Result<OntologyRole, String> {
    let entries = entries_of(node, "a role")?;
    check_closed(entries, &ONTOLOGY_ROLE_KEYS, "a role")?;
    let concept = required_text(entries, "concept", "a role")?;
    check_name(&concept, "role concept")?;
    let name = optional_text(entries, "name", "a role")?;
    if let Some(role_name) = &name {
        if role_name.is_empty() {
            return Err("a role carries an empty name".to_owned());
        }
        check_name(role_name, "role name")?;
    }
    let annotations = extract_annotations(entries, "a role")?;
    Ok(OntologyRole {
        concept,
        name,
        annotations,
    })
}

/// The built-in value types, the seven built-ins a value type's
/// extends chain must reach. `Any`, the eighth built-in, is the
/// most general entity type and stands outside them.
const BUILTIN_VALUE_TYPES: [&str; 7] = [
    "Boolean", "Date", "DateTime", "Decimal", "Float", "Integer", "String",
];

/// The kind a name resolves to in an ontology, a declared
/// concept's kind or a built-in's.
enum ResolvedKind {
    /// An entity type, declared or the built-in `Any`.
    Entity,
    /// A value type, declared or a built-in value type.
    Value,
}

/// Resolve a name to its kind: a declared concept's own kind,
/// the built-in `Any` as an entity type, a built-in value type
/// as a value type, and nothing for a name the ontology does
/// not carry.
fn resolve_kind(ontology: &Ontology, name: &str) -> Option<ResolvedKind> {
    if let Some(concept) = ontology
        .concepts
        .iter()
        .find(|concept| concept.name == name)
    {
        return Some(match concept.kind {
            ConceptKind::EntityType => ResolvedKind::Entity,
            ConceptKind::ValueType => ResolvedKind::Value,
        });
    }
    if name == "Any" {
        return Some(ResolvedKind::Entity);
    }
    if BUILTIN_VALUE_TYPES.contains(&name) {
        return Some(ResolvedKind::Value);
    }
    None
}

/// The cross-checks ontology extraction cannot make locally:
/// concept and relationship name uniqueness, reference
/// resolution against the declared concepts and the built-ins,
/// the extends kind discipline, the `identify_by` membership,
/// the `QName` prefix declaration and the `OneToOne` binary rule.
fn validate_ontology(ontology: &Ontology) -> Result<(), String> {
    for (index, concept) in ontology.concepts.iter().enumerate() {
        if ontology.concepts[..index]
            .iter()
            .any(|standing| standing.name == concept.name)
        {
            return Err(format!(
                "the ontology {} carries two concepts named {}",
                ontology.name, concept.name
            ));
        }
        validate_ontology_concept(ontology, concept)?;
    }
    Ok(())
}

/// One concept's cross-checks, its relationships' name
/// uniqueness, its extends discipline and its references.
fn validate_ontology_concept(ontology: &Ontology, concept: &OntologyConcept) -> Result<(), String> {
    for (index, relationship) in concept.relationships.iter().enumerate() {
        if concept.relationships[..index]
            .iter()
            .any(|standing| standing.name == relationship.name)
        {
            return Err(format!(
                "the concept {} carries two relationships named {}",
                concept.name, relationship.name
            ));
        }
    }
    for target in &concept.extends {
        let Some(kind) = resolve_kind(ontology, target) else {
            return Err(format!(
                "the concept {} extends {target}, which the ontology {} does not carry",
                concept.name, ontology.name
            ));
        };
        match (concept.kind, kind) {
            (ConceptKind::EntityType, ResolvedKind::Value) => {
                return Err(format!(
                    "the concept {} is an entity type and extends {target}, which is a value type",
                    concept.name
                ));
            }
            (ConceptKind::ValueType, ResolvedKind::Entity) => {
                return Err(format!(
                    "the concept {} is a value type and extends {target}, which is an entity type",
                    concept.name
                ));
            }
            _ => {}
        }
    }
    if concept.kind == ConceptKind::ValueType && !value_type_grounded(ontology, concept) {
        return Err(format!(
            "the concept {} is a value type that extends no built-in value type",
            concept.name
        ));
    }
    for name in &concept.identify_by {
        if !concept
            .relationships
            .iter()
            .any(|relationship| relationship.name == *name)
        {
            return Err(format!(
                "the concept {} names the relationship {name} in its identify_by, which the concept does not carry",
                concept.name
            ));
        }
    }
    if let Some(iri) = &concept.iri {
        check_iri_prefix(iri, ontology, &format!("the concept {}", concept.name))?;
    }
    for relationship in &concept.relationships {
        for role in &relationship.roles {
            if resolve_kind(ontology, &role.concept).is_none() {
                return Err(format!(
                    "the relationship {} of the concept {} names the concept {} in a role, which the ontology {} does not carry",
                    relationship.name, concept.name, role.concept, ontology.name
                ));
            }
        }
        if relationship.multiplicity.as_deref() == Some("OneToOne") && relationship.roles.len() != 1
        {
            return Err(format!(
                "the relationship {} of the concept {} carries multiplicity OneToOne over {} additional roles, and OneToOne stands only on a binary relationship",
                relationship.name,
                concept.name,
                relationship.roles.len()
            ));
        }
        if let Some(iri) = &relationship.iri {
            check_iri_prefix(
                iri,
                ontology,
                &format!("the relationship {}", relationship.name),
            )?;
        }
    }
    Ok(())
}

/// Whether a value type's extends chain reaches a built-in
/// value type, directly or through other declared concepts.
/// The walk follows declared concepts only; a chain that cycles
/// without reaching a built-in is ungrounded.
fn value_type_grounded(ontology: &Ontology, concept: &OntologyConcept) -> bool {
    let mut visited: Vec<&str> = vec![concept.name.as_str()];
    let mut frontier: Vec<&OntologyConcept> = vec![concept];
    while let Some(current) = frontier.pop() {
        for target in &current.extends {
            if BUILTIN_VALUE_TYPES.contains(&target.as_str()) {
                return true;
            }
            if !visited.contains(&target.as_str())
                && let Some(next) = ontology
                    .concepts
                    .iter()
                    .find(|declared| declared.name == *target)
            {
                visited.push(next.name.as_str());
                frontier.push(next);
            }
        }
    }
    false
}

/// Refuse an iri whose `QName` prefix the ontology does not
/// declare in its prefixes. A full IRI, one carrying a scheme
/// separator, is its own authority and needs no prefix; a bare
/// local name names nothing outside the ontology and needs none
/// either.
fn check_iri_prefix(iri: &str, ontology: &Ontology, what: &str) -> Result<(), String> {
    if iri.contains("://") {
        return Ok(());
    }
    let Some((prefix, _)) = iri.split_once(':') else {
        return Ok(());
    };
    if ontology
        .prefixes
        .iter()
        .any(|(declared, _)| declared == prefix)
    {
        return Ok(());
    }
    Err(format!(
        "{what} carries the iri {iri}, whose prefix {prefix} the ontology {} does not declare",
        ontology.name
    ))
}

// ---------------------------------------------------------------------
// Rendering.
//
// The rendering is deterministic and in document order. Every
// heading is an authored constant, every document name renders in
// backticks inside an authored list line, and every other
// document-derived string renders through the neutralization rule,
// inline inside authored structure when it is a single line and
// blockquoted in full when it carries line breaks.
// ---------------------------------------------------------------------

/// The concept's frontmatter, the import's own entries in the
/// profile's shapes, with any preserved unknown-key blocks
/// standing after them in their standing order. The version
/// marker carries the semantic shape's governing version or the
/// ontology's declared version, and the form marker names the
/// unit's family.
fn render_frontmatter(
    unit: Unit<'_>,
    origin: &str,
    at: &str,
    stored_rel: &str,
    lock_rel: Option<&str>,
    preserved: &[String],
) -> String {
    use std::fmt::Write as _;
    let (name, description, version): (&str, String, &str) = match unit {
        Unit::Semantic { model, shape } => (
            model.name.as_str(),
            model.description.clone().unwrap_or_else(|| {
                format!(
                    "Semantic model {}, an OSI import under governing version {}",
                    model.name,
                    shape.version()
                )
            }),
            shape.version(),
        ),
        Unit::Ontology { model } => (
            model.name.as_str(),
            model.description.clone().unwrap_or_else(|| {
                format!(
                    "Ontology {}, an OSI import under declared version {}",
                    model.name, model.version
                )
            }),
            model.version.as_str(),
        ),
    };
    let mut out = format!(
        "---\ntype: Curated Memory\ntitle: {}\ndescription: {}\ngenerated: {{ by: \"process:{PROFILE_NAME}\", at: \"{}\" }}\nsources:\n  - id: osi-document\n    resource: {}\n    title: OSI document imported into this concept\n",
        render_scalar(name),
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
        "x-looseleaf-osi-version: {}\nx-looseleaf-osi-model: {}\nx-looseleaf-osi-source: {}",
        render_scalar(version),
        render_scalar(name),
        render_scalar(origin),
    );
    let _ = writeln!(out, "x-looseleaf-osi-form: {}", render_scalar(unit.form()));
    if let Some(lock_rel) = lock_rel {
        let _ = writeln!(out, "x-looseleaf-osi-lockfile: {}", render_scalar(lock_rel));
    }
    for block in preserved {
        out.push_str(block);
        out.push('\n');
    }
    out.push_str("---\n");
    out
}

/// The body as it stands in the written file, the blank line after
/// the frontmatter fence included, so the re-import's edit check
/// compares the same bytes the writer wrote.
fn body_in_file(model: &Model, shape: Shape, stored_rel: &str) -> String {
    format!("\n{}", render_body(model, shape.version(), stored_rel))
}

/// Render one model's body, faithfully and in document order.
fn render_body(model: &Model, version: &str, stored_rel: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("# Imported semantic model".to_owned());
    lines.push(String::new());
    lines.push(format!("- Model: `{}`", model.name));
    lines.push(format!("- Governing OSI version: {version}"));
    lines.push(format!("- Stored document: `{stored_rel}`"));
    if let Some(description) = &model.description {
        lines.push(String::new());
        push_text(&mut lines, description);
    }
    if let Some(context) = &model.ai_context {
        lines.push(String::new());
        lines.push("## AI context".to_owned());
        lines.push(String::new());
        render_ai_context(&mut lines, context);
    }
    lines.push(String::new());
    lines.push("## Datasets".to_owned());
    for dataset in &model.datasets {
        render_dataset(&mut lines, dataset);
    }
    if !model.relationships.is_empty() {
        lines.push(String::new());
        lines.push("## Relationships".to_owned());
        for relationship in &model.relationships {
            render_relationship(&mut lines, relationship);
        }
    }
    if !model.metrics.is_empty() {
        lines.push(String::new());
        lines.push("## Metrics".to_owned());
        for metric in &model.metrics {
            render_metric(&mut lines, metric, "### Metric");
        }
    }
    if !model.extensions.is_empty() {
        lines.push(String::new());
        lines.push("## Extensions".to_owned());
        for extension in &model.extensions {
            render_extension(&mut lines, extension);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Render one dataset under its authored heading.
fn render_dataset(lines: &mut Vec<String>, dataset: &Dataset) {
    lines.push(String::new());
    lines.push("### Dataset".to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", dataset.name));
    lines.push(format!("- Source: `{}`", dataset.source));
    if !dataset.primary_key.is_empty() {
        lines.push(format!(
            "- Primary key: {}",
            backticked(&dataset.primary_key)
        ));
    }
    if !dataset.unique_keys.is_empty() {
        let keys: Vec<String> = dataset
            .unique_keys
            .iter()
            .map(|key| backticked(key))
            .collect();
        lines.push(format!("- Unique keys: {}", keys.join("; ")));
    }
    if let Some(description) = &dataset.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(context) = &dataset.ai_context {
        render_ai_context(lines, context);
    }
    if !dataset.fields.is_empty() {
        lines.push(String::new());
        lines.push("#### Fields".to_owned());
        for field in &dataset.fields {
            render_field(lines, field);
        }
    }
    if !dataset.metrics.is_empty() {
        lines.push(String::new());
        lines.push("#### Metrics".to_owned());
        for metric in &dataset.metrics {
            render_metric(lines, metric, "##### Metric");
        }
    }
    if !dataset.extensions.is_empty() {
        lines.push(String::new());
        lines.push("#### Extensions".to_owned());
        for extension in &dataset.extensions {
            render_extension(lines, extension);
        }
    }
}

/// Render one field under its authored heading.
fn render_field(lines: &mut Vec<String>, field: &Field) {
    lines.push(String::new());
    lines.push("##### Field".to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", field.name));
    render_expression(lines, &field.expression);
    if let Some(datatype) = &field.datatype {
        push_labelled(lines, "- Datatype:", datatype);
    }
    if let Some(label) = &field.label {
        push_labelled(lines, "- Label:", label);
    }
    if let Some(dimension) = &field.dimension {
        push_labelled(lines, "- Dimension:", dimension);
    }
    if let Some(description) = &field.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(context) = &field.ai_context {
        render_ai_context(lines, context);
    }
    for extension in &field.extensions {
        render_extension(lines, extension);
    }
}

/// Render one metric under its authored heading, at the level its
/// section stands at.
fn render_metric(lines: &mut Vec<String>, metric: &Metric, heading: &str) {
    lines.push(String::new());
    lines.push(heading.to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", metric.name));
    render_expression(lines, &metric.expression);
    if let Some(datatype) = &metric.datatype {
        push_labelled(lines, "- Datatype:", datatype);
    }
    if let Some(description) = &metric.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(context) = &metric.ai_context {
        render_ai_context(lines, context);
    }
    for extension in &metric.extensions {
        render_extension(lines, extension);
    }
}

/// Render one relationship under its authored heading.
fn render_relationship(lines: &mut Vec<String>, relationship: &Relationship) {
    lines.push(String::new());
    lines.push("### Relationship".to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", relationship.name));
    lines.push(format!(
        "- From: `{}`, columns {}",
        relationship.from,
        backticked(&relationship.from_columns)
    ));
    lines.push(format!(
        "- To: `{}`, columns {}",
        relationship.to,
        backticked(&relationship.to_columns)
    ));
    if let Some(description) = &relationship.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(context) = &relationship.ai_context {
        render_ai_context(lines, context);
    }
    for extension in &relationship.extensions {
        render_extension(lines, extension);
    }
}

/// Render an expression, its sql form and each dialect form, each
/// text carried verbatim.
fn render_expression(lines: &mut Vec<String>, expression: &Expression) {
    if let Some(sql) = &expression.sql {
        push_code(lines, "- Expression (sql):", sql);
    }
    for (dialect, text) in &expression.dialects {
        push_code(lines, &format!("- Expression (dialect {dialect}):"), text);
    }
}

/// Render one extension entry. Its data renders verbatim, the
/// object form as its exact source span inside a fenced block and
/// the string form as written, and the fence stands blockquoted
/// because the claim scanner reads fences as ordinary lines.
fn render_extension(lines: &mut Vec<String>, extension: &Extension) {
    lines.push("- Extension:".to_owned());
    lines.push(format!("  - Vendor: `{}`", extension.vendor));
    if extension.object_form || extension.data_span.contains('\n') {
        lines.push("  - Data:".to_owned());
        push_fence(lines, &extension.data_span);
    } else {
        lines.push(format!("  - Data: {}", extension.data_span));
    }
}

/// Render an AI context, a string as one labelled line and a
/// mapping as labelled entries under an authored line.
fn render_ai_context(lines: &mut Vec<String>, context: &AiContext) {
    match context {
        AiContext::Text(text) => push_labelled(lines, "- AI context:", text),
        AiContext::Entries(entries) => {
            lines.push("- AI context:".to_owned());
            for (key, value) in entries {
                let label = format!("  - `{key}`:");
                match value {
                    AiValue::Text(text) => push_labelled(lines, &label, text),
                    AiValue::Items(items) => {
                        if items.iter().all(|item| !needs_quote(item)) {
                            let joined = items
                                .iter()
                                .map(|item| format!("`{item}`"))
                                .collect::<Vec<_>>()
                                .join(", ");
                            lines.push(format!("{label} {joined}"));
                        } else {
                            lines.push(label);
                            for item in items {
                                push_quoted(lines, item);
                            }
                        }
                    }
                    AiValue::Raw(span) => {
                        lines.push(label);
                        push_fence(lines, span);
                    }
                }
            }
        }
    }
}

/// The body of an ontology's concept as it stands in the
/// written file, the blank line after the frontmatter fence
/// included, so the re-import's edit check compares the same
/// bytes the writer wrote.
/// Push one labelled code line per expression, the ontology
/// renderers' shared treatment of the `requires` and
/// `derived_by` lists at every level.
fn push_code_list(lines: &mut Vec<String>, label: &str, expressions: &[String]) {
    for expression in expressions {
        push_code(lines, label, expression);
    }
}

fn ontology_body_in_file(ontology: &Ontology, stored_rel: &str) -> String {
    format!("\n{}", render_ontology_body(ontology, stored_rel))
}

/// Render one ontology's body, faithfully and in document
/// order. The built-in concepts are never rendered; they are
/// declared by the specification, not by the document.
fn render_ontology_body(ontology: &Ontology, stored_rel: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("# Imported ontology".to_owned());
    lines.push(String::new());
    lines.push(format!("- Model: `{}`", ontology.name));
    lines.push(format!("- Declared OSI version: {}", ontology.version));
    lines.push(format!("- Stored document: `{stored_rel}`"));
    if let Some(description) = &ontology.description {
        lines.push(String::new());
        push_text(&mut lines, description);
    }
    if let Some(context) = &ontology.ai_context {
        lines.push(String::new());
        lines.push("## AI context".to_owned());
        lines.push(String::new());
        render_ai_context(&mut lines, context);
    }
    if !ontology.requires.is_empty() {
        lines.push(String::new());
        lines.push("## Requires".to_owned());
        lines.push(String::new());
        push_code_list(&mut lines, "- Requires:", &ontology.requires);
    }
    if !ontology.prefixes.is_empty() {
        lines.push(String::new());
        lines.push("## Prefixes".to_owned());
        lines.push(String::new());
        for (prefix, iri) in &ontology.prefixes {
            lines.push(format!("- `{prefix}`: `{iri}`"));
        }
    }
    lines.push(String::new());
    lines.push("## Concepts".to_owned());
    for concept in &ontology.concepts {
        render_ontology_concept(&mut lines, concept);
    }
    if let Some(span) = &ontology.annotations {
        lines.push(String::new());
        lines.push("## Annotations".to_owned());
        lines.push(String::new());
        lines.push("- Annotations:".to_owned());
        push_fence(&mut lines, span);
    }
    if ontology.mappings_count > 0 {
        lines.push(String::new());
        lines.push("## Ontology mappings".to_owned());
        lines.push(String::new());
        lines.push(format!(
            "- The document carries {} embedded ontology {}, preserved in the stored copy and not rendered.",
            ontology.mappings_count,
            if ontology.mappings_count == 1 {
                "mapping"
            } else {
                "mappings"
            }
        ));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Render one ontology concept under its authored heading, its
/// relationships grouped under it.
fn render_ontology_concept(lines: &mut Vec<String>, concept: &OntologyConcept) {
    lines.push(String::new());
    lines.push("### Concept".to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", concept.name));
    lines.push(format!("- Type: {}", concept.kind.as_str()));
    if !concept.extends.is_empty() {
        lines.push(format!("- Extends: {}", backticked(&concept.extends)));
    }
    if !concept.identify_by.is_empty() {
        lines.push(format!(
            "- Identify by: {}",
            backticked(&concept.identify_by)
        ));
    }
    if let Some(iri) = &concept.iri {
        lines.push(format!("- IRI: `{iri}`"));
    }
    push_code_list(lines, "- Derived by:", &concept.derived_by);
    push_code_list(lines, "- Requires:", &concept.requires);
    if let Some(description) = &concept.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(span) = &concept.annotations {
        lines.push("- Annotations:".to_owned());
        push_fence(lines, span);
    }
    if !concept.relationships.is_empty() {
        lines.push(String::new());
        lines.push("#### Relationships".to_owned());
        for relationship in &concept.relationships {
            render_ontology_relationship(lines, relationship);
        }
    }
}

/// Render one ontology relationship under its authored heading.
/// The roles the document lists are the additional roles; the
/// first role is always the containing concept and stands
/// unnamed in the document.
fn render_ontology_relationship(lines: &mut Vec<String>, relationship: &OntologyRelationship) {
    lines.push(String::new());
    lines.push("##### Relationship".to_owned());
    lines.push(String::new());
    lines.push(format!("- Name: `{}`", relationship.name));
    if !relationship.roles.is_empty() {
        lines.push("- Roles:".to_owned());
        for role in &relationship.roles {
            let line = match &role.name {
                Some(name) => format!("  - `{}` as `{name}`", role.concept),
                None => format!("  - `{}`", role.concept),
            };
            lines.push(line);
            if let Some(span) = &role.annotations {
                lines.push("    - Annotations:".to_owned());
                push_fence(lines, span);
            }
        }
    }
    if let Some(multiplicity) = &relationship.multiplicity {
        lines.push(format!("- Multiplicity: {multiplicity}"));
    }
    render_verbalizes(lines, &relationship.verbalizes);
    if let Some(iri) = &relationship.iri {
        lines.push(format!("- IRI: `{iri}`"));
    }
    push_code_list(lines, "- Derived by:", &relationship.derived_by);
    push_code_list(lines, "- Requires:", &relationship.requires);
    if let Some(description) = &relationship.description {
        push_labelled(lines, "- Description:", description);
    }
    if let Some(span) = &relationship.annotations {
        lines.push("- Annotations:".to_owned());
        push_fence(lines, span);
    }
}

/// Render a relationship's verbalizes list, one authored line
/// when every entry is a single line and the blockquoted form
/// under the label when any entry is not, the neutralization
/// rule applied to natural language text.
fn render_verbalizes(lines: &mut Vec<String>, verbalizes: &[String]) {
    if verbalizes.iter().all(|entry| !needs_quote(entry)) {
        lines.push(format!("- Verbalizes: {}", backticked(verbalizes)));
    } else {
        lines.push("- Verbalizes:".to_owned());
        for entry in verbalizes {
            push_quoted(lines, entry);
        }
    }
}

/// Join names as backticked items in one authored line.
pub(crate) fn backticked(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether a document-derived string must render blockquoted,
/// because it carries line breaks or its first line could stand
/// as a heading, a list item or a fence if it opened a body line.
pub(crate) fn needs_quote(text: &str) -> bool {
    text.contains('\n')
        || text.contains('\r')
        || text.starts_with('#')
        || text.starts_with("- ")
        || text.starts_with("```")
        || text.starts_with('>')
}

/// Render a string as a standalone paragraph, blockquoted when
/// the neutralization rule requires it.
pub(crate) fn push_text(lines: &mut Vec<String>, text: &str) {
    if needs_quote(text) {
        push_quoted(lines, text);
    } else {
        lines.push(text.to_owned());
    }
}

/// Render a string after an authored label, inline when it is a
/// single line and blockquoted under the label when it is not.
pub(crate) fn push_labelled(lines: &mut Vec<String>, label: &str, text: &str) {
    if needs_quote(text) {
        lines.push(label.to_owned());
        push_quoted(lines, text);
    } else {
        lines.push(format!("{label} {text}"));
    }
}

/// Render an expression text after an authored label, in backticks
/// when it is a single line and blockquoted under the label when
/// it is not.
pub(crate) fn push_code(lines: &mut Vec<String>, label: &str, text: &str) {
    if needs_quote(text) {
        lines.push(label.to_owned());
        push_quoted(lines, text);
    } else {
        lines.push(format!("{label} `{text}`"));
    }
}

/// Render a verbatim span inside a fenced block, the whole block
/// blockquoted line by line, because the claim scanner reads
/// fences as ordinary lines and only the quotation prefix keeps a
/// document line from standing at the start of a body line.
pub(crate) fn push_fence(lines: &mut Vec<String>, span: &str) {
    lines.push("> ```".to_owned());
    push_quoted(lines, span);
    lines.push("> ```".to_owned());
}

/// Render a string blockquoted in full, each of its lines prefixed
/// as a quotation, the neutralization rule's one move.
pub(crate) fn push_quoted(lines: &mut Vec<String>, text: &str) {
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            lines.push(">".to_owned());
        } else {
            lines.push(format!("> {line}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_yaml, slug_of};

    #[test]
    fn slug_derivation_collapses_and_trims() {
        assert_eq!(slug_of("scott_model"), "scott-model");
        assert_eq!(slug_of("Sales  Data!"), "sales-data");
        assert_eq!(slug_of("ecommerce_analytics"), "ecommerce-analytics");
        assert_eq!(slug_of("!!!"), "");
        assert_eq!(slug_of("Index"), "index");
    }

    #[test]
    fn block_scalars_carry_literal_folded_and_strip_forms() {
        let node = parse_yaml("a: |\n  one\n  two\nb: |-\n  three\nc: >\n  four\n  five\n")
            .expect("block scalars parse");
        let entries = node.as_map().expect("root is a mapping");
        assert_eq!(entries[0].1.as_scalar(), Some("one\ntwo\n"));
        assert_eq!(entries[1].1.as_scalar(), Some("three"));
        assert_eq!(entries[2].1.as_scalar(), Some("four five\n"));
    }

    #[test]
    fn plain_scalars_fold_their_continuations() {
        let node = parse_yaml("a: one\n  two\n\n  three\nb: 2\n").expect("document parses");
        let entries = node.as_map().expect("root is a mapping");
        assert_eq!(entries[0].1.as_scalar(), Some("one two\nthree"));
        assert_eq!(entries[1].1.as_scalar(), Some("2"));
    }

    #[test]
    fn quoted_scalars_span_lines_and_resolve_escapes() {
        let node =
            parse_yaml("a: '{\n  \"x\": 1\n}'\nb: \"tab\\there\"\n").expect("document parses");
        let entries = node.as_map().expect("root is a mapping");
        assert_eq!(entries[0].1.as_scalar(), Some("{ \"x\": 1 }"));
        assert_eq!(entries[1].1.as_scalar(), Some("tab\there"));
        assert_eq!(entries[0].1.span, "'{\n  \"x\": 1\n}'");
    }

    #[test]
    fn flow_sequences_and_empty_collections_parse() {
        let node = parse_yaml("a: [x, y z, 'q, r']\nb: []\nc: {}\n").expect("document parses");
        let entries = node.as_map().expect("root is a mapping");
        let items = entries[0].1.as_list().expect("a flow list");
        assert_eq!(items.len(), 3);
        assert_eq!(items[1].as_scalar(), Some("y z"));
        assert_eq!(items[2].as_scalar(), Some("q, r"));
        assert_eq!(entries[1].1.as_list().expect("an empty list").len(), 0);
        assert_eq!(entries[2].1.as_map().expect("an empty map").len(), 0);
    }

    #[test]
    fn sequences_of_mappings_parse_at_the_content_column() {
        let node = parse_yaml("items:\n  - name: one\n    size: 2\n  - name: two\n")
            .expect("document parses");
        let items = node
            .get("items")
            .and_then(super::Node::as_list)
            .expect("items list");
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0].get("size").and_then(super::Node::as_scalar),
            Some("2")
        );
        assert_eq!(
            items[1].get("name").and_then(super::Node::as_scalar),
            Some("two")
        );
    }

    #[test]
    fn double_quoted_scalars_drop_their_escaped_breaks() {
        let document = ["a: \"abc\\", "  def\"", "b: \"one", "  two\""].join("\n") + "\n";
        let node = parse_yaml(&document).expect("document parses");
        let entries = node.as_map().expect("root is a mapping");
        assert_eq!(entries[0].1.as_scalar(), Some("abcdef"));
        assert_eq!(entries[1].1.as_scalar(), Some("one two"));
    }

    #[test]
    fn folded_block_scalars_keep_breaks_around_more_indented_lines() {
        let node = parse_yaml("a: >\n  one\n    indented\n  two\n").expect("document parses");
        let entries = node.as_map().expect("root is a mapping");
        assert_eq!(entries[0].1.as_scalar(), Some("one\n  indented\ntwo\n"));
    }

    #[test]
    fn a_mapping_entry_inside_a_plain_scalar_is_refused() {
        let error = parse_yaml("a: one\n  key: value\n").expect_err("the document is refused");
        assert!(
            error.contains("plain scalar"),
            "the refusal names the plain scalar, got: {error}"
        );
    }

    #[test]
    fn the_subset_refusals_name_their_constructs() {
        let cases: [(&str, &str); 7] = [
            ("a: &anchor 1\n", "anchor"),
            ("a: *alias\n", "alias"),
            ("a: !tag 1\n", "tag"),
            ("a: {b: 1}\n", "flow mapping"),
            ("a: 1\na: 2\n", "duplicate key a"),
            ("a: |+\n  x\n", "keep chomping"),
            ("a: 1\n---\nb: 2\n", "multi-document"),
        ];
        for (document, phrase) in cases {
            let error = parse_yaml(document).expect_err("the document is refused");
            assert!(
                error.contains(phrase),
                "the refusal for {document:?} names {phrase}, got: {error}"
            );
        }
        assert!(matches!(
            parse_yaml("a: [1, 2\n").expect_err("unclosed flow"),
            error if error.contains("never closes")
        ));
    }
}
