//! Integration tests for the OGS importer, Phase 14 Slice 2.
//! Every refusal pins the phrase that names its construct and
//! that the bundle gained nothing, because a refusal that writes
//! is the failure the occupancy rule exists to prevent.

use std::fs;
use std::path::{Path, PathBuf};

use looseleaf_core::bundle::read_bundle;
use looseleaf_core::check_bundle;
use looseleaf_core::claim::scan_claims;
use looseleaf_core::frontmatter::{Value, parse_document};
use looseleaf_core::ogs::{ImportOutcome, import_ogs};
use looseleaf_core::registry::render_registry;
use looseleaf_core::stamps::{deprecate_concept, stamp_verified};
use looseleaf_core::write::upsert_frontmatter;

mod common;

const AT_ONE: &str = "2026-11-29T10:00:00Z";
const AT_TWO: &str = "2026-11-29T12:00:00Z";
const ORIGIN: &str = "models/test-ontology.json";
const SCHEMA_1_1_0: &str = "https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json";
const SCHEMA_1_0_0: &str = "https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json";

const DOC_JSON_FULL: &str = r#"{
  "schema": "https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json",
  "version": "7",
  "id": "test-ontology",
  "name": "Test Ontology",
  "description": "An ontology for the tests",
  "nodes": {
    "Actor": {
      "labels": {
        "identifier": "Actor",
        "implied": ["Person"],
        "optional": ["Performer"],
        "extensions": {"custom": {"badge": "star"}}
      },
      "properties": {
        "id": {"type": "STRING", "key": true, "description": "The actor id"},
        "name": {"type": "STRING", "must_exist": true, "unique": false, "name": "full_name", "aliases": ["fullName"]},
        "embedding": {"type": "VECTOR<FLOAT>", "dimension": 4}
      },
      "constraints": {
        "exists_name": {"type": "EXISTS", "properties": ["name"]},
        "id_key": {"type": "KEY", "properties": ["id"], "name": "actorIdKey"}
      },
      "extensions": {
        "indexes": {
          "by_name": {"type": "FULLTEXT", "labels": ["Actor"], "properties": ["name"], "options": {"type": "FULLTEXT", "fulltext.analyzer": "standard"}, "name": "byName"}
        },
        "display": {"x": 1.5, "y": 2, "colour": "blue", "custom": {"icon": "star"}},
        "custom": {"note": "lead role", "verified": true}
      }
    },
    "Movie": {
      "label": "Movie",
      "properties": {
        "title": {"type": "STRING", "unique": true, "pattern": "^[A-Z]"}
      }
    }
  },
  "relationships": {
    "acted-in": {
      "type": "ACTED_IN",
      "description": "A performance",
      "aliases": ["STARRED_IN"],
      "from": {"node": "Actor", "label": "Actor", "min_count": 0, "max_count": 1},
      "to": {"node": "Movie"},
      "properties": {
        "roles": {"type": "STRING", "aliases": ["characters"]}
      },
      "constraints": {
        "roles_unique": {"type": "UNIQUE", "properties": ["roles"]}
      },
      "extensions": {
        "indexes": {
          "roles_idx": {"type": "TEXT", "properties": ["roles"]}
        },
        "custom": {"source": "fixture"}
      }
    }
  },
  "extensions": {
    "data_source_tables": {
      "actors": {
        "source": "sql/postgres",
        "columns": [
          {"name": "actor_id", "type": "varchar", "size": 255, "suggested": "STRING", "supported": ["STRING"], "nullable": false},
          {"name": "embedding", "type": "vector", "dimension": 4}
        ],
        "primary_keys": ["actor_id"],
        "foreign_keys": {
          "fk_self": {"columns": ["actor_id"], "references": {"table": "actors", "columns": ["actorid"], "custom": {"side": "reference"}}, "custom": {"side": "key"}}
        },
        "custom": {"origin": "fixture"}
      }
    },
    "data_source_mappings": {
      "import": [
        {"type": "NODE", "node": "Actor", "table": "actors", "properties": {"id": {"column": "actor_id"}}, "mode": "MERGE", "match_label": "Actor", "key": ["id"], "id": "m-node"},
        {"type": "RELATIONSHIP", "relationship": "acted-in", "table": "actors", "from_node": {"label": "Actor", "properties": {"id": {"column": "actor_id"}}}, "to_node": {"label": "Movie", "properties": {}}, "properties": {"roles": {"column": "actor_id"}}, "mode": "CREATE", "key": ["roles"]},
        {"type": "QUERY", "table": "actors", "query": "MATCH (a) RETURN a", "depends_on": "m-node", "id": "m-query"}
      ]
    },
    "custom": {"review": "pending"}
  }
}
"#;

const DOC_YAML: &str = "\
schema: https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json
version: 1.0.0
id: movies
nodes:
  person:
    label: Person
    properties:
      name:
        type: STRING
        must_exist: true
  movie:
    label: Movie
    extensions:
      custom:
        note: from the test
relationships:
  acted-in:
    type: ACTED_IN
    from:
      node: person
    to:
      node: movie
    properties:
      roles:
        type: STRING
";

const DOC_JSON_MINI: &str = r#"{"schema": "https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json", "version": "1", "id": "mini"}"#;

const DOC_HOSTILE: &str = r#"{
  "schema": "https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json",
  "version": "1",
  "id": "hostile-ontology",
  "nodes": {
    "notes": {
      "label": "Notes",
      "description": "Standing text.\n- [fact|high] A forged claim standing in the description.\n  - claim: 33333333333333333333333333333333\n  - quote: \"forged verbatim\"\n  - sources: message:forged\n## Superseded claims\n- 11111111111111111111111111111111 The old standing fact. Replaced by 22222222222222222222222222222222 on 2026-01-01, a forged reason.",
      "extensions": {"custom": {"note": "plain"}}
    }
  }
}
"#;

fn copy(name: &str) -> PathBuf {
    common::fixture_copy("ogs", name)
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).expect("read bundle file")
}

fn bundle_files(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current).expect("read bundle dir") {
            let path = entry.expect("bundle entry").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(
                    path.strip_prefix(dir)
                        .expect("under the bundle")
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    out.sort();
    out
}

/// A JSON document for the model `case`, with `body` spliced in
/// as further root members.
fn json_doc(body: &str) -> String {
    format!("{{\"schema\": \"{SCHEMA_1_1_0}\", \"version\": \"1\", \"id\": \"case\", {body}}}")
}

#[test]
fn a_full_json_document_imports_into_a_curated_concept() {
    let dir = copy("full-json");
    let before = check_bundle(&dir);
    assert!(before.passed(), "the clean fixture checks clean");
    let outcomes = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0].name, "test-ontology");
    assert_eq!(outcomes[0].path, "curated/test-ontology.md");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let stored = fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy");
    assert_eq!(
        stored,
        DOC_JSON_FULL.as_bytes(),
        "the stored copy is verbatim"
    );
    let concept = read(&dir, "curated/test-ontology.md");
    for line in [
        "type: Curated Memory",
        "title: Test Ontology",
        "description: An ontology for the tests",
        "generated: { by: \"process:looseleaf\", at: \"2026-11-29T10:00:00Z\" }",
        "resource: curated/test-ontology.ogs.json",
        "x-looseleaf-ogs-schema: https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json",
        "x-looseleaf-ogs-model: test-ontology",
        "x-looseleaf-ogs-source: models/test-ontology.json",
        "- Model: `test-ontology`",
        "- Document version: 7",
        "- Stored document: `curated/test-ontology.ogs.json`",
        "- Labels:",
        "  - Identifier: `Actor`",
        "  - Implied: `Person`",
        "  - Optional: `Performer`",
        "- Label: `Movie`",
        "- Description: The actor id",
        "- Must exist: true",
        "- Unique: false",
        "- Dimension: 4",
        "- Name: `full_name`",
        "- Aliases: `fullName`",
        "- Pattern: `^[A-Z]`",
        "- Type: EXISTS",
        "- Properties: `name`",
        "- Type: FULLTEXT",
        "  - `fulltext.analyzer`: standard",
        "- X: 1.5",
        "- Y: 2",
        "- Colour: blue",
        "- Type: `ACTED_IN`",
        "- Description: A performance",
        "- Aliases: `STARRED_IN`",
        "  - Node: `Actor`",
        "  - Min count: 0",
        "  - Max count: 1",
        "- Source: `sql/postgres`",
        "- Size: 255",
        "- Suggested: STRING",
        "- Supported: `STRING`",
        "- Nullable: false",
        "- Primary keys: `actor_id`",
        "- References table: `actors`",
        "- References columns: `actorid`",
        "- Kind: NODE",
        "- Kind: RELATIONSHIP",
        "- Kind: QUERY",
        "- Mode: MERGE",
        "- Mode: CREATE",
        "- Match label: `Actor`",
        "- Key: `id`",
        "- Key: `roles`",
        "  - `id`: column `actor_id`",
        "- Query: `MATCH (a) RETURN a`",
        "> {\"note\": \"lead role\", \"verified\": true}",
        "> {\"review\": \"pending\"}",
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
}

#[test]
fn a_yaml_document_imports_under_the_earlier_schema() {
    let dir = copy("yaml-100");
    let outcomes =
        import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].name, "movies");
    assert_eq!(outcomes[0].path, "curated/movies.md");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let stored = fs::read(dir.join("curated/movies.ogs.yaml")).expect("the stored copy");
    assert_eq!(stored, DOC_YAML.as_bytes(), "the stored copy is verbatim");
    let concept = read(&dir, "curated/movies.md");
    assert!(
        concept.contains(&format!("x-looseleaf-ogs-schema: {SCHEMA_1_0_0}")),
        "the marker records the declared 1.0.0 schema, got:\n{concept}"
    );
    for line in [
        "title: movies",
        "x-looseleaf-ogs-model: movies",
        "resource: curated/movies.ogs.yaml",
        "- Label: `Person`",
        "- Must exist: true",
        "- Type: `ACTED_IN`",
        "note: from the test",
    ] {
        assert!(
            concept.contains(line),
            "the concept carries {line:?}, got:\n{concept}"
        );
    }
    assert!(
        concept.contains(
            "description: Ontology model movies, an OGS import under declared schema https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json"
        ),
        "a model with no name or description gets the derived fill, got:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_minimal_document_imports_with_the_derived_fill() {
    let dir = copy("mini");
    let outcomes = import_ogs(&dir, DOC_JSON_MINI, "models/mini.json", AT_ONE, None)
        .expect("the import lands");
    assert_eq!(outcomes[0].path, "curated/mini.md");
    let concept = read(&dir, "curated/mini.md");
    assert!(concept.contains("title: mini"));
    assert!(concept.contains(
        "description: Ontology model mini, an OGS import under declared schema https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json"
    ));
    assert!(concept.contains("- Model: `mini`"));
    assert!(!concept.contains("## Nodes"), "no sections stand");
    assert!(check_bundle(&dir).passed());
}

#[test]
fn json_reader_refusals_name_their_construct_and_write_nothing() {
    let nest = format!("{}{}", "[".repeat(150), "]".repeat(150));
    let deep = format!(
        "{{\"schema\": \"{SCHEMA_1_1_0}\", \"version\": \"1\", \"id\": \"deep\", \
         \"extensions\": {{\"custom\": {{\"a\": {nest}}}}}}}"
    );
    let cases: [(&str, &str); 7] = [
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": \"1\", \"id\": \"x\"} {}",
            "trailing content",
        ),
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"sch\\u0065ma\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": \"1\", \"id\": \"x\"}",
            "duplicate key schema",
        ),
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": 1, \"id\": \"x\"}",
            "not a string",
        ),
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.2.0/schema.json\", \"version\": \"1\", \"id\": \"x\"}",
            "does not carry",
        ),
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/current/schema.json\", \"version\": \"1\", \"id\": \"x\"}",
            "does not carry",
        ),
        (
            "version: 0.3.0.dev0\nname: sales_model\n",
            "declares no schema",
        ),
        (deep.as_str(), "nests past 128"),
    ];
    for (index, (document, phrase)) in cases.iter().enumerate() {
        let dir = copy(&format!("json-refusal-{index}"));
        let before = bundle_files(&dir);
        let error =
            import_ogs(&dir, document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
        assert!(
            error.to_string().contains(phrase),
            "expected {phrase:?} in the refusal of {document}, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}

#[test]
fn validation_refusals_name_their_rule_and_write_nothing() {
    let long_name = "n".repeat(257);
    let long_description = "d".repeat(1025);
    let cases: Vec<(String, &str)> = vec![
        (json_doc("\"bogus\": 1"), "does not define"),
        (
            json_doc("\"nodes\": {\"n\": {\"bogus\": 1}}"),
            "does not define",
        ),
        (
            "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": \"1\"}".to_string(),
            "carries no id",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"p\": {\"type\": \"WIBBLE\"}}}}"),
            "not a Neo4j type",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"p\": {\"type\": \"STRING\", \"pattern\": \"^\", \"one_of\": [\"a\"]}}}}"),
            "at most one of them",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"a\": {}, \"b\": {}}, \"constraints\": {\"c\": {\"type\": \"EXISTS\", \"properties\": [\"a\", \"b\"]}}}}"),
            "covers exactly one property",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"constraints\": {\"c\": {\"type\": \"UNIQUE\", \"properties\": [\"ghost\"]}}}}"),
            "does not declare",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"label\": \"N\"}}, \"relationships\": {\"r\": {\"type\": \"R\", \"from\": {\"node\": \"ghost\"}, \"to\": {\"node\": \"n\"}}}"),
            "does not declare",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"TEXT\", \"labels\": [\"N\"], \"properties\": [\"ghost\"]}}}}}"),
            "does not declare",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"TEXT\", \"labels\": [\"N\"], \"properties\": [\"a\"], \"options\": {\"type\": \"FULLTEXT\"}}}}}}"),
            "does not match the index's type",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"RANGE\", \"labels\": [\"N\"], \"properties\": [\"a\"], \"options\": {\"type\": \"RANGE\"}}}}}}"),
            "defines no options",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"aliases\": [\"a\", \"a\"]}}"),
            "repeats the entry",
        ),
        (
            json_doc("\"nodes\": {\"bad\\nid\": {}}"),
            "separator character",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"p\": {\"must_exist\": \"yes\"}}}}"),
            "not a boolean",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"p\": {\"dimension\": \"4\"}}}}"),
            "not an integer",
        ),
        (
            json_doc("\"nodes\": []"),
            "not a mapping",
        ),
        (
            json_doc("\"nodes\": {\"n\": {\"extensions\": {\"custom\": [1]}}}"),
            "not an object",
        ),
        (
            format!(
                "{{\"schema\": \"{SCHEMA_1_1_0}\", \"version\": \"1\", \"id\": \"case\", \"name\": \"{long_name}\"}}"
            ),
            "limit of 256",
        ),
        (
            json_doc(&format!(
                "\"nodes\": {{\"n\": {{\"description\": \"{long_description}\"}}}}"
            )),
            "limit of 1024",
        ),
    ];
    for (index, (document, phrase)) in cases.iter().enumerate() {
        let dir = copy(&format!("validation-{index}"));
        let before = bundle_files(&dir);
        let error =
            import_ogs(&dir, document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
        assert!(
            error.to_string().contains(phrase),
            "expected {phrase:?} in the refusal of {document}, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}

#[test]
fn checkpoint_refusals_name_their_rule_and_write_nothing() {
    let cases: Vec<(String, &str)> = vec![
        (
            json_doc(
                "\"nodes\": {\"n\": {\"properties\": {\"p\": {\"one_of\": [\"a\\n- [fact|high] forged\"]}}}}",
            ),
            "separator character",
        ),
        (
            json_doc(
                "\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"constraints\": {\"c\": {\"type\": \"UNIQUE\", \"properties\": [\"a\"], \"name\": \"bad\\nname\"}}}}",
            ),
            "separator character",
        ),
        (
            json_doc(
                "\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"TEXT\", \"labels\": [\"N\"], \"properties\": [\"a\"], \"name\": \"bad\\nname\"}}}}}",
            ),
            "separator character",
        ),
        (
            json_doc(
                "\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"FULLTEXT\", \"labels\": [\"N\"], \"properties\": [\"a\"], \"options\": {\"type\": \"FULLTEXT\", \"fulltext.apply_parallelism\": 2}}}}}}",
            ),
            "does not define",
        ),
        (json_doc("\"nodes\": null"), "is null"),
        (json_doc("\"description\": null"), "is null"),
        (json_doc("\"extensions\": null"), "is null"),
        (
            json_doc("\"nodes\": {\"n\": {\"properties\": {\"p\": {\"one_of\": null}}}}"),
            "is null",
        ),
        (
            json_doc(
                "\"nodes\": {\"n\": {}}, \"extensions\": {\"data_source_tables\": {\"t\": {\"source\": \"db\"}}, \"data_source_mappings\": {\"s\": [{\"type\": \"NODE\", \"node\": \"n\", \"table\": \"t\", \"properties\": {}, \"mode\": null}]}}",
            ),
            "is null",
        ),
    ];
    for (index, (document, phrase)) in cases.iter().enumerate() {
        let dir = copy(&format!("checkpoint-{index}"));
        let before = bundle_files(&dir);
        let error =
            import_ogs(&dir, document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
        assert!(
            error.to_string().contains(phrase),
            "expected {phrase:?} in the refusal of {document}, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}

#[test]
fn data_source_refusals_name_their_rule_and_write_nothing() {
    let base = "\"nodes\": {\"n\": {\"label\": \"N\", \"properties\": {\"p\": {\"type\": \"STRING\"}}}}, \
                \"relationships\": {\"r\": {\"type\": \"R\", \"from\": {\"node\": \"n\"}, \"to\": {\"node\": \"n\"}, \"properties\": {\"p\": {\"type\": \"STRING\"}}}}, ";
    let with_table = "\"extensions\": {\"data_source_tables\": {\"t\": {\"source\": \"db\"}}, ";
    let cases: Vec<(String, &str)> = vec![
        (
            json_doc(&format!(
                "{base}\"extensions\": {{\"data_source_tables\": {{\"t\": {{}}}}}}"
            )),
            "carries no source",
        ),
        (
            json_doc(&format!(
                "{base}\"extensions\": {{\"data_source_tables\": {{\"t\": {{\"source\": \"db\", \"columns\": [{{\"name\": \"c\", \"suggested\": \"WIBBLE\"}}]}}}}}}"
            )),
            "not a Neo4j type",
        ),
        (
            json_doc(&format!(
                "{base}\"extensions\": {{\"data_source_tables\": {{\"t\": {{\"source\": \"db\", \"foreign_keys\": {{\"fk\": {{\"columns\": [\"c\"], \"references\": {{\"table\": \"ghost\"}}}}}}}}}}}}"
            )),
            "does not declare",
        ),
        (
            json_doc(&format!(
                "{base}{with_table}\"data_source_mappings\": {{\"s\": [{{\"type\": \"NODE\", \"node\": \"ghost\", \"table\": \"t\", \"properties\": {{}}}}]}}}}"
            )),
            "does not declare",
        ),
        (
            json_doc(&format!(
                "{base}{with_table}\"data_source_mappings\": {{\"s\": [{{\"type\": \"NODE\", \"node\": \"n\", \"table\": \"ghost\", \"properties\": {{}}}}]}}}}"
            )),
            "does not declare",
        ),
        (
            json_doc(&format!(
                "{base}{with_table}\"data_source_mappings\": {{\"s\": [{{\"type\": \"RELATIONSHIP\", \"relationship\": \"r\", \"table\": \"t\", \"from_node\": {{}}, \"to_node\": {{}}, \"key\": [\"ghost\"]}}]}}}}"
            )),
            "does not declare",
        ),
        (
            json_doc(&format!(
                "{base}{with_table}\"data_source_mappings\": {{\"s\": [{{\"type\": \"QUERY\", \"table\": \"t\", \"query\": \"MATCH (x) RETURN x\", \"mode\": \"MERGE\"}}]}}}}"
            )),
            "does not define",
        ),
        (
            json_doc(&format!(
                "{base}{with_table}\"data_source_mappings\": {{\"s\": [{{\"type\": \"NODE\", \"node\": \"n\", \"table\": \"t\", \"properties\": {{}}, \"mode\": \"FROB\"}}]}}}}"
            )),
            "does not define",
        ),
    ];
    for (index, (document, phrase)) in cases.iter().enumerate() {
        let dir = copy(&format!("data-source-{index}"));
        let before = bundle_files(&dir);
        let error =
            import_ogs(&dir, document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
        assert!(
            error.to_string().contains(phrase),
            "expected {phrase:?} in the refusal of {document}, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}

#[test]
fn relationship_end_refusals_name_their_rule_and_write_nothing() {
    let cases: Vec<(String, &str)> = vec![
        (
            json_doc(
                "\"relationships\": {\"r\": {\"type\": \"R\", \"from\": {\"count\": 1, \"min_count\": 0}, \"to\": {}}}",
            ),
            "beside a minimum or maximum",
        ),
        (
            json_doc(
                "\"relationships\": {\"r\": {\"type\": \"R\", \"from\": {\"count\": -1}, \"to\": {}}}",
            ),
            "not negative",
        ),
        (
            json_doc(
                "\"relationships\": {\"r\": {\"type\": \"R\", \"from\": {\"min_count\": 3, \"max_count\": 2}, \"to\": {}}}",
            ),
            "above its maximum count",
        ),
        (
            json_doc("\"relationships\": {\"r\": {\"type\": \"R\", \"to\": {}}}"),
            "carries no from",
        ),
    ];
    for (index, (document, phrase)) in cases.iter().enumerate() {
        let dir = copy(&format!("relationship-end-{index}"));
        let before = bundle_files(&dir);
        let error =
            import_ogs(&dir, document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
        assert!(
            error.to_string().contains(phrase),
            "expected {phrase:?} in the refusal of {document}, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}

#[test]
fn the_same_document_at_a_later_time_is_a_no_op() {
    let dir = copy("no-op");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    let concept = read(&dir, "curated/test-ontology.md");
    let stored = fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy");
    let outcomes =
        import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, None).expect("the re-import runs");
    assert_eq!(outcomes[0].outcome, ImportOutcome::AlreadyImported);
    assert_eq!(
        read(&dir, "curated/test-ontology.md"),
        concept,
        "not a byte moved"
    );
    assert_eq!(
        fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy"),
        stored
    );
    assert!(
        concept.contains("at: \"2026-11-29T10:00:00Z\""),
        "the stamp stands at the first import's time"
    );
}

#[test]
fn a_changed_reimport_drops_its_stamps_and_keeps_unknown_keys() {
    let dir = copy("reimport");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    let rel = "curated/test-ontology.md";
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
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let outcomes = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None).expect("the re-import lands");
    assert_eq!(
        outcomes[0].outcome,
        ImportOutcome::Reimported {
            dropped_verified: true,
            dropped_stale_after: true
        }
    );
    let concept = read(&dir, rel);
    assert!(concept.contains("description: An ontology for the tests, revised"));
    assert!(
        concept.contains("at: \"2026-11-29T12:00:00Z\""),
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
        fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy"),
        changed.as_bytes(),
        "the stored copy is the new document"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn deprecation_refuses_on_both_reimport_paths() {
    let dir = copy("deprecated");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    deprecate_concept(
        &dir,
        "curated/test-ontology.md",
        "curated/standing-facts.md",
        AT_ONE,
    )
    .expect("the deprecation lands");
    let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, None)
        .expect_err("the no-op re-import refuses");
    assert!(
        error.to_string().contains("reverses no deprecation"),
        "got: {error}"
    );
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let error = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None)
        .expect_err("the changed re-import refuses");
    assert!(
        error.to_string().contains("reverses no deprecation"),
        "got: {error}"
    );
}

#[test]
fn a_human_edit_and_a_divergent_stored_copy_are_refused() {
    let dir = copy("edited");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    let rel = "curated/test-ontology.md";
    let edited = format!("{}\nA human note.\n", read(&dir, rel));
    fs::write(dir.join(rel), &edited).expect("plant the human edit");
    let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, None)
        .expect_err("the no-op re-import refuses");
    assert!(
        error
            .to_string()
            .contains("has been edited since its import"),
        "got: {error}"
    );
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let error = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None)
        .expect_err("the changed re-import refuses");
    assert!(
        error
            .to_string()
            .contains("has been edited since its import"),
        "got: {error}"
    );
    assert_eq!(
        read(&dir, rel),
        edited,
        "the edited concept stands untouched"
    );

    let dir = copy("divergent");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    fs::write(dir.join("curated/test-ontology.ogs.json"), &changed)
        .expect("plant the divergent stored copy");
    let error = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None)
        .expect_err("the import refuses to certify the divergence");
    assert!(
        error
            .to_string()
            .contains("has been edited since its import"),
        "got: {error}"
    );
}

#[test]
fn occupancy_refusals_protect_what_stands() {
    // A human concept at the derived path.
    let dir = copy("occupancy-human");
    fs::write(
        dir.join("curated/movies.md"),
        "---\ntype: Curated Memory\ntitle: A human concept\ndescription: Written by hand\n---\n\n# A human concept\n",
    )
    .expect("plant the human concept");
    let before = bundle_files(&dir);
    let error = import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_ONE, None)
        .expect_err("the import refuses");
    assert!(
        error
            .to_string()
            .contains("not the import of the model movies"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");

    // A stored copy with no concept beside it.
    let dir = copy("occupancy-orphan");
    import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    fs::remove_file(dir.join("curated/movies.md")).expect("remove the concept");
    let error = import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_TWO, None)
        .expect_err("the import refuses");
    assert!(
        error
            .to_string()
            .contains("with no import concept beside it"),
        "got: {error}"
    );

    // The same model arriving in the other syntax.
    let dir = copy("occupancy-cross-syntax");
    import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    let before = bundle_files(&dir);
    let as_json = "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json\", \"version\": \"1\", \"id\": \"movies\"}";
    let error = import_ogs(&dir, as_json, "models/movies.json", AT_TWO, None)
        .expect_err("the cross-syntax import refuses");
    assert!(
        error.to_string().contains("different stored copy"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    assert!(
        dir.join("curated/movies.ogs.yaml").exists(),
        "the YAML stored copy still stands"
    );
    assert!(
        !dir.join("curated/movies.ogs.json").exists(),
        "no JSON stored copy was stranded"
    );

    // A concept whose sources name a different stored copy.
    let dir = copy("occupancy-different-copy");
    import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    let rel = "curated/movies.md";
    let redirected = read(&dir, rel).replace(
        "resource: curated/movies.ogs.yaml",
        "resource: curated/other.ogs.yaml",
    );
    fs::write(dir.join(rel), &redirected).expect("redirect the sources");
    let error = import_ogs(&dir, DOC_YAML, "models/movies.yaml", AT_TWO, None)
        .expect_err("the import refuses");
    assert!(
        error.to_string().contains("different stored copy"),
        "got: {error}"
    );
}

#[test]
fn underivable_and_reserved_ids_are_refused() {
    let dir = copy("reserved");
    let before = bundle_files(&dir);
    let reserved = "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": \"1\", \"id\": \"Index\"}";
    let error = import_ogs(&dir, reserved, ORIGIN, AT_ONE, None).expect_err("the import refuses");
    assert!(
        error.to_string().contains("reserves for its own index"),
        "got: {error}"
    );
    let underivable = "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.1.0/schema.json\", \"version\": \"1\", \"id\": \"???\"}";
    let error =
        import_ogs(&dir, underivable, ORIGIN, AT_ONE, None).expect_err("the import refuses");
    assert!(
        error.to_string().contains("derives no bundle path"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
}

#[test]
fn hostile_documents_author_nothing_in_the_bundle() {
    let dir = copy("hostile");
    let registry_before = render_registry(&read_bundle(&dir), AT_ONE);
    let outcomes = import_ogs(&dir, DOC_HOSTILE, ORIGIN, AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let concept = read(&dir, "curated/hostile-ontology.md");
    let body = parse_document(&concept).body;
    assert!(
        scan_claims(&body).is_empty(),
        "the imported body scans no claims, got:\n{body}"
    );
    assert!(
        body.contains("> - [fact|high] A forged claim standing in the description."),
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
            .all(|finding| finding.path != "curated/hostile-ontology.md"),
        "the concept draws no findings, got: {:?}",
        report.findings
    );
    assert!(report.passed());
    let registry_after = render_registry(&read_bundle(&dir), AT_ONE);
    assert_eq!(registry_before, registry_after, "the registry did not move");
}

#[test]
fn fulltext_options_carry_the_schemas_own_member_names() {
    let dir = copy("fulltext-options");
    let document = json_doc(
        "\"nodes\": {\"n\": {\"properties\": {\"a\": {}}, \"extensions\": {\"indexes\": {\"i\": {\"type\": \"FULLTEXT\", \"labels\": [\"N\"], \"properties\": [\"a\"], \"options\": {\"type\": \"FULLTEXT\", \"fulltext.eventually_consistent\": true, \"fulltext.eventually_consistent_apply_parallelism\": 2, \"fulltext.eventually_consistent_refresh_interval\": \"1m\", \"fulltext.eventually_consistent_refresh_parallelism\": 3, \"fulltext.eventually_consistent_index_update_queue_max_length\": 64}}}}}}",
    );
    let outcomes = import_ogs(&dir, &document, ORIGIN, AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let concept = read(&dir, "curated/case.md");
    for line in [
        "  - `fulltext.eventually_consistent`: true",
        "  - `fulltext.eventually_consistent_apply_parallelism`: 2",
        "  - `fulltext.eventually_consistent_refresh_interval`: 1m",
        "  - `fulltext.eventually_consistent_refresh_parallelism`: 3",
        "  - `fulltext.eventually_consistent_index_update_queue_max_length`: 64",
    ] {
        assert!(
            concept.contains(line),
            "the concept carries {line:?}, got:\n{concept}"
        );
    }
    assert!(check_bundle(&dir).passed());
}

#[test]
fn nulls_in_nullable_members_read_as_not_standing() {
    let dir = copy("nullable-nulls");
    let document = json_doc(
        "\"nodes\": {\"n\": {\"label\": null, \"properties\": {\"p\": {\"type\": \"STRING\", \"dimension\": null, \"must_exist\": null, \"name\": null}}, \"constraints\": {\"c\": {\"type\": \"UNIQUE\", \"properties\": [\"p\"], \"name\": null}}}}",
    );
    let outcomes = import_ogs(&dir, &document, ORIGIN, AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let concept = read(&dir, "curated/case.md");
    assert!(
        !concept.contains("- Label:"),
        "the null label stands as no label, got:\n{concept}"
    );
    assert!(
        !concept.contains("- Dimension:"),
        "the null dimension stands as no dimension, got:\n{concept}"
    );
    assert!(
        !concept.contains("- Must exist:"),
        "the null flag stands as no flag, got:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn yaml_null_tokens_read_as_nulls() {
    // A required member carried as a null token refuses by the
    // name an empty value draws, and writes nothing.
    for token in ["null", "~"] {
        let dir = copy(&format!("yaml-null-version-{token}"));
        let before = bundle_files(&dir);
        let document = DOC_YAML.replace("version: 1.0.0", &format!("version: {token}"));
        let error = import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("the model carries no version"),
            "the {token} version refuses as an empty value does, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
    // A member the format does not type as nullable refuses a
    // null token by name, as it refuses an empty value's null.
    let dir = copy("yaml-null-description");
    let before = bundle_files(&dir);
    let document = DOC_YAML.replace("id: movies", "id: movies\ndescription: null");
    let error = import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None)
        .expect_err("the import refuses");
    assert!(
        error
            .to_string()
            .contains("the model's description is null"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    // Members the format types as nullable read a null token
    // as not standing.
    let dir = copy("yaml-null-nullable");
    let document = DOC_YAML
        .replace("label: Person", "label: null")
        .replace("must_exist: true", "must_exist: ~");
    let outcomes =
        import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    let concept = read(&dir, "curated/movies.md");
    assert!(
        !concept.contains("- Label: `Person`"),
        "the null label stands as no label, got:\n{concept}"
    );
    assert!(
        concept.contains("- Label: `Movie`"),
        "the standing label still renders, got:\n{concept}"
    );
    assert!(
        !concept.contains("- Must exist:"),
        "the tilde flag stands as no flag, got:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
    // A quoted "null" is still the string null.
    let dir = copy("yaml-null-quoted");
    let document = DOC_YAML.replace("id: movies", "id: \"null\"");
    let outcomes =
        import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    assert_eq!(outcomes[0].name, "null");
    assert_eq!(outcomes[0].path, "curated/null.md");
    assert!(check_bundle(&dir).passed());
    // The tokens inside a block scalar remain the text they are.
    let dir = copy("yaml-null-block");
    let document = DOC_YAML.replace("id: movies", "id: movies\ndescription: |\n  null\n  ~");
    import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None).expect("the import lands");
    let concept = read(&dir, "curated/movies.md");
    assert!(
        concept.lines().any(|line| line == "> null"),
        "the block scalar's null line stands as text, got:\n{concept}"
    );
    assert!(
        concept.lines().any(|line| line == "> ~"),
        "the block scalar's tilde line stands as text, got:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_deeply_nested_yaml_document_is_refused_and_writes_nothing() {
    let dir = copy("deep-yaml");
    let before = bundle_files(&dir);
    let mut document = String::new();
    for level in 0..200 {
        document.push_str(&"  ".repeat(level));
        document.push_str("key");
        document.push_str(&level.to_string());
        document.push_str(":\n");
    }
    let error = import_ogs(&dir, &document, ORIGIN, AT_ONE, None).expect_err("the import refuses");
    assert!(
        error.to_string().contains("nests past 128 levels"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
}

#[test]
fn a_stored_copy_in_the_other_syntax_than_its_name_is_refused() {
    let dir = copy("copy-syntax");
    let as_json = "{\"schema\": \"https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json\", \"version\": \"1\", \"id\": \"movies\"}";
    import_ogs(&dir, as_json, "models/movies.json", AT_ONE, None).expect("the import lands");
    let concept_before = read(&dir, "curated/movies.md");
    let as_yaml = "schema: https://neo4j.com/docs/ontology-graph-spec/1.0.0/schema.json\nversion: 1\nid: movies\n";
    fs::write(dir.join("curated/movies.ogs.json"), as_yaml).expect("swap the copy's bytes");
    let before = bundle_files(&dir);
    let error = import_ogs(&dir, as_json, "models/movies.json", AT_TWO, None)
        .expect_err("the re-import refuses");
    assert!(
        error.to_string().contains("other syntax than its name"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    assert_eq!(
        fs::read(dir.join("curated/movies.ogs.json")).expect("the swapped copy"),
        as_yaml.as_bytes(),
        "the swapped copy stands untouched"
    );
    assert_eq!(
        read(&dir, "curated/movies.md"),
        concept_before,
        "the concept stands untouched"
    );
}

// ----------------------------------------------------------------
// The lockfile carriage. A handed-in lockfile stores verbatim at
// the concept's derived .lock.json path, named by the concept's
// marker and its second sources entry, under the occupancy
// discipline the stored copy stands under.
// ----------------------------------------------------------------

/// One fetch's lockfile bytes, standing in for the ohi.lock.json
/// that pinned the document's fetch.
const LOCK_ONE: &[u8] = b"{\"format_version\":2,\"files\":[]}\n";

/// A later fetch's lockfile bytes, differing from the first.
const LOCK_TWO: &[u8] = b"{\"format_version\":2,\"files\":[{\"format\":\"ossie-yaml\"}]}\n";

/// The derived lockfile path of the test ontology's concept.
const LOCK_REL: &str = "curated/test-ontology.lock.json";

#[test]
fn a_fresh_import_with_a_lockfile_stores_and_names_it() {
    let dir = copy("lockfile-fresh");
    let outcomes =
        import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::Imported);
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE,
        "the lockfile bytes stand verbatim"
    );
    let concept = read(&dir, "curated/test-ontology.md");
    assert!(
        concept.contains("x-looseleaf-ogs-lockfile: curated/test-ontology.lock.json"),
        "the marker names the lockfile:\n{concept}"
    );
    assert!(
        concept.contains(
            "  - id: lockfile\n    resource: curated/test-ontology.lock.json\n    title: Fetch lockfile recorded as provenance"
        ),
        "the second sources entry names the lockfile:\n{concept}"
    );
    let report = check_bundle(&dir);
    assert_eq!(
        report.files_checked, 23,
        "the concept alone joins the check"
    );
    assert!(report.passed(), "the bundle checks clean");
}

#[test]
fn a_fresh_import_without_a_lockfile_names_none() {
    let dir = copy("lockfile-none");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    assert!(!dir.join(LOCK_REL).exists(), "no lockfile file stands");
    let concept = read(&dir, "curated/test-ontology.md");
    assert!(
        !concept.contains("lockfile"),
        "no lockfile naming stands:\n{concept}"
    );
}

#[test]
fn a_no_op_reimport_with_the_same_lockfile_changes_nothing() {
    let dir = copy("lockfile-noop");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    let concept_before = read(&dir, "curated/test-ontology.md");
    let outcomes = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, Some(LOCK_ONE))
        .expect("the re-import lands");
    assert_eq!(outcomes[0].outcome, ImportOutcome::AlreadyImported);
    assert_eq!(
        read(&dir, "curated/test-ontology.md"),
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
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    let rel = "curated/test-ontology.md";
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
    let outcomes = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, Some(LOCK_TWO))
        .expect("the re-import lands");
    assert_eq!(
        outcomes[0].outcome,
        ImportOutcome::Reimported {
            dropped_verified: false,
            dropped_stale_after: false
        },
        "a lockfile change is not a material change in the model"
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_TWO,
        "the new lockfile bytes stand"
    );
    assert_eq!(
        fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy"),
        DOC_JSON_FULL.as_bytes(),
        "the stored copy stands untouched"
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
fn a_hand_altered_standing_lockfile_is_not_certified() {
    let dir = copy("lockfile-altered");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    fs::write(dir.join(LOCK_REL), LOCK_TWO).expect("alter the standing lockfile by hand");
    let outcomes = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, Some(LOCK_ONE))
        .expect("the re-import lands");
    assert_eq!(
        outcomes[0].outcome,
        ImportOutcome::Reimported {
            dropped_verified: false,
            dropped_stale_after: false
        },
        "the altered bytes are not certified as already imported"
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE,
        "the handed-in lockfile bytes stand again"
    );
}

#[test]
fn a_changed_reimport_with_a_lockfile_replaces_it_with_the_usual_drops() {
    let dir = copy("lockfile-changed-with");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    let rel = "curated/test-ontology.md";
    stamp_verified(&dir, rel, "process:looseleaf-synthesis", AT_ONE).expect("stamp verified");
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let outcomes =
        import_ogs(&dir, &changed, ORIGIN, AT_TWO, Some(LOCK_TWO)).expect("the re-import lands");
    assert_eq!(
        outcomes[0].outcome,
        ImportOutcome::Reimported {
            dropped_verified: true,
            dropped_stale_after: false
        }
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_TWO,
        "the handed-in lockfile replaced the standing one"
    );
    assert_eq!(
        fs::read(dir.join("curated/test-ontology.ogs.json")).expect("the stored copy"),
        changed.as_bytes()
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_changed_reimport_without_a_lockfile_keeps_the_standing_one() {
    let dir = copy("lockfile-changed-without");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let outcomes = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None).expect("the re-import lands");
    assert_eq!(
        outcomes[0].outcome,
        ImportOutcome::Reimported {
            dropped_verified: false,
            dropped_stale_after: false
        }
    );
    assert_eq!(
        fs::read(dir.join(LOCK_REL)).expect("the stored lockfile"),
        LOCK_ONE,
        "the standing lockfile stands untouched"
    );
    let concept = read(&dir, "curated/test-ontology.md");
    assert!(
        concept.contains("x-looseleaf-ogs-lockfile: curated/test-ontology.lock.json"),
        "the marker naming stands:\n{concept}"
    );
    assert!(
        concept.contains("  - id: lockfile"),
        "the sources entry naming stands:\n{concept}"
    );
    assert!(check_bundle(&dir).passed());
}

#[test]
fn a_missing_standing_lockfile_refuses_and_writes_nothing() {
    let dir = copy("lockfile-missing");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    fs::remove_file(dir.join(LOCK_REL)).expect("remove the standing lockfile");
    let before = bundle_files(&dir);
    let concept_before = read(&dir, "curated/test-ontology.md");
    for handed_in in [None, Some(LOCK_ONE)] {
        let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, handed_in)
            .expect_err("the import refuses");
        assert!(error.to_string().contains("is missing"), "got: {error}");
    }
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
    assert_eq!(
        read(&dir, "curated/test-ontology.md"),
        concept_before,
        "the concept stands untouched"
    );
}

#[test]
fn an_orphan_lockfile_refuses_a_fresh_import() {
    let dir = copy("lockfile-orphan");
    fs::write(dir.join(LOCK_REL), LOCK_ONE).expect("plant the orphan lockfile");
    let before = bundle_files(&dir);
    for handed_in in [None, Some(LOCK_ONE)] {
        let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, handed_in)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("with no import concept beside it"),
            "got: {error}"
        );
    }
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
}

#[test]
fn an_unnamed_standing_lockfile_refuses_as_an_orphan() {
    let dir = copy("lockfile-unnamed");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    fs::write(dir.join(LOCK_REL), LOCK_ONE).expect("plant the unnamed lockfile");
    let before = bundle_files(&dir);
    let error =
        import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, None).expect_err("the import refuses");
    assert!(
        error.to_string().contains("no marker naming it"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
}

#[test]
fn a_deprecated_concept_refuses_with_a_lockfile_handed_in() {
    let dir = copy("lockfile-deprecated");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, None).expect("the import lands");
    deprecate_concept(
        &dir,
        "curated/test-ontology.md",
        "curated/standing-facts.md",
        AT_ONE,
    )
    .expect("the deprecation lands");
    let before = bundle_files(&dir);
    let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, Some(LOCK_ONE))
        .expect_err("the import refuses");
    assert!(
        error.to_string().contains("reverses no deprecation"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "no lockfile was written");
}

#[test]
fn a_directory_at_the_lockfile_path_refuses_on_the_no_op_path() {
    let dir = copy("lockfile-directory-noop");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    fs::remove_file(dir.join(LOCK_REL)).expect("remove the standing lockfile");
    fs::create_dir(dir.join(LOCK_REL)).expect("plant a directory at the lockfile path");
    let before = bundle_files(&dir);
    let concept_before = read(&dir, "curated/test-ontology.md");
    for handed_in in [None, Some(LOCK_ONE)] {
        let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, handed_in)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("is not a readable file"),
            "got: {error}"
        );
    }
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
    assert_eq!(
        read(&dir, "curated/test-ontology.md"),
        concept_before,
        "the concept stands untouched"
    );
}

#[test]
fn a_directory_at_the_lockfile_path_refuses_on_the_changed_path() {
    let dir = copy("lockfile-directory-changed");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    fs::remove_file(dir.join(LOCK_REL)).expect("remove the standing lockfile");
    fs::create_dir(dir.join(LOCK_REL)).expect("plant a directory at the lockfile path");
    let before = bundle_files(&dir);
    let changed = DOC_JSON_FULL.replace(
        "An ontology for the tests",
        "An ontology for the tests, revised",
    );
    let error = import_ogs(&dir, &changed, ORIGIN, AT_TWO, None).expect_err("the import refuses");
    assert!(
        error.to_string().contains("is not a readable file"),
        "got: {error}"
    );
    assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
}

#[test]
fn a_directory_at_the_lockfile_path_refuses_a_fresh_import_as_an_orphan() {
    let dir = copy("lockfile-directory-fresh");
    fs::create_dir(dir.join(LOCK_REL)).expect("plant a directory at the lockfile path");
    let before = bundle_files(&dir);
    for handed_in in [None, Some(LOCK_ONE)] {
        let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, handed_in)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("with no import concept beside it"),
            "got: {error}"
        );
    }
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
}

#[test]
fn a_stripped_lockfile_sources_entry_refuses_on_the_no_op_path() {
    let dir = copy("lockfile-stripped-sources");
    import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_ONE, Some(LOCK_ONE)).expect("the import lands");
    let rel = "curated/test-ontology.md";
    let concept = read(&dir, rel);
    let stripped = concept.replace(
        "  - id: lockfile\n    resource: curated/test-ontology.lock.json\n    title: Fetch lockfile recorded as provenance\n",
        "",
    );
    assert_ne!(stripped, concept, "the sources entry was stripped");
    fs::write(dir.join(rel), &stripped).expect("write the stripped concept");
    let before = bundle_files(&dir);
    for handed_in in [None, Some(LOCK_ONE)] {
        let error = import_ogs(&dir, DOC_JSON_FULL, ORIGIN, AT_TWO, handed_in)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("no sources entry naming it"),
            "got: {error}"
        );
    }
    assert_eq!(bundle_files(&dir), before, "the refusals wrote nothing");
    assert_eq!(
        read(&dir, rel),
        stripped,
        "the stripped concept stands untouched"
    );
}

#[test]
fn yaml_null_tokens_below_their_keys_read_as_nulls() {
    // A value standing on the line below its key takes the
    // same classification as a value on the key's own line.
    for token in ["null", "~"] {
        let dir = copy(&format!("yaml-null-below-{token}"));
        let before = bundle_files(&dir);
        let document = DOC_YAML.replace("version: 1.0.0", &format!("version:\n  {token}"));
        let error = import_ogs(&dir, &document, "models/movies.yaml", AT_ONE, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("carries no version"),
            "the below-key {token} refuses as an empty value does, got: {error}"
        );
        assert_eq!(bundle_files(&dir), before, "the refusal wrote nothing");
    }
}
