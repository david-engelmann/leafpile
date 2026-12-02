//! The Portable Memory reader's primitives, the bounded readers
//! and the hash the `.mem` import stands on.
//!
//! A `.mem` bundle is a directory of Canonical JSON records, one
//! JSON value per line in per-kind NDJSON streams, under a
//! manifest whose integrity rests on SHA-256 digests of the
//! exact file bytes. This module carries the primitives the
//! import is built from, each bounded and each refusing by name
//! what it cannot stand behind: a hand-written SHA-256, proven
//! against the published FIPS 180-4 example digests; a
//! Canonical JSON serializer over the strict JSON reader's
//! tree, producing the spec's canonical bytes inside the domain
//! the spec guarantees and refusing outside it; and an NDJSON
//! reader carrying one strict JSON value per line into the same
//! tree. The import itself, its verification order, its
//! rendering and its tombstone quarantine stand on these
//! primitives from Slice 2 of Phase 16 on. The governing facts
//! are the Slice 0 evidence record for the format at 1.2.0.
//!
//! The import stands in the importer family's form beside the
//! OSI and ontology imports. One curated concept stands per
//! bundle, and the bundle's whole tree is stored verbatim
//! beside the concept as its resolvable source, at the
//! concept's path with the `.md` extension replaced by `.mem`,
//! a directory where the family's stored copy is a file.
//! Verification runs whole in planning, in the spec's own
//! order: the manifest parses, the declared format is one this
//! import carries, the manifest's file list and the CHECKSUMS
//! file agree, every listed file re-hashes to the digest both
//! records name, the bundleDigest recomputes where it stands,
//! no listed path escapes the bundle, no file stands in the
//! tree that the manifest does not account for, and the
//! manifest's counts equal the records the streams carry. Any
//! failure refuses the bundle whole with nothing written. The
//! concept renders the bundle's account of itself unupgraded,
//! and a tombstone is never honoured: it renders in its own
//! section as the bundle states it, and the record it targets
//! stands unharmed in its own section, marked as targeted by a
//! tombstone this import does not honour. The import claims
//! the read-side shape the format calls L1 and says so on the
//! concept; it propagates no deletions and claims no L2
//! standing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use crate::frontmatter::{Frontmatter, Value, parse_document};
use crate::indexes::frontmatter_span;
use crate::ogs::parse_json;
use crate::osi::{
    LockfileAction, Node, NodeKind, backticked, check_name, child, entries_of, lockfile_rel,
    push_labelled, push_text, slug_of, top_entry_key,
};
use crate::registry::escape_quoted;
use crate::stamps::stamp_parts;
use crate::write::{invalid_input, render_scalar, write_bytes_via_temp, write_via_temp};
use crate::{PROFILE_NAME, SEPARATOR_CHARS};

// ----------------------------------------------------------------
// SHA-256.
//
// The format's own hash, carried by hand because the crate
// holds no dependency that provides it. The implementation is
// the FIPS 180-4 algorithm over the padded message, and the
// tests at the foot of this module prove it against the
// standard's published example digests before any bundle is
// verified with it.
// ----------------------------------------------------------------

/// The round constants of SHA-256, the first 32 bits of the
/// fractional parts of the cube roots of the first 64 primes.
const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// The initial hash state of SHA-256, the first 32 bits of the
/// fractional parts of the square roots of the first eight
/// primes.
const SHA256_INITIAL_STATE: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// The SHA-256 digest of `data` as lowercase hexadecimal, the
/// form the format's manifest entries, its CHECKSUMS lines and
/// its derived identities all carry.
pub(crate) fn sha256_hex(data: &[u8]) -> String {
    const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in sha256_digest(data) {
        hex.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        hex.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    hex
}

/// The SHA-256 digest of `data` as its 32 bytes.
fn sha256_digest(data: &[u8]) -> [u8; 32] {
    let bit_len = u64::try_from(data.len())
        .expect("a byte string's length fits in a u64")
        .wrapping_mul(8);
    let mut padded = data.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut state = SHA256_INITIAL_STATE;
    for block in padded.as_chunks::<64>().0 {
        sha256_block(&mut state, block);
    }
    let mut digest = [0_u8; 32];
    for (index, word) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// Run one 64-byte block of the padded message through the
/// SHA-256 compression function, folding the result into
/// `state`.
#[allow(
    clippy::many_single_char_names,
    reason = "the compression function's working variables carry the single-letter names FIPS 180-4 itself gives them"
)]
fn sha256_block(state: &mut [u32; 8], block: &[u8]) {
    let mut schedule = [0_u32; 64];
    for (index, word) in block.as_chunks::<4>().0.iter().enumerate() {
        schedule[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
    }
    for index in 16..64 {
        let former = schedule[index - 15];
        let small0 = former.rotate_right(7) ^ former.rotate_right(18) ^ (former >> 3);
        let recent = schedule[index - 2];
        let small1 = recent.rotate_right(17) ^ recent.rotate_right(19) ^ (recent >> 10);
        schedule[index] = small1
            .wrapping_add(schedule[index - 7])
            .wrapping_add(small0)
            .wrapping_add(schedule[index - 16]);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for index in 0..64 {
        let big1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let choose = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(big1)
            .wrapping_add(choose)
            .wrapping_add(SHA256_ROUND_CONSTANTS[index])
            .wrapping_add(schedule[index]);
        let big0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = big0.wrapping_add(majority);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }
    for (slot, worked) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *slot = slot.wrapping_add(worked);
    }
}

// ----------------------------------------------------------------
// Canonical JSON.
//
// The spec's canonical serialization, over a tree the strict
// JSON reader produced. Object keys sort ascending by Unicode
// code point, recursively, arrays keep their order, and no
// insignificant whitespace stands anywhere. Strings escape
// only the quote, the backslash and the control characters
// below U+0020, the short forms standing where they exist and
// lowercase \u00xx otherwise; the forward slash is never
// escaped and non-ASCII stands as raw UTF-8. Numbers take the
// shortest decimal string that round-trips to the same
// IEEE-754 double under the ECMAScript rule, with integral
// tokens carried exactly, never through a double. The
// serializer is honest inside the domain the spec guarantees
// and refuses outside it by name: whole-valued floats at a
// magnitude of 1e16 or beyond, integers beyond 2^64-1 in
// magnitude, non-finite values, and object keys carrying
// non-ASCII characters, where the spec withdraws its
// byte-identity guarantee.
// ----------------------------------------------------------------

/// Serialize a value of the strict JSON reader's tree as the
/// format's Canonical JSON. The tree must stand as the JSON
/// reader produced it, a string scalar known by its quoted
/// span, because a scalar's kind is read by that rule here as
/// it is in the ontology import.
pub(crate) fn canonical_json(node: &Node) -> Result<String, String> {
    let mut out = String::new();
    write_canonical_value(node, &mut out)?;
    Ok(out)
}

/// Write one value's canonical form into `out`.
fn write_canonical_value(node: &Node, out: &mut String) -> Result<(), String> {
    match &node.kind {
        NodeKind::Map(entries) => write_canonical_object(entries, out),
        NodeKind::List(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_canonical_value(item, out)?;
            }
            out.push(']');
            Ok(())
        }
        NodeKind::Scalar(_) => write_canonical_scalar(node, out),
    }
}

/// Write an object's canonical form into `out`, its keys
/// checked against the guaranteed domain and sorted ascending
/// by Unicode code point, which is the byte order of their
/// UTF-8 and so the order a plain string comparison gives.
fn write_canonical_object(entries: &[(String, Node)], out: &mut String) -> Result<(), String> {
    for (key, _) in entries {
        if !key.is_ascii() {
            return Err(format!(
                "the key {key} carries non-ASCII characters, outside the domain \
                 the canonical form guarantees"
            ));
        }
    }
    let mut sorted: Vec<&(String, Node)> = entries.iter().collect();
    sorted.sort_by(|left, right| left.0.cmp(&right.0));
    out.push('{');
    for (index, (key, value)) in sorted.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_canonical_string(key, out);
        out.push(':');
        write_canonical_value(value, out)?;
    }
    out.push('}');
    Ok(())
}

/// Write a scalar's canonical form into `out`, reading its
/// kind by the JSON reader's rule: a scalar whose span opens
/// with a quote is a string carrying its decoded text, the
/// bare token null is the null, the bare tokens true and false
/// stand as themselves, and any other bare token is a number
/// carrying its exact source token.
fn write_canonical_scalar(node: &Node, out: &mut String) -> Result<(), String> {
    let Some(text) = node.as_scalar() else {
        return Err("the value is not a scalar".to_string());
    };
    if node.span.starts_with('"') {
        write_canonical_string(text, out);
    } else if text == "null" {
        out.push_str("null");
    } else if text == "true" || text == "false" {
        out.push_str(text);
    } else {
        out.push_str(&canonical_number(text)?);
    }
    Ok(())
}

/// Write a string's canonical form into `out`, quoted, with
/// only the escapes the spec admits.
fn write_canonical_string(text: &str, out: &mut String) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{0009}' => out.push_str("\\t"),
            '\u{000a}' => out.push_str("\\n"),
            '\u{000c}' => out.push_str("\\f"),
            '\u{000d}' => out.push_str("\\r"),
            character if u32::from(character) < 0x20 => {
                write!(out, "\\u{:04x}", u32::from(character))
                    .expect("writing to a String cannot fail");
            }
            character => out.push(character),
        }
    }
    out.push('"');
}

/// The canonical form of a number's source token. A token
/// with no fraction and no exponent is an integer and stands
/// exactly as written, its magnitude bounded by the integer
/// range the canonical form carries; any other token is a
/// float and takes the ECMAScript layout of its value's
/// shortest round-trip digits.
fn canonical_number(token: &str) -> Result<String, String> {
    if token.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E')) {
        return canonical_float(token);
    }
    let digits = token.strip_prefix('-').unwrap_or(token);
    if digits.len() > 20 || (digits.len() == 20 && digits > "18446744073709551615") {
        return Err(format!(
            "the number {token} stands beyond the integer range the canonical \
             form carries"
        ));
    }
    if digits.bytes().all(|byte| byte == b'0') {
        return Ok("0".to_string());
    }
    Ok(token.to_string())
}

/// The canonical form of a float token, the shortest decimal
/// string that round-trips to the same IEEE-754 double, laid
/// out by the ECMAScript rule the spec names. The shortest
/// digits and their decimal exponent come from the value's
/// own shortest scientific form; the layout then places the
/// point inside the digits, before them behind a run of
/// zeros, or behind an exponent, by the rule's ranges, and a
/// whole value at a magnitude of 1e16 or beyond refuses, the
/// spec guaranteeing no byte identity there.
fn canonical_float(token: &str) -> Result<String, String> {
    let value: f64 = token
        .parse()
        .map_err(|_| format!("the number {token} is not a number the reader carries"))?;
    if !value.is_finite() {
        return Err(format!(
            "the number {token} stands outside the finite range the canonical \
             form carries"
        ));
    }
    if token
        .bytes()
        .filter(u8::is_ascii_digit)
        .all(|byte| byte == b'0')
    {
        return Ok("0".to_string());
    }
    let negative = token.starts_with('-');
    let scientific = format!("{:e}", value.abs());
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return Err(format!(
            "the number {token} has no scientific form the reader carries"
        ));
    };
    let exponent: i64 = exponent
        .parse()
        .map_err(|_| format!("the number {token} has no exponent the reader carries"))?;
    let digits: String = mantissa
        .chars()
        .filter(|character| *character != '.')
        .collect();
    let digit_count =
        i64::try_from(digits.len()).expect("a shortest digit string's length fits in an i64");
    // The value stands as its digits times 10^(point - count),
    // where point is the count of digits before the decimal
    // point in plain layout.
    let point = exponent + 1;
    let whole = if point >= digit_count {
        true
    } else if point > 0 {
        digits[digit_index(point)..]
            .bytes()
            .all(|byte| byte == b'0')
    } else {
        false
    };
    if whole && point >= 17 {
        return Err(format!(
            "the number {token} is whole at a magnitude of 1e16 or beyond, \
             outside the domain the canonical form guarantees"
        ));
    }
    let body = if digit_count <= point && point <= 21 {
        format!("{digits}{}", "0".repeat(digit_index(point - digit_count)))
    } else if 0 < point && point <= 21 {
        let cut = digit_index(point);
        format!("{}.{}", &digits[..cut], &digits[cut..])
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat(digit_index(-point)))
    } else if digit_count == 1 {
        format!("{digits}e{}{}", sign_of(point - 1), point - 1)
    } else {
        format!(
            "{}.{}e{}{}",
            &digits[..1],
            &digits[1..],
            sign_of(point - 1),
            point - 1
        )
    };
    if negative {
        Ok(format!("-{body}"))
    } else {
        Ok(body)
    }
}

/// The sign an ECMAScript exponent carries, a plus standing
/// explicitly and a minus standing as the number's own.
fn sign_of(exponent: i64) -> &'static str {
    if exponent >= 0 { "+" } else { "" }
}

/// A digit count as a string index. Every call site produces
/// a small non-negative count by construction, the digits of
/// a double being at most seventeen with a point placed by
/// the layout's own ranges.
fn digit_index(count: i64) -> usize {
    usize::try_from(count).expect("a layout count is a small non-negative number")
}

// ----------------------------------------------------------------
// The NDJSON reader.
//
// A kind stream is one strict JSON value per line, lines
// joined with a single line feed and the stream ending with
// exactly one trailing line feed. The reader carries each
// line through the strict JSON reader, so a line's value
// stands under the same discipline as any document the
// ontology import reads: duplicate keys refused after
// decoding, trailing content refused, nesting bounded at the
// same 128 levels. An empty line anywhere refuses, as does a
// last line with no terminating line feed, because the
// framing is the spec's and a stream that breaks it is not
// the stream its checksums were taken over.
// ----------------------------------------------------------------

/// Read an NDJSON stream into its values, in stream order,
/// each value a tree of the strict JSON reader, the same
/// representation the canonical serializer consumes. An empty
/// stream carries no values. Every line but the stream's
/// terminating line feed must carry exactly one complete
/// value.
pub(crate) fn parse_ndjson(bytes: &[u8]) -> Result<Vec<Node>, String> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| "the stream is not valid UTF-8".to_string())?;
    if text.is_empty() {
        return Ok(Vec::new());
    }
    if !text.ends_with('\n') {
        return Err("the stream's last line carries no terminating line feed".to_string());
    }
    let mut values = Vec::new();
    for (index, line) in text[..text.len() - 1].split('\n').enumerate() {
        if line.is_empty() {
            return Err(format!(
                "the stream carries an empty line at line {}",
                index + 1
            ));
        }
        let value = parse_json(line)
            .map_err(|error| format!("the stream's line {}: {error}", index + 1))?;
        values.push(value);
    }
    Ok(values)
}

// ----------------------------------------------------------------
// The import.
//
// Planning loads and verifies the handed-in bundle whole, then
// decides the concept's act from what stands in the bundle at
// the derived paths, and only then writes, the stored tree and
// any lockfile in the first phase and the concept in the
// second, so no standing concept names a file that is not
// there. The loader is shared between the handed-in bundle and
// the standing tree, so the body check renders the standing
// tree through the same verification the import itself runs.
// ----------------------------------------------------------------

/// How an import of one bundle ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemOutcome {
    /// The bundle was not in the bundle; its concept and its
    /// stored tree were written.
    Imported,
    /// The same bundle already stood imported, byte for byte
    /// over the whole tree; nothing was written.
    AlreadyImported,
    /// A changed bundle replaced the standing import; the flags
    /// record the claim-side frontmatter the re-import dropped,
    /// in the manner of the synthesis contract, under which a
    /// material change to a concept's body drops its verified
    /// stamp and its `stale_after` record.
    Reimported {
        /// A verified stamp stood on the concept and was dropped.
        dropped_verified: bool,
        /// A `stale_after` record stood on the concept and was
        /// dropped.
        dropped_stale_after: bool,
    },
}

/// One imported bundle: its name, the bundle-relative path of
/// its concept, and how the import ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedBundle {
    /// The bundle's name, the source directory's base name with
    /// a trailing `.mem` stripped.
    pub name: String,
    /// The bundle-relative path of the imported concept.
    pub path: String,
    /// How the import ended.
    pub outcome: MemOutcome,
}

/// The largest file a bundle may carry, the spec's per-file
/// size bound in this import's own terms. A file past it
/// refuses in planning, before its bytes are read.
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The most files a bundle may carry. A genuine bundle
/// carries dozens of files, the manifest and CHECKSUMS, one
/// stream per kind, the audit pair and an embeddings file or
/// two, so the bound stands far above any bundle the format
/// produces while keeping the walk's accounting finite.
const MAX_FILES: usize = 1_024;

/// The most bytes a bundle may carry across all its files.
/// The steward's samples stand in kilobytes and a genuine
/// export with embeddings stands orders below this bound,
/// which exists so the walk, which holds every file's bytes
/// in memory, cannot be handed a tree no small machine could
/// hold. The per-file bound above is the finer instrument;
/// this is its aggregate half.
const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;

/// The declared formats this import carries. Every earlier
/// bundle is a valid bundle under each later format, and the
/// import accepts the three the format has released, refusing
/// any other declaration by name.
const ACCEPTED_FORMATS: [&str; 3] = ["1.0.0", "1.1.0", "1.2.0"];

/// The format's fifteen native kinds, in the order the
/// concept's sections stand.
const NATIVE_KINDS: [&str; 15] = [
    "episode",
    "entity",
    "edge",
    "fact",
    "factLink",
    "episodeLink",
    "resource",
    "chunk",
    "core",
    "procedure",
    "context",
    "community",
    "category",
    "preference",
    "secretRef",
];

/// The native kinds whose records carry an `id` and stand in
/// their section as entries under that id, beside the four
/// kinds the rendering gives their own entry forms. The kinds
/// absent here, category, preference, factLink and
/// episodeLink, carry no id, and their sections stand as a
/// count alone.
const ID_KINDS: [&str; 7] = [
    "resource",
    "chunk",
    "core",
    "procedure",
    "context",
    "community",
    "secretRef",
];

/// The members a native kind's schema names, the set a
/// record's foreign fields are counted against. The sets stand
/// as the format's schemas at 1.2.0 name them; a key outside
/// its kind's set is a foreign field, carried in the stored
/// tree and named on the record's entry, its value left to the
/// tree.
const KNOWN_MEMBERS: [(&str, &[&str]); 15] = [
    (
        "episode",
        &[
            "accessCount",
            "actors",
            "assertedBy",
            "categories",
            "claimClass",
            "confidence",
            "contextID",
            "deletedAt",
            "details",
            "eventTime",
            "expirationDate",
            "extractionState",
            "id",
            "importance",
            "ingestionTime",
            "lastAccessed",
            "lifecycleState",
            "mentionTime",
            "mergedFrom",
            "metadata",
            "pinned",
            "sensitivity",
            "sourceID",
            "sourceType",
            "speaker",
            "summary",
            "vaultRefs",
        ],
    ),
    (
        "entity",
        &[
            "aliases",
            "assertedBy",
            "canonicalName",
            "claimClass",
            "id",
            "mergedFrom",
            "sensitivity",
            "summary",
            "type",
            "updatedAt",
        ],
    ),
    (
        "edge",
        &[
            "assertedBy",
            "claimClass",
            "confidence",
            "dstEntityID",
            "edgeType",
            "evidenceEpisodeIDs",
            "id",
            "ingestionTime",
            "mergedFrom",
            "srcEntityID",
            "supersededBy",
            "tValidFrom",
            "tValidTo",
        ],
    ),
    (
        "fact",
        &[
            "assertedBy",
            "claimClass",
            "confidence",
            "createdAt",
            "episodeID",
            "eventTime",
            "id",
            "importance",
            "lastReinforcedAt",
            "mergedFrom",
            "object",
            "predicate",
            "prunedAt",
            "reconciledAt",
            "speaker",
            "subject",
            "supersededBy",
            "tValidFrom",
            "tValidTo",
            "text",
        ],
    ),
    (
        "factLink",
        &["createdAt", "dstFactID", "linkType", "srcFactID"],
    ),
    (
        "episodeLink",
        &["dstEpisodeID", "linkType", "srcEpisodeID", "weight"],
    ),
    (
        "resource",
        &[
            "contentHash",
            "created",
            "id",
            "mimeType",
            "modified",
            "summary",
            "title",
            "uri",
        ],
    ),
    (
        "chunk",
        &[
            "contextPrefix",
            "id",
            "position",
            "resourceID",
            "sensitivity",
            "text",
        ],
    ),
    ("core", &["charBudget", "content", "id", "version"]),
    (
        "procedure",
        &[
            "enabled",
            "failureCount",
            "id",
            "lastUsed",
            "name",
            "steps",
            "successCount",
            "triggerPattern",
        ],
    ),
    (
        "context",
        &["archived", "createdAt", "id", "label", "parentID"],
    ),
    ("community", &["id", "label", "memberEntityIDs", "summary"]),
    ("category", &["description", "name"]),
    ("preference", &["key", "value"]),
    (
        "secretRef",
        &[
            "category",
            "createdAt",
            "encryptionMetadata",
            "id",
            "label",
            "lastAccessed",
            "preview",
            "sensitivity",
        ],
    ),
];

/// The members a native kind's schema names, when the kind is
/// one of the fifteen.
fn known_members(kind: &str) -> Option<&'static [&'static str]> {
    KNOWN_MEMBERS
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, members)| *members)
}

/// The heading a kind's section stands under in the concept.
fn section_title(kind: &str) -> &'static str {
    match kind {
        "episode" => "Episodes",
        "entity" => "Entities",
        "edge" => "Edges",
        "fact" => "Facts",
        "factLink" => "Fact links",
        "episodeLink" => "Episode links",
        "resource" => "Resources",
        "chunk" => "Chunks",
        "core" => "Core records",
        "procedure" => "Procedures",
        "context" => "Contexts",
        "community" => "Communities",
        "category" => "Categories",
        "preference" => "Preferences",
        "secretRef" => "Secret references",
        _ => "Records",
    }
}

/// One kind's stream, parsed. A foreign kind's stream stands
/// with its count alone, its records unparsed, because the
/// format carries foreign kinds verbatim and this import does
/// not read what it does not model.
struct KindStream {
    /// The kind the stream carries.
    kind: String,
    /// The stream's records, for a native kind.
    records: Vec<Node>,
    /// The stream's record count, the count the manifest's own
    /// count was verified against.
    count: usize,
}

/// One tombstone, extracted to the members the quarantine
/// rendering names, its proof-of-reach normalized to lists of
/// strings, single texts and structured members in their
/// canonical form so the rendering cannot meet a shape it
/// cannot carry.
struct Tombstone {
    /// The tombstone's own id.
    id: String,
    /// The operation the bundle claims, delete or redact.
    op: String,
    /// The kind the tombstone targets.
    target_kind: String,
    /// The id the tombstone targets.
    target_id: String,
    /// The deletion time the bundle states.
    deleted_at: String,
    /// The reason the bundle states, when it states one.
    reason: Option<String>,
    /// The actor the bundle names.
    actor: String,
    /// The proof-of-reach, in the record's own order, each
    /// member a list of ids, a single carried text, or a
    /// structured value in its canonical form.
    derived: Vec<(String, DerivedValue)>,
}

/// One proof-of-reach member's value, as the quarantine
/// rendering carries it.
enum DerivedValue {
    /// A list of ids, rendered backticked, or as none when the
    /// list stands empty.
    List(Vec<String>),
    /// A single text, a count above all, or a structured
    /// member in its canonical form, rendered as it stands.
    Text(String),
}

/// A verified bundle, the loader's product: everything the
/// planning, the rendering and the stored tree need, and
/// nothing the bundle did not prove. The identity fields are
/// separator-checked at load, so the rendering can trust them.
struct BundleData {
    /// The declared format, one of the accepted three.
    format: String,
    /// The manifest's generator line.
    generator: String,
    /// The manifest's creation stamp, as carried.
    created_at: String,
    /// The conformance level the bundle declares for itself.
    conformance: String,
    /// The manifest's export mode.
    export_mode: String,
    /// The manifest's coverage span, when it declares one.
    coverage: Option<(String, String)>,
    /// The bundle's digest identity: its declared
    /// bundleDigest when it carries one, and otherwise the
    /// SHA-256 of its CHECKSUMS bytes.
    digest: String,
    /// The verified record counts, in the order the counts
    /// section renders them.
    counts: Vec<(String, u64)>,
    /// The native kinds' streams, in the canonical kind order.
    streams: Vec<KindStream>,
    /// The foreign kinds' streams, in path order.
    foreign: Vec<KindStream>,
    /// The bundle's tombstones, in stream order.
    tombstones: Vec<Tombstone>,
    /// The embeddings files carried, bundle-relative, in path
    /// order.
    embeddings: Vec<String>,
    /// Every file the stored tree carries, bundle-relative
    /// path to exact bytes: the listed files, the root members
    /// and the embeddings files together.
    files: BTreeMap<String, Vec<u8>>,
}

/// The text of a node that stands as a JSON string, known by
/// the reader's rule: a string's span opens with a quote, and
/// a number, a boolean and null carry their token as both span
/// and text. A scalar in any other shape is not a string.
fn json_string(node: &Node) -> Option<&str> {
    if node.span.starts_with('"') {
        node.as_scalar()
    } else {
        None
    }
}

/// The whole number a node carries, when it carries one: a
/// bare token the whole-number grammar reads, never a string
/// and never a fraction or an exponent form.
fn json_count(node: &Node) -> Option<u64> {
    if node.span.starts_with('"') {
        return None;
    }
    node.as_scalar()?.parse().ok()
}

/// A required string member of a JSON object, refused when it
/// stands absent or in any other shape.
fn required_member<'a>(
    entries: &'a [(String, Node)],
    key: &str,
    what: &str,
) -> Result<&'a str, String> {
    match child(entries, key) {
        None => Err(format!("{what} carries no {key}")),
        Some(node) => {
            json_string(node).ok_or_else(|| format!("{what} carries a {key} that is not a string"))
        }
    }
}

/// An optional string member of a JSON object, refused when it
/// stands in any shape but a string.
fn optional_member<'a>(
    entries: &'a [(String, Node)],
    key: &str,
    what: &str,
) -> Result<Option<&'a str>, String> {
    match child(entries, key) {
        None => Ok(None),
        Some(node) => json_string(node)
            .map(Some)
            .ok_or_else(|| format!("{what} carries a {key} that is not a string")),
    }
}

/// A string member of a record, under the same discipline as
/// the manifest's members.
fn record_text<'a>(record: &'a Node, key: &str, what: &str) -> Result<Option<&'a str>, String> {
    let entries = entries_of(record, what)?;
    optional_member(entries, key, what)
}

/// A required string member of a record.
fn record_text_required<'a>(record: &'a Node, key: &str, what: &str) -> Result<&'a str, String> {
    let entries = entries_of(record, what)?;
    required_member(entries, key, what)
}

/// A list-of-strings member of a record, empty when the member
/// stands absent, refused when it stands in any other shape or
/// carries an entry that is not a string.
fn record_string_list(record: &Node, key: &str, what: &str) -> Result<Vec<String>, String> {
    let entries = entries_of(record, what)?;
    let Some(node) = child(entries, key) else {
        return Ok(Vec::new());
    };
    let Some(items) = node.as_list() else {
        return Err(format!("{what} carries a {key} that is not a list"));
    };
    items
        .iter()
        .map(|item| {
            json_string(item)
                .map(str::to_owned)
                .ok_or_else(|| format!("{what} carries a {key} entry that is not a string"))
        })
        .collect()
}

/// Refuse a file length past the bundle's per-file bound. The
/// check stands apart from the walk so its comparison can be
/// tested at the bound itself.
fn check_file_len(path: &str, len: u64) -> Result<(), String> {
    if len > MAX_FILE_BYTES {
        return Err(format!(
            "the file {path} carries {len} bytes, past the {MAX_FILE_BYTES} byte bound a bundle file may carry"
        ));
    }
    Ok(())
}

/// Refuse a file count past the bundle's aggregate bound, on
/// the same terms as the per-file check.
fn check_file_count(count: usize) -> Result<(), String> {
    if count > MAX_FILES {
        return Err(format!(
            "the bundle carries {count} files, past the {MAX_FILES} file bound a bundle may carry"
        ));
    }
    Ok(())
}

/// Refuse a byte total past the bundle's aggregate bound, on
/// the same terms as the per-file check. The walk calls it
/// from the file's stated length before the file's bytes are
/// read, so a bundle past the bound refuses before the walk
/// has taken the bytes into memory.
fn check_total_bytes(total: u64) -> Result<(), String> {
    if total > MAX_TOTAL_BYTES {
        return Err(format!(
            "the bundle's files carry {total} bytes in total, past the {MAX_TOTAL_BYTES} byte bound a bundle may carry in total"
        ));
    }
    Ok(())
}

/// Walk a bundle directory into its files, bundle-relative
/// path to exact bytes. A symbolic link anywhere in the tree
/// refuses by name, as does a file that is not a regular file,
/// a path carrying a separator character or a backslash, a
/// path that is not UTF-8, a markdown file, a file past the
/// size bound, and a bundle past the file-count or total
/// bound, each read before any of the bundle's claims is
/// believed. Every walked path is built from its components,
/// each one a plain name, so no file name can synthesise
/// path structure the walk did not see.
fn walk_tree(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let metadata = std::fs::metadata(dir)
        .map_err(|error| format!("the bundle at {} cannot be read, {error}", dir.display()))?;
    if !metadata.is_dir() {
        return Err(format!(
            "{} is not a directory, and a .mem bundle is a directory",
            dir.display()
        ));
    }
    let mut files = BTreeMap::new();
    let mut total_bytes = 0_u64;
    walk_into(dir, dir, &mut files, &mut total_bytes)?;
    Ok(files)
}

/// The recursive half of the walk, entries taken in name order
/// so the first refusal is the same refusal on every run, and
/// the byte total threaded through the recursion for the
/// aggregate bound.
fn walk_into(
    root: &Path,
    current: &Path,
    files: &mut BTreeMap<String, Vec<u8>>,
    total_bytes: &mut u64,
) -> Result<(), String> {
    let read = std::fs::read_dir(current).map_err(|error| {
        format!(
            "the directory {} cannot be read, {error}",
            current.display()
        )
    })?;
    let mut paths: Vec<PathBuf> = read
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("a directory entry cannot be read, {error}"))?
        .into_iter()
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    for path in paths {
        let Ok(relative) = path.strip_prefix(root) else {
            return Err(format!(
                "the path {} stands outside the bundle directory",
                path.display()
            ));
        };
        // The walked key is built component by component, each
        // component a plain name and nothing else, so a file
        // name carrying path structure in its characters, a
        // backslash above all, can neither alias another
        // file's key nor escape the tree the key is later
        // joined under. This is the validation check_listed_path
        // gives the manifest's paths, given to the walk's own.
        let mut parts: Vec<&str> = Vec::new();
        for component in relative.components() {
            let Component::Normal(part) = component else {
                return Err(format!(
                    "the bundle carries a path at {}, which does not stay inside the bundle directory",
                    path.display()
                ));
            };
            let Some(part) = part.to_str() else {
                return Err(format!(
                    "the bundle carries a file at the path {}, which is not UTF-8",
                    path.display()
                ));
            };
            parts.push(part);
        }
        let rel = parts.join("/");
        if parts.iter().any(|part| part.contains('\\')) {
            return Err(format!(
                "the bundle carries a file at a path carrying a backslash, {rel}"
            ));
        }
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("the file at {rel} cannot be read, {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "the bundle carries a symbolic link at {rel}, and a path escaping the bundle through a link is refused"
            ));
        }
        if metadata.is_dir() {
            walk_into(root, &path, files, total_bytes)?;
        } else if metadata.is_file() {
            // No member of a .mem bundle is markdown, the
            // manifest standing as JSON and the streams as
            // JSONL, and a markdown file stored in the tree
            // would stand in the target bundle as a concept
            // whose claims the registry reads, so the name
            // itself refuses, wherever in the tree it stands.
            if let Some(name) = parts.last()
                && Path::new(name).extension().is_some_and(|extension| {
                    extension.eq_ignore_ascii_case("md")
                        || extension.eq_ignore_ascii_case("markdown")
                })
            {
                return Err(format!(
                    "the bundle carries a markdown file at {rel}, and no member of a .mem bundle is markdown"
                ));
            }
            if rel.chars().any(|ch| SEPARATOR_CHARS.contains(&ch)) {
                return Err(format!(
                    "the bundle carries a file at a path carrying a separator character, {rel}"
                ));
            }
            check_file_len(&rel, metadata.len())?;
            *total_bytes = total_bytes.saturating_add(metadata.len());
            check_total_bytes(*total_bytes)?;
            let bytes = std::fs::read(&path)
                .map_err(|error| format!("the file at {rel} cannot be read, {error}"))?;
            files.insert(rel, bytes);
            check_file_count(files.len())?;
        } else {
            return Err(format!(
                "the bundle carries {rel}, which is not a regular file"
            ));
        }
    }
    Ok(())
}

/// Parse the CHECKSUMS file, sha256sum text form: a lowercase
/// hex digest, two spaces, and a bundle-relative path per
/// line, the file ending with a line feed. A line in any other
/// shape refuses, as does a path named twice.
fn parse_checksums(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut map = BTreeMap::new();
    if text.is_empty() {
        return Ok(map);
    }
    let Some(body) = text.strip_suffix('\n') else {
        return Err("the CHECKSUMS file does not end with a line feed".to_string());
    };
    for line in body.split('\n') {
        let Some((digest, path)) = line.split_once("  ") else {
            return Err(format!(
                "the CHECKSUMS line stands in no sha256sum form, {line}"
            ));
        };
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err(format!(
                "the CHECKSUMS line for {path} carries a digest that is not a lowercase SHA-256 hex digest"
            ));
        }
        if map.insert(path.to_owned(), digest.to_owned()).is_some() {
            return Err(format!("the CHECKSUMS file names {path} twice"));
        }
    }
    Ok(map)
}

/// Refuse a manifest-listed path that does not stay inside the
/// bundle: an absolute path, a path carrying a parent, root or
/// current-directory component, an empty path, and the root
/// members themselves, which the format never lists.
fn check_listed_path(path: &str) -> Result<(), String> {
    if matches!(path, "manifest.json" | "CHECKSUMS" | "manifest.sig") {
        return Err(format!(
            "the manifest lists {path} among its files, and a bundle's root members are never listed files"
        ));
    }
    let candidate = Path::new(path);
    if candidate.components().next().is_none()
        || candidate
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!(
            "the manifest lists the path {path}, which does not stay inside the bundle"
        ));
    }
    Ok(())
}

/// The record count a foreign stream carries, counted by its
/// lines under the container's framing, the stream ending
/// with a line feed when it carries anything. The records
/// themselves are never parsed.
fn count_stream_lines(bytes: &[u8], path: &str) -> Result<usize, String> {
    if bytes.is_empty() {
        return Ok(0);
    }
    if bytes.last() != Some(&b'\n') {
        return Err(format!(
            "the stream at {path} does not end with a line feed, and its records cannot be counted"
        ));
    }
    let mut count = 0_usize;
    for byte in bytes {
        if *byte == b'\n' {
            count += 1;
        }
    }
    Ok(count)
}

/// The canonical form of a proof-of-reach member carrying a
/// structured value, an object or a list with structured
/// members. The canonical form is a single line by
/// construction, its control characters escaped, so it stands
/// on the member's labelled line without breaking it; a
/// member outside the canonical form's guaranteed domain
/// refuses with the serializer's own reason, and a canonical
/// form carrying a separator character, which the serializer
/// emits raw in a string above the control range, refuses on
/// the family's own discipline.
fn canonical_derived(id: &str, key: &str, value: &Node) -> Result<String, String> {
    let text = canonical_json(value).map_err(|error| {
        format!("the tombstone {id} carries a derived {key} the import cannot render in canonical form, {error}")
    })?;
    if text.chars().any(|ch| SEPARATOR_CHARS.contains(&ch)) {
        return Err(format!(
            "the tombstone {id} carries a derived {key} whose canonical form carries a separator character"
        ));
    }
    Ok(text)
}

/// Extract one tombstone from its record, the required members
/// named in the schema's own terms, the op one of the two the
/// format carries, and the proof-of-reach normalized to the
/// shapes the rendering carries. Every rendered member is
/// separator-checked here, at extraction, as the family does.
fn extract_tombstone(record: &Node) -> Result<Tombstone, String> {
    let what = "a tombstone";
    let id = record_text_required(record, "id", what)?.to_owned();
    check_name(&id, "tombstone id")?;
    let whose = format!("the tombstone {id}");
    let op = record_text_required(record, "op", &whose)?.to_owned();
    if op != "delete" && op != "redact" {
        return Err(format!(
            "the tombstone {id} carries the op {op}, which the format does not carry"
        ));
    }
    let target_kind = record_text_required(record, "targetKind", &whose)?.to_owned();
    check_name(&target_kind, "tombstone target kind")?;
    let target_id = record_text_required(record, "targetID", &whose)?.to_owned();
    check_name(&target_id, "tombstone target id")?;
    let deleted_at = record_text_required(record, "deletedAt", &whose)?.to_owned();
    check_name(&deleted_at, "tombstone deletion time")?;
    let actor = record_text_required(record, "actor", &whose)?.to_owned();
    check_name(&actor, "tombstone actor")?;
    let reason = record_text(record, "reason", &whose)?.map(str::to_owned);
    let entries = entries_of(record, &whose)?;
    let Some(derived_node) = child(entries, "derived") else {
        return Err(format!("the tombstone {id} carries no derived"));
    };
    let derived_entries = entries_of(derived_node, "a tombstone's derived")?;
    let mut derived = Vec::new();
    for (key, value) in derived_entries {
        check_name(key, "proof-of-reach member")?;
        let carried = if let Some(items) = value.as_list()
            && items.iter().all(|item| json_string(item).is_some())
        {
            let mut ids = Vec::new();
            for item in items {
                let text =
                    json_string(item).expect("the list's entries stand as strings, as checked");
                check_name(text, "proof-of-reach entry")?;
                ids.push(text.to_owned());
            }
            DerivedValue::List(ids)
        } else if value.as_list().is_some() || value.as_map().is_some() {
            // A structured member, an object or a list with
            // structured members, stands in its canonical
            // form, as the source carries it.
            DerivedValue::Text(canonical_derived(&id, key, value)?)
        } else if let Some(text) = json_string(value) {
            check_name(text, "proof-of-reach value")?;
            DerivedValue::Text(text.to_owned())
        } else if let Some(text) = value.as_scalar() {
            // A bare token, a count above all, stands as its
            // token; a map or any other shape does not stand.
            if value.span.starts_with('"') {
                return Err(format!(
                    "the tombstone {id} carries a derived {key} in a shape the import does not carry"
                ));
            }
            DerivedValue::Text(text.to_owned())
        } else {
            return Err(format!(
                "the tombstone {id} carries a derived {key} in a shape the import does not carry"
            ));
        };
        derived.push((key.clone(), carried));
    }
    Ok(Tombstone {
        id,
        op,
        target_kind,
        target_id,
        deleted_at,
        reason,
        actor,
        derived,
    })
}

/// A bundle's manifest, extracted and checked: the identity
/// the concept renders, the counts the streams are proven
/// against, and the file list the integrity records are
/// proven against.
struct Manifest {
    /// The declared format, one of the accepted three.
    format: String,
    /// The manifest's generator line.
    generator: String,
    /// The manifest's creation stamp, as carried.
    created_at: String,
    /// The conformance level the bundle declares for itself.
    conformance: String,
    /// The manifest's export mode.
    export_mode: String,
    /// The manifest's coverage span, when it declares one.
    coverage: Option<(String, String)>,
    /// The bundleDigest the manifest declares, when it
    /// declares one.
    declared_digest: Option<String>,
    /// The manifest's declared record counts, by kind.
    declared_counts: BTreeMap<String, u64>,
    /// The manifest's file list, path to declared digest.
    listed: BTreeMap<String, String>,
    /// The manifest's declared byte counts, where they stand.
    listed_bytes: BTreeMap<String, u64>,
}

/// Parse and check a bundle's manifest from its walked files:
/// the declared format one this import carries, the identity
/// members present as strings and separator-checked, the
/// counts' keys separator-checked and their values whole
/// numbers, and the file list's paths staying inside the
/// bundle and naming no path twice.
fn parse_manifest(files: &BTreeMap<String, Vec<u8>>) -> Result<Manifest, String> {
    let Some(manifest_bytes) = files.get("manifest.json") else {
        return Err("the bundle carries no manifest.json".to_string());
    };
    let manifest_text = std::str::from_utf8(manifest_bytes)
        .map_err(|_| "the manifest is not valid UTF-8".to_string())?;
    let manifest = parse_json(manifest_text)
        .map_err(|error| format!("the manifest does not parse, {error}"))?;
    let entries = entries_of(&manifest, "the manifest")?;
    let format = required_member(entries, "format", "the manifest")?.to_owned();
    if !ACCEPTED_FORMATS.contains(&format.as_str()) {
        return Err(format!(
            "the bundle declares format {format}, and this import carries formats 1.0.0, 1.1.0 and 1.2.0"
        ));
    }
    let generator = required_member(entries, "generator", "the manifest")?.to_owned();
    check_name(&generator, "generator")?;
    let created_at = required_member(entries, "createdAt", "the manifest")?.to_owned();
    check_name(&created_at, "creation stamp")?;
    let conformance = required_member(entries, "conformanceLevel", "the manifest")?.to_owned();
    check_name(&conformance, "conformance level")?;
    let export_mode = required_member(entries, "exportMode", "the manifest")?.to_owned();
    check_name(&export_mode, "export mode")?;
    let coverage = match child(entries, "coverage") {
        None => None,
        Some(node) => {
            let span = entries_of(node, "the manifest's coverage")?;
            let from = required_member(span, "from", "the manifest's coverage")?.to_owned();
            check_name(&from, "coverage opening")?;
            let to = required_member(span, "to", "the manifest's coverage")?.to_owned();
            check_name(&to, "coverage closing")?;
            Some((from, to))
        }
    };
    let declared_digest =
        optional_member(entries, "bundleDigest", "the manifest")?.map(str::to_owned);
    let mut declared_counts: BTreeMap<String, u64> = BTreeMap::new();
    let Some(counts_node) = child(entries, "counts") else {
        return Err("the manifest carries no counts".to_string());
    };
    for (kind, value) in entries_of(counts_node, "the manifest's counts")? {
        check_name(kind, "counted kind")?;
        let Some(count) = json_count(value) else {
            return Err(format!(
                "the manifest's count for {kind} is not a whole number"
            ));
        };
        declared_counts.insert(kind.clone(), count);
    }
    let Some(files_node) = child(entries, "files") else {
        return Err("the manifest carries no files".to_string());
    };
    let Some(listed_nodes) = files_node.as_list() else {
        return Err("the manifest's files is not a list".to_string());
    };
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    let mut listed_bytes: BTreeMap<String, u64> = BTreeMap::new();
    for item in listed_nodes {
        let item_entries = entries_of(item, "a manifest file entry")?;
        let path = required_member(item_entries, "path", "a manifest file entry")?.to_owned();
        let digest = required_member(item_entries, "sha256", "a manifest file entry")?.to_owned();
        check_listed_path(&path)?;
        if let Some(node) = child(item_entries, "bytes") {
            let Some(bytes) = json_count(node) else {
                return Err(format!(
                    "the manifest's byte count for {path} is not a whole number"
                ));
            };
            listed_bytes.insert(path.clone(), bytes);
        }
        if listed.insert(path.clone(), digest).is_some() {
            return Err(format!("the manifest lists {path} twice"));
        }
    }
    Ok(Manifest {
        format,
        generator,
        created_at,
        conformance,
        export_mode,
        coverage,
        declared_digest,
        declared_counts,
        listed,
        listed_bytes,
    })
}

/// Prove a bundle's integrity against its manifest: the
/// CHECKSUMS file agreeing with the manifest's file list,
/// every listed file re-hashing to the digest both records
/// name and carrying the byte count the manifest names where
/// it names one, every file in the tree accounted for, and
/// the bundleDigest recomputing where it stands. Returns the
/// bundle's digest identity.
fn verify_integrity(
    files: &BTreeMap<String, Vec<u8>>,
    manifest: &Manifest,
) -> Result<String, String> {
    let listed = &manifest.listed;
    let Some(checksums_bytes) = files.get("CHECKSUMS") else {
        return Err("the bundle carries no CHECKSUMS file".to_string());
    };
    let checksums_text = std::str::from_utf8(checksums_bytes)
        .map_err(|_| "the CHECKSUMS file is not valid UTF-8".to_string())?;
    let checksums = parse_checksums(checksums_text)?;
    if checksums != *listed {
        let path = checksums
            .keys()
            .chain(listed.keys())
            .find(|path| checksums.get(*path) != listed.get(*path))
            .map_or("", String::as_str);
        return Err(format!(
            "the manifest's file list and the CHECKSUMS file disagree over {path}, and a bundle whose two integrity records disagree fails its own verification"
        ));
    }
    for (path, declared) in listed {
        let Some(bytes) = files.get(path) else {
            return Err(format!(
                "the manifest lists {path}, and the bundle carries no such file"
            ));
        };
        let actual = sha256_hex(bytes);
        if actual != *declared {
            return Err(format!(
                "the file {path} hashes to {actual}, and the bundle's records name {declared}, so the bundle fails its own verification"
            ));
        }
        if let Some(named) = manifest.listed_bytes.get(path) {
            let carried = u64::try_from(bytes.len()).expect("a file's length fits in a u64");
            if *named != carried {
                return Err(format!(
                    "the manifest names {named} bytes for {path}, and the file carries {carried}"
                ));
            }
        }
    }
    for rel in files.keys() {
        if !listed.contains_key(rel)
            && rel != "manifest.json"
            && rel != "CHECKSUMS"
            && rel != "manifest.sig"
            && !rel.starts_with("embeddings/")
        {
            return Err(format!(
                "the bundle carries {rel}, which its manifest does not list, and a file the manifest does not name is refused"
            ));
        }
    }
    match &manifest.declared_digest {
        Some(declared) => {
            let actual = sha256_hex(checksums_bytes);
            if actual != *declared {
                return Err(format!(
                    "the CHECKSUMS file hashes to {actual}, and the manifest's bundleDigest names {declared}, so the bundle fails its own verification"
                ));
            }
            Ok(declared.clone())
        }
        None => Ok(sha256_hex(checksums_bytes)),
    }
}

/// The streams and tombstones a verified bundle carries, with
/// the counts proven and ordered for the rendering.
struct Streams {
    /// The native kinds' streams, in the canonical kind order.
    native: Vec<KindStream>,
    /// The foreign kinds' streams, in path order.
    foreign: Vec<KindStream>,
    /// The bundle's tombstones, in stream order.
    tombstones: Vec<Tombstone>,
    /// The verified record counts, in the order the counts
    /// section renders them.
    counts: Vec<(String, u64)>,
}

/// Prove a bundle's counts: every kind the manifest declares
/// or the streams carry standing with the same count on both
/// sides, a kind in either record alone counting as the
/// mismatch it is. Returns the verified counts in the order
/// the counts section renders them, the native kinds in their
/// canonical order and every other kind by name.
fn verified_counts(
    declared_counts: &BTreeMap<String, u64>,
    actual_counts: &BTreeMap<String, u64>,
) -> Result<Vec<(String, u64)>, String> {
    let mut count_keys: Vec<&String> = declared_counts.keys().chain(actual_counts.keys()).collect();
    count_keys.sort();
    count_keys.dedup();
    for kind in count_keys {
        let declared = declared_counts.get(kind).copied().unwrap_or(0);
        let actual = actual_counts.get(kind).copied().unwrap_or(0);
        if declared != actual {
            return Err(format!(
                "the manifest counts {declared} {kind} records, and the bundle carries {actual}"
            ));
        }
    }
    let mut counts: Vec<(String, u64)> = Vec::new();
    for kind in NATIVE_KINDS {
        if let Some(actual) = actual_counts.get(kind) {
            counts.push((kind.to_owned(), *actual));
        } else if let Some(declared) = declared_counts.get(kind) {
            counts.push((kind.to_owned(), *declared));
        }
    }
    let mut rest: Vec<(&String, &u64)> = actual_counts
        .iter()
        .chain(declared_counts.iter())
        .filter(|(kind, _)| !NATIVE_KINDS.contains(&kind.as_str()))
        .collect();
    rest.sort();
    rest.dedup();
    for (kind, actual) in rest {
        counts.push((kind.clone(), *actual));
    }
    Ok(counts)
}

/// Read a verified bundle's streams: the native kinds parsed
/// and validated record by record, the foreign kinds counted
/// by their lines and never parsed, the tombstones extracted,
/// and every count the manifest declares proven against the
/// records the streams carry, a kind standing in either
/// record alone counting as the mismatch it is.
fn read_streams(files: &BTreeMap<String, Vec<u8>>, manifest: &Manifest) -> Result<Streams, String> {
    let mut streams: Vec<KindStream> = Vec::new();
    let mut foreign: Vec<KindStream> = Vec::new();
    let mut actual_counts: BTreeMap<String, u64> = BTreeMap::new();
    for path in manifest.listed.keys() {
        let Some(rest) = path.strip_prefix("items/") else {
            continue;
        };
        let Some(kind) = rest.strip_suffix(".jsonl") else {
            continue;
        };
        if kind.contains('/') {
            continue;
        }
        let bytes = &files[path];
        if known_members(kind).is_some() {
            let records =
                parse_ndjson(bytes).map_err(|error| format!("the stream at {path}: {error}"))?;
            for (index, record) in records.iter().enumerate() {
                if record.as_map().is_none() {
                    return Err(format!(
                        "the {kind} record at line {} of {path} is not an object",
                        index + 1
                    ));
                }
                validate_record(kind, record)?;
            }
            actual_counts.insert(
                kind.to_owned(),
                u64::try_from(records.len()).expect("a stream's length fits in a u64"),
            );
            streams.push(KindStream {
                kind: kind.to_owned(),
                count: records.len(),
                records,
            });
        } else {
            let count = count_stream_lines(bytes, path)?;
            actual_counts.insert(
                kind.to_owned(),
                u64::try_from(count).expect("a stream's length fits in a u64"),
            );
            foreign.push(KindStream {
                kind: kind.to_owned(),
                records: Vec::new(),
                count,
            });
        }
    }
    streams.sort_by_key(|stream| {
        NATIVE_KINDS
            .iter()
            .position(|kind| *kind == stream.kind)
            .unwrap_or(NATIVE_KINDS.len())
    });
    let mut tombstones = Vec::new();
    if let Some(bytes) = files.get("audit/tombstones.jsonl") {
        // The audit stream owns the tombstone count. A foreign
        // stream at items/tombstone.jsonl standing beside it
        // would write the same count key, and which of the two
        // the count names could not be told apart, so the pair
        // refuses by name; standing alone, the foreign stream
        // counts as the foreign kind it is, under the loop
        // above.
        if foreign.iter().any(|stream| stream.kind == "tombstone") {
            return Err(
                "the bundle carries both audit/tombstones.jsonl and a foreign items/tombstone.jsonl stream, and which of them the tombstone count names is ambiguous"
                    .to_string(),
            );
        }
        let records = parse_ndjson(bytes)
            .map_err(|error| format!("the stream at audit/tombstones.jsonl: {error}"))?;
        actual_counts.insert(
            "tombstone".to_owned(),
            u64::try_from(records.len()).expect("a stream's length fits in a u64"),
        );
        for record in &records {
            tombstones.push(extract_tombstone(record)?);
        }
    }
    // The audit log counts whenever it stands, as the
    // tombstone stream beside it does, so a log stream the
    // manifest does not count mismatches like any other kind.
    if let Some(bytes) = files.get("audit/log.jsonl") {
        actual_counts.insert(
            "log".to_owned(),
            u64::try_from(count_stream_lines(bytes, "audit/log.jsonl")?)
                .expect("a stream's length fits in a u64"),
        );
    }
    let counts = verified_counts(&manifest.declared_counts, &actual_counts)?;
    Ok(Streams {
        native: streams,
        foreign,
        tombstones,
        counts,
    })
}

/// Load and verify a bundle from its directory, the whole of
/// planning's reading: the walk, the manifest, the agreement
/// of the two integrity records, the re-hash of every listed
/// file, the bundleDigest recomputation, the accounting for
/// every file in the tree, and the counts proven against the
/// streams. Any failure refuses the bundle whole.
fn load_bundle(dir: &Path) -> Result<BundleData, String> {
    let files = walk_tree(dir)?;
    let manifest = parse_manifest(&files)?;
    let digest = verify_integrity(&files, &manifest)?;
    let Streams {
        native: streams,
        foreign,
        tombstones,
        counts,
    } = read_streams(&files, &manifest)?;
    let embeddings: Vec<String> = files
        .keys()
        .filter(|rel| rel.starts_with("embeddings/"))
        .cloned()
        .collect();
    Ok(BundleData {
        format: manifest.format,
        generator: manifest.generator,
        created_at: manifest.created_at,
        conformance: manifest.conformance,
        export_mode: manifest.export_mode,
        coverage: manifest.coverage,
        digest,
        counts,
        streams,
        foreign,
        tombstones,
        embeddings,
        files,
    })
}

/// A record member read as a checked short field: a string
/// when it stands, separator-checked, refused in any other
/// shape. The fields the rendering places inside authored
/// lines read through here, at extraction as the family does.
fn checked_text(record: &Node, key: &str, what: &str) -> Result<Option<String>, String> {
    match record_text(record, key, what)? {
        None => Ok(None),
        Some(text) => {
            check_name(text, key)?;
            Ok(Some(text.to_owned()))
        }
    }
}

/// A record member read as a checked list of short fields.
fn checked_list(record: &Node, key: &str, what: &str) -> Result<Vec<String>, String> {
    let values = record_string_list(record, key, what)?;
    for value in &values {
        check_name(value, key)?;
    }
    Ok(values)
}

/// The id a record carries, checked, when it carries one.
fn record_id(record: &Node, what: &str) -> Result<Option<String>, String> {
    checked_text(record, "id", what)
}

/// Validate one native record at load: its field names and
/// its id separator-checked, the short fields the rendering
/// places inside authored lines read and checked in their
/// kinds' own terms, and the id required on the kinds whose
/// sections stand as entries. Prose fields are not read here;
/// the rendering's neutralization paths carry them.
fn validate_record(kind: &str, record: &Node) -> Result<(), String> {
    let what = format!("a {kind} record");
    let entries = entries_of(record, &what)?;
    for (key, _) in entries {
        check_name(key, "field name")?;
    }
    let id = record_id(record, &what)?;
    let id_required =
        matches!(kind, "episode" | "entity" | "edge" | "fact") || ID_KINDS.contains(&kind);
    if id_required && id.is_none() {
        return Err(format!("a {kind} record carries no id"));
    }
    if matches!(kind, "episode" | "entity" | "edge" | "fact") {
        checked_text(record, "claimClass", &what)?;
        checked_text(record, "assertedBy", &what)?;
        checked_list(record, "mergedFrom", &what)?;
    }
    match kind {
        "episode" => {
            checked_text(record, "eventTime", &what)?;
        }
        "fact" => {
            checked_text(record, "episodeID", &what)?;
            checked_text(record, "supersededBy", &what)?;
        }
        "edge" => {
            checked_text(record, "edgeType", &what)?;
            checked_text(record, "srcEntityID", &what)?;
            checked_text(record, "dstEntityID", &what)?;
            checked_text(record, "supersededBy", &what)?;
            checked_list(record, "evidenceEpisodeIDs", &what)?;
        }
        _ => {}
    }
    Ok(())
}

/// The foreign fields a record carries, the keys outside its
/// kind's schema set, in the record's own order.
fn foreign_keys(record: &Node, kind: &str) -> Vec<String> {
    let Some(members) = known_members(kind) else {
        return Vec::new();
    };
    let Some(entries) = record.as_map() else {
        return Vec::new();
    };
    entries
        .iter()
        .map(|(key, _)| key.clone())
        .filter(|key| !members.contains(&key.as_str()))
        .collect()
}

/// Render the tombstone marks a record carries, one line per
/// tombstone that targets it, each line stating the import
/// does not honour the tombstone.
fn push_marks(lines: &mut Vec<String>, marks: &[&str]) {
    for tombstone in marks {
        lines.push(format!(
            "- Targeted by tombstone `{tombstone}`, which this import does not honour"
        ));
    }
}

/// Render a record's foreign fields line, when it carries any.
fn push_foreign(lines: &mut Vec<String>, record: &Node, kind: &str) {
    let foreign = foreign_keys(record, kind);
    if !foreign.is_empty() {
        lines.push(format!("- Foreign fields: {}", backticked(&foreign)));
    }
}

/// Render a record's typed provenance, the fields the format's
/// RFC-0003 names, in the format's own terms and unupgraded.
fn push_provenance(lines: &mut Vec<String>, record: &Node, what: &str) -> Result<(), String> {
    if let Some(class) = checked_text(record, "claimClass", what)? {
        lines.push(format!("- Claim class: {class}"));
    }
    if let Some(by) = checked_text(record, "assertedBy", what)? {
        lines.push(format!("- Asserted by: {by}"));
    }
    let merged = checked_list(record, "mergedFrom", what)?;
    if !merged.is_empty() {
        lines.push(format!("- Merged from: {}", backticked(&merged)));
    }
    Ok(())
}

/// Render one episode's entry.
fn render_episode(lines: &mut Vec<String>, record: &Node, marks: &[&str]) -> Result<(), String> {
    let what = "an episode record";
    let id = record_id(record, what)?.unwrap_or_default();
    lines.push(String::new());
    lines.push("### Episode".to_string());
    lines.push(format!("- Id: `{id}`"));
    if let Some(at) = checked_text(record, "eventTime", what)? {
        lines.push(format!("- Event time: {at}"));
    }
    push_provenance(lines, record, what)?;
    push_foreign(lines, record, "episode");
    push_marks(lines, marks);
    let prose = record_text(record, "details", what)?
        .or(record_text(record, "text", what)?)
        .or(record_text(record, "summary", what)?);
    if let Some(prose) = prose {
        lines.push(String::new());
        push_text(lines, prose);
    }
    Ok(())
}

/// Render one fact's entry. The subject, predicate and object
/// stand as carried; a fact carrying none of them renders its
/// text instead, through the neutralization path.
fn render_fact(lines: &mut Vec<String>, record: &Node, marks: &[&str]) -> Result<(), String> {
    let what = "a fact record";
    let id = record_id(record, what)?.unwrap_or_default();
    lines.push(String::new());
    lines.push("### Fact".to_string());
    lines.push(format!("- Id: `{id}`"));
    let subject = record_text(record, "subject", what)?;
    let predicate = record_text(record, "predicate", what)?;
    let object = record_text(record, "object", what)?;
    if subject.is_none() && predicate.is_none() && object.is_none() {
        if let Some(text) = record_text(record, "text", what)? {
            lines.push(String::new());
            push_text(lines, text);
        }
    } else {
        if let Some(subject) = subject {
            push_labelled(lines, "- Subject:", subject);
        }
        if let Some(predicate) = predicate {
            push_labelled(lines, "- Predicate:", predicate);
        }
        if let Some(object) = object {
            push_labelled(lines, "- Object:", object);
        }
    }
    push_provenance(lines, record, what)?;
    if let Some(by) = checked_text(record, "supersededBy", what)? {
        lines.push(format!("- Superseded by: `{by}`"));
    }
    if let Some(episode) = checked_text(record, "episodeID", what)? {
        lines.push(format!("- Episode: `{episode}`"));
    }
    push_foreign(lines, record, "fact");
    push_marks(lines, marks);
    Ok(())
}

/// Render one entity's entry.
fn render_entity(lines: &mut Vec<String>, record: &Node, marks: &[&str]) -> Result<(), String> {
    let what = "an entity record";
    let id = record_id(record, what)?.unwrap_or_default();
    lines.push(String::new());
    lines.push("### Entity".to_string());
    lines.push(format!("- Id: `{id}`"));
    let name = record_text(record, "canonicalName", what)?
        .or(record_text(record, "name", what)?)
        .or(record_text(record, "title", what)?);
    if let Some(name) = name {
        push_labelled(lines, "- Name:", name);
    }
    push_provenance(lines, record, what)?;
    push_foreign(lines, record, "entity");
    push_marks(lines, marks);
    Ok(())
}

/// Render one edge's entry.
fn render_edge(lines: &mut Vec<String>, record: &Node, marks: &[&str]) -> Result<(), String> {
    let what = "an edge record";
    let id = record_id(record, what)?.unwrap_or_default();
    lines.push(String::new());
    lines.push("### Edge".to_string());
    lines.push(format!("- Id: `{id}`"));
    if let Some(kind) = checked_text(record, "edgeType", what)? {
        push_labelled(lines, "- Type:", &kind);
    }
    if let Some(from) = checked_text(record, "srcEntityID", what)? {
        lines.push(format!("- From: `{from}`"));
    }
    if let Some(to) = checked_text(record, "dstEntityID", what)? {
        lines.push(format!("- To: `{to}`"));
    }
    push_provenance(lines, record, what)?;
    if let Some(by) = checked_text(record, "supersededBy", what)? {
        lines.push(format!("- Superseded by: `{by}`"));
    }
    let evidence = checked_list(record, "evidenceEpisodeIDs", what)?;
    if !evidence.is_empty() {
        lines.push(format!("- Evidence episodes: {}", backticked(&evidence)));
    }
    push_foreign(lines, record, "edge");
    push_marks(lines, marks);
    Ok(())
}

/// Render one record of a kind whose entries stand by id
/// alone, the entry carrying its foreign fields and its
/// tombstone marks beside the id.
fn render_id_entry(
    lines: &mut Vec<String>,
    record: &Node,
    kind: &str,
    marks: &[&str],
) -> Result<(), String> {
    let what = format!("a {kind} record");
    let id = record_id(record, &what)?.unwrap_or_default();
    lines.push(String::new());
    lines.push(format!("- Id: `{id}`"));
    push_foreign(lines, record, kind);
    push_marks(lines, marks);
    Ok(())
}

/// Render one tombstone's entry in the quarantine section,
/// naming the members as the bundle carries them and, when
/// its target stands among the carried records under the
/// kind the tombstone names, the section the target stands
/// in; when it does not, the entry says the targeted record
/// stands in no entry of its own.
fn render_tombstone(
    lines: &mut Vec<String>,
    tombstone: &Tombstone,
    sections: &BTreeMap<(String, String), String>,
) {
    lines.push(String::new());
    lines.push("### Tombstone".to_string());
    lines.push(format!("- Id: `{}`", tombstone.id));
    lines.push(format!("- Operation: {}", tombstone.op));
    push_labelled(lines, "- Target kind:", &tombstone.target_kind);
    lines.push(format!("- Target: `{}`", tombstone.target_id));
    lines.push(format!("- Deleted at: {}", tombstone.deleted_at));
    if let Some(reason) = &tombstone.reason {
        push_labelled(lines, "- Reason:", reason);
    }
    push_labelled(lines, "- Actor:", &tombstone.actor);
    lines.push("- Proof of reach:".to_string());
    for (key, value) in &tombstone.derived {
        match value {
            DerivedValue::List(ids) => {
                if ids.is_empty() {
                    lines.push(format!("  - {key}: none"));
                } else {
                    lines.push(format!("  - {key}: {}", backticked(ids)));
                }
            }
            DerivedValue::Text(text) => {
                lines.push(format!("  - {key}: {text}"));
            }
        }
    }
    match sections.get(&(tombstone.target_kind.clone(), tombstone.target_id.clone())) {
        Some(section) => {
            lines.push(format!(
                "- The targeted record stands in the {section} section of this concept, unharmed."
            ));
        }
        None => {
            lines.push(
                "- The targeted record does not stand individually in this concept.".to_string(),
            );
        }
    }
}

/// The body of a bundle's concept as it stands in the file,
/// the leading blank line after the frontmatter fence
/// included, so the re-import's edit check compares the same
/// bytes the writer wrote.
fn body_in_file(data: &BundleData, name: &str, tree_rel: &str) -> Result<String, String> {
    Ok(format!("\n{}", render_body(data, name, tree_rel)?))
}

/// Render the body's identity block: the title, the
/// manifest's identity lines as the bundle declares them, the
/// stored tree's naming, the digest the verification proved,
/// and the conformance line the scope fixes, the read-side L1
/// shape claimed and no more.
fn render_identity(lines: &mut Vec<String>, data: &BundleData, name: &str, tree_rel: &str) {
    lines.push("# Imported memory bundle".to_string());
    lines.push(String::new());
    lines.push(format!("- Bundle: `{name}`"));
    lines.push(format!("- Declared format: {}", data.format));
    push_labelled(lines, "- Generator:", &data.generator);
    push_labelled(lines, "- Created at:", &data.created_at);
    push_labelled(lines, "- Declared conformance level:", &data.conformance);
    push_labelled(lines, "- Export mode:", &data.export_mode);
    if let Some((from, to)) = &data.coverage {
        lines.push(format!("- Coverage: {from} to {to}"));
    }
    lines.push(format!("- Stored bundle: `{tree_rel}`"));
    lines.push(format!("- Bundle digest: `{}`", data.digest));
    lines.push(
        "- Conformance: this import reads the bundle at the read-side shape the format \
         calls L1. It does not propagate deletions, and it claims no L2 standing."
            .to_string(),
    );
    if !data.embeddings.is_empty() {
        lines.push(format!(
            "- Embeddings: {}, carried verbatim and not verified by hash",
            backticked(&data.embeddings)
        ));
    }
}

/// Render one native kind's section at the fixed grain: the
/// four carried kinds and the id kinds as entries, and the
/// id-less kinds as their count alone.
fn render_stream_section(
    lines: &mut Vec<String>,
    stream: &KindStream,
    marks: &BTreeMap<(String, String), Vec<&str>>,
) -> Result<(), String> {
    lines.push(String::new());
    lines.push(format!("## {}", section_title(&stream.kind)));
    let entries = ID_KINDS.contains(&stream.kind.as_str())
        || matches!(stream.kind.as_str(), "episode" | "entity" | "edge" | "fact");
    if !entries {
        lines.push(String::new());
        if stream.count == 1 {
            lines.push("1 record stands in the stored bundle.".to_string());
        } else {
            lines.push(format!(
                "{} records stand in the stored bundle.",
                stream.count
            ));
        }
        return Ok(());
    }
    for record in &stream.records {
        let record_marks = match record_id(record, "a record")? {
            Some(id) => marks
                .get(&(stream.kind.clone(), id))
                .cloned()
                .unwrap_or_default(),
            None => Vec::new(),
        };
        match stream.kind.as_str() {
            "episode" => render_episode(lines, record, &record_marks)?,
            "fact" => render_fact(lines, record, &record_marks)?,
            "entity" => render_entity(lines, record, &record_marks)?,
            "edge" => render_edge(lines, record, &record_marks)?,
            _ => render_id_entry(lines, record, &stream.kind, &record_marks)?,
        }
    }
    Ok(())
}

/// Render a bundle's concept body, the bundle's account of
/// itself carried unupgraded: the manifest's identity, the
/// verified counts, one section per kind at the fixed grain,
/// the foreign kinds by count, and the tombstones in their
/// quarantine section.
fn render_body(data: &BundleData, name: &str, tree_rel: &str) -> Result<String, String> {
    // The marks and the section cross-references key on the
    // kind and the id together, a tombstone naming its target
    // by both, so a record sharing an id with a tombstone's
    // target under another kind is never marked or named for
    // it.
    let mut marks: BTreeMap<(String, String), Vec<&str>> = BTreeMap::new();
    let mut sections: BTreeMap<(String, String), String> = BTreeMap::new();
    for stream in &data.streams {
        for record in &stream.records {
            if let Some(id) = record_id(record, "a record")? {
                sections.insert(
                    (stream.kind.clone(), id),
                    section_title(&stream.kind).to_string(),
                );
            }
        }
    }
    for tombstone in &data.tombstones {
        marks
            .entry((tombstone.target_kind.clone(), tombstone.target_id.clone()))
            .or_default()
            .push(&tombstone.id);
    }
    let mut lines: Vec<String> = Vec::new();
    render_identity(&mut lines, data, name, tree_rel);
    lines.push(String::new());
    lines.push("## Counts".to_string());
    for (kind, count) in &data.counts {
        lines.push(format!("- {kind}: {count}"));
    }
    for stream in &data.streams {
        render_stream_section(&mut lines, stream, &marks)?;
    }
    if !data.foreign.is_empty() {
        lines.push(String::new());
        lines.push("## Foreign kinds".to_string());
        for stream in &data.foreign {
            lines.push(String::new());
            if stream.count == 1 {
                lines.push(format!(
                    "- `{}`: 1 record, carried in the stored bundle and not rendered record by record",
                    stream.kind
                ));
            } else {
                lines.push(format!(
                    "- `{}`: {} records, carried in the stored bundle and not rendered record by record",
                    stream.kind, stream.count
                ));
            }
        }
    }
    if !data.tombstones.is_empty() {
        lines.push(String::new());
        lines.push("## Tombstones".to_string());
        lines.push(String::new());
        lines.push(
            "This import does not honour tombstones. A tombstone is the bundle's own \
             erasure claim, and each one stands below as the bundle states it. Every \
             targeted record that stands in this concept as an entry of its own stands \
             unharmed there, marked where it stands, and a tombstone whose target \
             stands in no entry of its own says so in its entry. The stored bundle \
             keeps the tombstone itself."
                .to_string(),
        );
        for tombstone in &data.tombstones {
            render_tombstone(&mut lines, tombstone, &sections);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

/// The frontmatter keys the import itself writes or drops on
/// a re-import. Every other standing key is an unknown key,
/// and the profile's rule carries unknown keys over untouched.
const MANAGED_KEYS: [&str; 12] = [
    "type",
    "title",
    "description",
    "generated",
    "sources",
    "verified",
    "stale_after",
    "superseded_by",
    "x-looseleaf-mem-format",
    "x-looseleaf-mem-digest",
    "x-looseleaf-mem-source",
    "x-looseleaf-mem-lockfile",
];

/// The raw frontmatter blocks of the standing concept's
/// unknown keys, in their standing order, carried byte for
/// byte into the rewritten concept's frontmatter.
fn preserved_blocks(text: &str, frontmatter: &Frontmatter) -> Vec<String> {
    preserved_blocks_keeping(text, frontmatter, &[])
}

/// The preserved blocks with named managed keys carried over
/// too, for the provenance-only re-import, which keeps the
/// standing `verified` and `stale_after` blocks because the
/// bundle's content has not materially changed.
fn preserved_blocks_keeping(text: &str, frontmatter: &Frontmatter, keep: &[&str]) -> Vec<String> {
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

/// Whether the standing concept's `sources` name the derived
/// stored tree, the test that separates this import's own
/// concept from an import of the same bundle made from a
/// different tree.
fn sources_name(frontmatter: &Frontmatter, tree_rel: &str) -> bool {
    let Some(Value::List(items)) = frontmatter.get("sources") else {
        return false;
    };
    items.iter().any(|item| match item {
        Value::Scalar(text) => text == tree_rel,
        Value::Map(_) => item.get("resource").and_then(Value::as_scalar) == Some(tree_rel),
        Value::List(_) => false,
    })
}

/// Read the standing concept's lockfile state, refusing the
/// states the import cannot read, and return the standing
/// lockfile's bytes when one stands named by the concept, the
/// bytes the caller's comparisons then use. Standing is
/// decided by reading, on the family's discipline: a marker
/// naming the lockfile is the naming, and the named path must
/// be a regular file the import can read, a marker whose file
/// is missing or not a readable file being divergent state.
/// The concept's sources must carry the lockfile entry naming
/// the same path, the concept's second naming, and a marker
/// standing with that entry gone is divergent state too. A
/// lockfile file standing with no marker naming it is an
/// orphan. Each state is refused on every path that reads the
/// concept.
fn check_lockfile_standing(
    frontmatter: &Frontmatter,
    lock_path: &Path,
    concept_rel: &str,
    lock_rel: &str,
) -> std::io::Result<Option<Vec<u8>>> {
    match frontmatter.get_scalar("x-looseleaf-mem-lockfile") {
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

/// Render a bundle concept's frontmatter, in the family's
/// form: the profile's fixed keys, the sources naming the
/// stored tree and any lockfile, the import's markers, and
/// the preserved unknown blocks.
fn render_frontmatter(
    name: &str,
    data: &BundleData,
    origin: &str,
    at: &str,
    tree_rel: &str,
    lock_rel: Option<&str>,
    preserved: &[String],
) -> String {
    let description = format!(
        "Portable Memory bundle {name}, a .mem import under declared format {}",
        data.format
    );
    let mut out = format!(
        "---\ntype: Curated Memory\ntitle: {}\ndescription: {}\ngenerated: {{ by: \"process:{PROFILE_NAME}\", at: \"{}\" }}\nsources:\n  - id: mem-bundle\n    resource: {}\n    title: Portable Memory bundle imported into this concept\n",
        render_scalar(name),
        render_scalar(&description),
        escape_quoted(at),
        render_scalar(tree_rel),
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
        "x-looseleaf-mem-format: {}\nx-looseleaf-mem-digest: {}\nx-looseleaf-mem-source: {}",
        render_scalar(&data.format),
        render_scalar(&data.digest),
        render_scalar(origin),
    );
    if let Some(lock_rel) = lock_rel {
        let _ = writeln!(out, "x-looseleaf-mem-lockfile: {}", render_scalar(lock_rel));
    }
    for block in preserved {
        out.push_str(block);
        out.push('\n');
    }
    out.push_str("---\n");
    out
}

/// The concept and stored-tree paths a bundle name derives,
/// from the source directory's base name: the name with a
/// trailing `.mem` stripped, its slug in the curated layer,
/// the concept at `curated/<slug>.md` and the tree at
/// `curated/<slug>.mem`. A name carrying a separator character,
/// a name deriving no slug, and a slug landing on a reserved
/// name are each refused by name.
fn derived_paths(source: &Path) -> Result<(String, String, String), String> {
    let Some(base) = source.file_name().and_then(|name| name.to_str()) else {
        return Err(format!(
            "the source path {} names no bundle directory the import can derive a concept from",
            source.display()
        ));
    };
    let name = base.strip_suffix(".mem").unwrap_or(base);
    if name.is_empty() {
        return Err(format!(
            "the source path {} names no bundle the import can derive a concept from",
            source.display()
        ));
    }
    check_name(name, "bundle name")?;
    let slug = slug_of(name);
    if slug.is_empty() {
        return Err(format!(
            "the bundle name {name} derives no path in the curated layer"
        ));
    }
    if slug == "index" || slug == "log" {
        return Err(format!(
            "the bundle name {name} derives the reserved path curated/{slug}.md"
        ));
    }
    Ok((
        name.to_owned(),
        format!("curated/{slug}.md"),
        format!("curated/{slug}.mem"),
    ))
}

/// What the occupancy check decided for one bundle, before
/// any write, so a refusal anywhere refuses the import whole.
enum Plan {
    /// Nothing stands at the derived paths.
    Fresh {
        /// What the write does with the handed-in lockfile.
        lockfile: LockfileAction,
    },
    /// The standing import's stored tree is byte-identical to
    /// the bundle handed in, over every carried file, and the
    /// standing body still stands as that tree renders it.
    Already,
    /// The standing import's stored tree differs, and the
    /// concept may be rewritten under the preservation rules.
    /// A provenance-only change, where the tree stands
    /// identical and only the handed-in lockfile differs,
    /// takes this plan too, with no stamps dropped, the
    /// standing stamps carried over in the preserved blocks,
    /// and the stored tree left standing untouched.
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
        /// Whether the write stores the tree again. A
        /// provenance-only re-import does not, its standing tree
        /// being byte-identical to the bundle already.
        rewrite_tree: bool,
        /// The standing tree's files the new tree does not
        /// carry, removed in the stored-files phase.
        removals: Vec<String>,
    },
}

/// Refuse a standing concept the import does not own: one
/// whose markers do not name this bundle and this stored tree,
/// and one carrying a `superseded_by` pointer, whose
/// deprecation no import reverses, on every path and before
/// any write.
fn check_standing_ownership(
    frontmatter: &Frontmatter,
    name: &str,
    concept_rel: &str,
    tree_rel: &str,
) -> std::io::Result<()> {
    let not_owned = || {
        invalid_input(format!(
            "{concept_rel} already carries a concept the import did not write, and the import overwrites nothing it does not own"
        ))
    };
    if frontmatter.get_scalar("x-looseleaf-mem-format").is_none() {
        return Err(not_owned());
    }
    match frontmatter.get_scalar("title") {
        None => return Err(not_owned()),
        Some(other) if other != name => {
            return Err(invalid_input(format!(
                "{concept_rel} already carries the import of the bundle {other}, and the import overwrites nothing it does not own"
            )));
        }
        Some(_) => {}
    }
    if frontmatter.get_scalar("x-looseleaf-mem-digest").is_none()
        || frontmatter.get_scalar("x-looseleaf-mem-source").is_none()
    {
        return Err(not_owned());
    }
    if !sources_name(frontmatter, tree_rel) {
        return Err(invalid_input(format!(
            "{concept_rel} is an import of the bundle {name} from a different stored copy than {tree_rel}, and the import overwrites nothing it does not own"
        )));
    }
    if frontmatter.get("superseded_by").is_some() {
        return Err(invalid_input(format!(
            "the concept for the bundle {name} carries a superseded_by pointer, and the import reverses no deprecation"
        )));
    }
    Ok(())
}

/// Check the standing body still stands as the standing tree
/// renders it, the test that separates an untouched import
/// from a human edit. Both re-import paths run it, the changed
/// path before it rewrites and the no-op path before it
/// certifies the import as already standing, so a stored tree
/// left ahead of its concept by an interrupted write is
/// refused loudly instead of certified.
fn check_body_untouched(
    body: &str,
    standing: &BundleData,
    name: &str,
    tree_rel: &str,
) -> std::io::Result<()> {
    let rendered = body_in_file(standing, name, tree_rel).map_err(|error| {
        invalid_input(format!(
            "the stored bundle at {tree_rel} no longer renders, {error}"
        ))
    })?;
    if rendered != body {
        return Err(invalid_input(format!(
            "the concept for the bundle {name} has been edited since its import, and the import writes only a concept that still stands as it rendered it; reconcile the edits by hand"
        )));
    }
    Ok(())
}

/// Decide one bundle's act from what stands at its derived
/// paths, following the occupancy rule. The marker keys
/// identify an import, and the stored tree's bytes, compared
/// file for file over the whole tree, decide between the
/// no-op and the changed re-import.
fn plan_import(
    root: &Path,
    data: &BundleData,
    name: &str,
    concept_rel: &str,
    tree_rel: &str,
    lock_rel: &str,
    lockfile: Option<&[u8]>,
) -> std::io::Result<Plan> {
    let concept_path = root.join(concept_rel);
    let tree_path = root.join(tree_rel);
    let lock_path = root.join(lock_rel);
    if !concept_path.exists() {
        if tree_path.exists() {
            return Err(invalid_input(format!(
                "a stored .mem bundle stands at {tree_rel} with no import concept beside it, and the import cannot tell what it belongs to"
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
    check_standing_ownership(frontmatter, name, concept_rel, tree_rel)?;
    let tree_metadata = match std::fs::symlink_metadata(&tree_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(invalid_input(format!(
                "the stored bundle at {tree_rel} is missing, so the import cannot tell whether {concept_rel} was edited"
            )));
        }
        Err(error) => return Err(error),
    };
    if !tree_metadata.is_dir() {
        return Err(invalid_input(format!(
            "the stored copy at {tree_rel} is not a directory, so the import cannot tell whether {concept_rel} was edited"
        )));
    }
    let manifest_metadata = std::fs::symlink_metadata(tree_path.join("manifest.json"));
    match manifest_metadata {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {}
        _ => {
            return Err(invalid_input(format!(
                "the stored bundle at {tree_rel} carries no manifest.json standing as a regular file, so the import cannot tell whether {concept_rel} was edited"
            )));
        }
    }
    let standing_lockfile =
        check_lockfile_standing(frontmatter, &lock_path, concept_rel, lock_rel)?;
    let standing = load_bundle(&tree_path).map_err(|error| {
        invalid_input(format!(
            "the stored bundle at {tree_rel} no longer reads as a bundle, {error}"
        ))
    })?;
    if standing.files == data.files {
        check_body_untouched(&parsed.body, &standing, name, tree_rel)?;
        let Some(bytes) = lockfile else {
            return Ok(Plan::Already);
        };
        if standing_lockfile.as_deref() == Some(bytes) {
            return Ok(Plan::Already);
        }
        return Ok(Plan::Reimport {
            dropped_verified: false,
            dropped_stale_after: false,
            preserved: preserved_blocks_keeping(&text, frontmatter, &["verified", "stale_after"]),
            lockfile: LockfileAction::Write,
            rewrite_tree: false,
            removals: Vec::new(),
        });
    }
    check_body_untouched(&parsed.body, &standing, name, tree_rel)?;
    let action = if lockfile.is_some() {
        LockfileAction::Write
    } else if standing_lockfile.is_some() {
        LockfileAction::Standing
    } else {
        LockfileAction::None
    };
    let removals = standing
        .files
        .keys()
        .filter(|rel| !data.files.contains_key(*rel))
        .cloned()
        .collect();
    Ok(Plan::Reimport {
        dropped_verified: frontmatter.get("verified").is_some(),
        dropped_stale_after: frontmatter.get("stale_after").is_some(),
        preserved: preserved_blocks(&text, frontmatter),
        lockfile: action,
        rewrite_tree: true,
        removals,
    })
}

/// Write a bundle's stored tree, every carried file at its
/// bundle-relative path under the tree root, each through the
/// family's temp-and-rename byte writer, and then remove the
/// standing files the new tree does not carry, pruning the
/// directories they empty. The tree lands whole in the
/// stored-files phase, before any concept.
fn write_tree(
    root: &Path,
    tree_rel: &str,
    data: &BundleData,
    removals: &[String],
) -> std::io::Result<()> {
    let tree_root = root.join(tree_rel);
    for (rel, bytes) in &data.files {
        let target = tree_root.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        write_bytes_via_temp(&target, bytes)?;
    }
    let mut emptied: Vec<PathBuf> = Vec::new();
    for rel in removals {
        let target = tree_root.join(rel);
        std::fs::remove_file(&target)?;
        let mut ancestor = target.parent().map(Path::to_path_buf);
        while let Some(dir) = ancestor {
            if dir == tree_root {
                break;
            }
            emptied.push(dir.clone());
            ancestor = dir.parent().map(Path::to_path_buf);
        }
    }
    emptied.sort();
    emptied.dedup();
    emptied.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
    for dir in emptied {
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}

/// Import one Portable Memory bundle into a bundle, as one
/// curated concept.
///
/// The bundle is verified whole before the first write, in
/// the spec's order: its manifest parses and declares a
/// format this import carries, its file list and its
/// CHECKSUMS file agree, every listed file re-hashes to the
/// digest both records name, its bundleDigest recomputes
/// where it stands, no listed path escapes the bundle, every
/// file in its tree is accounted for, and its manifest's
/// counts equal the records its streams carry. Any failure
/// refuses the bundle whole with nothing written. The bundle
/// lands at the curated path its source directory's name
/// derives, with the bundle's whole tree stored verbatim
/// beside the concept at the same path with the `.md`
/// extension replaced by `.mem`, and the concept's `sources`
/// naming that stored tree. A standing import whose stored
/// tree is byte-identical to the bundle, file for file, is
/// reported already imported and written nothing. A standing
/// import whose tree differs is rewritten under the
/// preservation rules, unknown frontmatter keys carried over
/// untouched, the `verified` stamp and any `stale_after`
/// dropped and reported in the outcome, a standing
/// `superseded_by` refusing outright, and a body differing
/// from the stored tree's rendering refusing as a human edit
/// the import will not overwrite. Anything else standing at
/// the derived paths is refused by name.
///
/// The caller may hand in the bytes of the lockfile that
/// pinned the bundle's fetch, as `lockfile`, under the
/// discipline the family carries: the bytes store verbatim at
/// the concept's path with its extension replaced by
/// `.lock.json`, the concept names them in a second `sources`
/// entry and in the `x-looseleaf-mem-lockfile` marker, a
/// re-import handing in none leaves a standing lockfile
/// exactly as it stands, and a handed-in lockfile differing
/// where the tree is unchanged is a provenance-only re-import
/// with no stamps dropped.
///
/// A tombstone is never honoured. Each tombstone the bundle
/// carries renders in the concept's tombstone section as the
/// bundle states it, and a record it targets stands unharmed
/// in its own section, marked as targeted by a tombstone this
/// import does not honour.
///
/// # Errors
///
/// Returns an error when the stamp is not a real calendar
/// date with an optional real time, when the origin names
/// nothing, when the source names no derivable bundle, when
/// the bundle fails any of its verification steps, when what
/// stands at the derived paths is not this bundle's import or
/// cannot be read, or when a write fails.
pub fn import_mem(
    root: &Path,
    source: &Path,
    origin: &str,
    at: &str,
    lockfile: Option<&[u8]>,
) -> std::io::Result<ImportedBundle> {
    if stamp_parts(at).is_none() {
        return Err(invalid_input(format!(
            "the stamp {at} is not a real calendar date with an optional real time"
        )));
    }
    if origin.trim().is_empty() {
        return Err(invalid_input("the origin names nothing".to_owned()));
    }
    let (name, concept_rel, tree_rel) = derived_paths(source).map_err(invalid_input)?;
    let lock_rel = lockfile_rel(&concept_rel);
    let data = load_bundle(source).map_err(invalid_input)?;
    let plan = plan_import(
        root,
        &data,
        &name,
        &concept_rel,
        &tree_rel,
        &lock_rel,
        lockfile,
    )?;
    let (preserved, outcome, action, rewrite_tree, removals): (
        &[String],
        MemOutcome,
        LockfileAction,
        bool,
        &[String],
    ) = match &plan {
        Plan::Already => (
            &[],
            MemOutcome::AlreadyImported,
            LockfileAction::None,
            false,
            &[],
        ),
        Plan::Fresh { lockfile } => (&[], MemOutcome::Imported, *lockfile, true, &[]),
        Plan::Reimport {
            dropped_verified,
            dropped_stale_after,
            preserved,
            lockfile,
            rewrite_tree,
            removals,
        } => (
            preserved.as_slice(),
            MemOutcome::Reimported {
                dropped_verified: *dropped_verified,
                dropped_stale_after: *dropped_stale_after,
            },
            *lockfile,
            *rewrite_tree,
            removals.as_slice(),
        ),
    };
    if matches!(plan, Plan::Already) {
        return Ok(ImportedBundle {
            name,
            path: concept_rel,
            outcome,
        });
    }
    // The concept's body is rendered in planning, before any
    // write, so a rendering refusal refuses the import whole.
    let body = body_in_file(&data, &name, &tree_rel).map_err(invalid_input)?;
    std::fs::create_dir_all(root.join("curated"))?;
    if rewrite_tree {
        write_tree(root, &tree_rel, &data, removals)?;
    }
    if let (LockfileAction::Write, Some(bytes)) = (action, lockfile) {
        write_bytes_via_temp(&root.join(&lock_rel), bytes)?;
    }
    let frontmatter = render_frontmatter(
        &name,
        &data,
        origin,
        at,
        &tree_rel,
        (!matches!(action, LockfileAction::None)).then_some(lock_rel.as_str()),
        preserved,
    );
    write_via_temp(&root.join(&concept_rel), &format!("{frontmatter}{body}"))?;
    Ok(ImportedBundle {
        name,
        path: concept_rel,
        outcome,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{
        MAX_FILE_BYTES, MAX_FILES, MAX_TOTAL_BYTES, MemOutcome, canonical_json, check_file_count,
        check_file_len, check_total_bytes, import_mem, parse_ndjson, sha256_hex,
    };
    use crate::ogs::parse_json;
    use crate::osi::Node;

    /// The path of a Phase 16 fixture, the canonical vectors
    /// and the sample fact stream the tests read.
    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("mem")
            .join(name)
    }

    /// Parse a JSON text the test itself supplies.
    fn parsed(text: &str) -> Node {
        parse_json(text).expect("the test's document parses")
    }

    #[test]
    fn sha256_matches_the_published_fips_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            sha256_hex(
                b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmno\
                  ijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"
            ),
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
        );
        assert_eq!(
            sha256_hex("a".repeat(1_000_000).as_bytes()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn canonical_json_matches_every_conformance_vector() {
        let text = fs::read_to_string(fixture("canonical-json.json"))
            .expect("read the canonical vectors fixture");
        let root = parsed(&text);
        let vectors = root
            .get("vectors")
            .and_then(Node::as_list)
            .expect("the vectors stand in the fixture");
        assert_eq!(vectors.len(), 26, "the fixture carries 26 vectors");
        for vector in vectors {
            let name = vector
                .get("name")
                .and_then(Node::as_scalar)
                .expect("a vector's name stands");
            let input = vector.get("input").expect("a vector's input stands");
            let canonical = vector
                .get("canonical")
                .and_then(Node::as_scalar)
                .expect("a vector's canonical form stands");
            let digest = vector
                .get("sha256")
                .and_then(Node::as_scalar)
                .expect("a vector's digest stands");
            let produced = canonical_json(input)
                .unwrap_or_else(|error| panic!("vector {name} refused: {error}"));
            assert_eq!(produced, canonical, "vector {name}");
            assert_eq!(sha256_hex(produced.as_bytes()), digest, "vector {name}");
        }
    }

    #[test]
    fn canonical_json_lays_floats_out_by_the_ecmascript_rule() {
        // Below 1e-6 the ECMAScript rule the spec names switches
        // to an exponent, where a plain decimal layout would
        // keep writing zeros; at 1e-6 exactly it does not.
        assert_eq!(
            canonical_json(&parsed("{\"a\":0.0000001}")).expect("serializes"),
            "{\"a\":1e-7}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":0.000001}")).expect("serializes"),
            "{\"a\":0.000001}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":100.0}")).expect("serializes"),
            "{\"a\":100}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":-0}")).expect("serializes"),
            "{\"a\":0}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":1.5e3}")).expect("serializes"),
            "{\"a\":1500}"
        );
    }

    #[test]
    fn canonical_json_keeps_strings_and_tokens_apart() {
        // A quoted scalar is a string even when its text reads
        // as a number or a literal; a bare token is never one.
        assert_eq!(
            canonical_json(&parsed("{\"a\":\"123\"}")).expect("serializes"),
            "{\"a\":\"123\"}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":\"null\"}")).expect("serializes"),
            "{\"a\":\"null\"}"
        );
        assert_eq!(
            canonical_json(&parsed("{\"a\":null,\"b\":true}")).expect("serializes"),
            "{\"a\":null,\"b\":true}"
        );
    }

    #[test]
    fn canonical_json_refuses_outside_the_guaranteed_domain() {
        let whole_float = canonical_json(&parsed("{\"a\":10000000000000000.0}"))
            .expect_err("a whole float at 1e16 refuses");
        assert!(
            whole_float.contains("1e16"),
            "the refusal names the bound: {whole_float}"
        );
        let beyond_integer = canonical_json(&parsed("{\"a\":18446744073709551616}"))
            .expect_err("an integer beyond 2^64-1 refuses");
        assert!(
            beyond_integer.contains("integer range"),
            "the refusal names the range: {beyond_integer}"
        );
        let non_finite = canonical_json(&parsed("{\"a\":1e999}"))
            .expect_err("a float beyond the finite range refuses");
        assert!(
            non_finite.contains("finite"),
            "the refusal names the range: {non_finite}"
        );
        let foreign_key =
            canonical_json(&parsed("{\"café\":1}")).expect_err("a non-ASCII key refuses");
        assert!(
            foreign_key.contains("non-ASCII"),
            "the refusal names the key: {foreign_key}"
        );
    }

    #[test]
    fn ndjson_reads_a_stream_in_order() {
        let values = parse_ndjson(b"{\"a\":1}\n{\"b\":[1,2]}\n\"x\"\n").expect("the stream parses");
        assert_eq!(values.len(), 3);
        assert_eq!(
            values[0].get("a").and_then(Node::as_scalar),
            Some("1"),
            "the first value stands first"
        );
        assert_eq!(
            values[1]
                .get("b")
                .and_then(Node::as_list)
                .map(<[Node]>::len),
            Some(2),
            "the second value carries its array"
        );
        assert_eq!(
            values[2].as_scalar(),
            Some("x"),
            "the third value stands last"
        );
        // Each value's canonical form reproduces its line, so
        // the reader and the serializer agree on the stream.
        let rejoined = values
            .iter()
            .map(|value| canonical_json(value).expect("each value serializes"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(rejoined, "{\"a\":1}\n{\"b\":[1,2]}\n\"x\"");
    }

    #[test]
    fn ndjson_refuses_a_blank_interior_line() {
        let error =
            parse_ndjson(b"{\"a\":1}\n\n{\"b\":2}\n").expect_err("a blank interior line refuses");
        assert!(
            error.contains("empty line at line 2"),
            "the refusal names the line: {error}"
        );
    }

    #[test]
    fn ndjson_refuses_a_truncated_final_value() {
        let error =
            parse_ndjson(b"{\"a\":1}\n{\"b\":\n").expect_err("a truncated final value refuses");
        assert!(
            error.contains("line 2"),
            "the refusal names the line: {error}"
        );
    }

    #[test]
    fn ndjson_refuses_an_unterminated_last_line() {
        let error = parse_ndjson(b"{\"a\":1}").expect_err("a last line with no line feed refuses");
        assert!(
            error.contains("no terminating line feed"),
            "the refusal names the framing: {error}"
        );
    }

    #[test]
    fn ndjson_carries_the_strict_readers_discipline() {
        let duplicate =
            parse_ndjson(b"{\"a\":1,\"a\":2}\n").expect_err("a duplicate key in a line refuses");
        assert!(
            duplicate.contains("duplicate key"),
            "the refusal is the reader's own: {duplicate}"
        );
        let deep = format!("{}{}\n", "[".repeat(129), "]".repeat(129));
        let error = parse_ndjson(deep.as_bytes()).expect_err("nesting past 128 refuses");
        assert!(
            error.contains("128"),
            "the refusal names the bound: {error}"
        );
        let at_bound = format!("{}{}\n", "[".repeat(128), "]".repeat(128));
        assert_eq!(
            parse_ndjson(at_bound.as_bytes())
                .expect("nesting at 128 parses")
                .len(),
            1,
            "nesting at the bound itself parses"
        );
        assert_eq!(
            parse_ndjson(b"").expect("an empty stream parses").len(),
            0,
            "an empty stream carries no values"
        );
    }

    #[test]
    fn ndjson_reads_the_sample_fact_stream() {
        let bytes = fs::read(fixture("fact.jsonl")).expect("read the sample fact stream");
        let values = parse_ndjson(&bytes).expect("the sample stream parses");
        assert_eq!(values.len(), 2, "the sample carries two facts");
        assert_eq!(
            values[0].get("id").and_then(Node::as_scalar),
            Some("fact_1")
        );
        assert_eq!(
            values[0].get("claimClass").and_then(Node::as_scalar),
            Some("inferred"),
            "the first fact carries its typed provenance"
        );
        assert_eq!(
            values[1]
                .get("mergedFrom")
                .and_then(Node::as_list)
                .map(<[Node]>::len),
            Some(2),
            "the second fact names the records it merged"
        );
        // The sample's lines are canonical as they stand, so
        // the serializer reproduces the stream byte for byte.
        let text = String::from_utf8(bytes).expect("the sample stream is UTF-8");
        let rejoined = values
            .iter()
            .map(|value| canonical_json(value).expect("each fact serializes"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            rejoined + "\n",
            text,
            "the stream round-trips byte for byte"
        );
    }

    /// The stamp the import tests run under.
    const AT: &str = "2026-12-02T10:00:00Z";

    /// One episode stream, the smallest bundle content the
    /// import tests assemble around.
    const EPISODE_STREAM: &str =
        "{\"details\":\"A note.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\"}\n";

    /// A writable directory for one import test, named for the
    /// test and cleared before use.
    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("looseleaf-mem-unit-{tag}-{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("clear the old directory");
        }
        fs::create_dir_all(&dir).expect("create the directory");
        dir
    }

    /// Write one file of a bundle under assembly.
    fn write_file(dir: &Path, rel: &str, bytes: &[u8]) {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().expect("a parent stands")).expect("create the parents");
        fs::write(path, bytes).expect("write the file");
    }

    /// Assemble a valid bundle named pin.mem under `dir` from
    /// its data files, the manifest and CHECKSUMS computed with
    /// the crate's own hash, and return the source directory.
    fn assemble(dir: &Path, files: &[(&str, &str)]) -> PathBuf {
        let source = dir.join("pin.mem");
        let mut entries = String::new();
        let mut sums = String::new();
        let mut counts: Vec<(String, usize)> = Vec::new();
        for (index, (path, content)) in files.iter().enumerate() {
            use std::fmt::Write as _;
            let digest = sha256_hex(content.as_bytes());
            if index > 0 {
                entries.push(',');
            }
            let _ = write!(
                entries,
                "{{\"bytes\":{},\"path\":\"{path}\",\"sha256\":\"{digest}\"}}",
                content.len()
            );
            let _ = writeln!(sums, "{digest}  {path}");
            let kind = if *path == "audit/tombstones.jsonl" {
                "tombstone"
            } else if *path == "audit/log.jsonl" {
                "log"
            } else {
                path.strip_prefix("items/")
                    .and_then(|rest| rest.strip_suffix(".jsonl"))
                    .expect("a stream path")
            };
            let carried = content.matches('\n').count();
            if let Some((_, total)) = counts.iter_mut().find(|(name, _)| name.as_str() == kind) {
                *total += carried;
            } else {
                counts.push((kind.to_owned(), carried));
            }
            write_file(&source, path, content.as_bytes());
        }
        counts.sort();
        let counts_text = counts
            .iter()
            .map(|(kind, total)| format!("\"{kind}\":{total}"))
            .collect::<Vec<_>>()
            .join(",");
        let manifest = format!(
            "{{\"bundleDigest\":\"{}\",\"conformanceLevel\":\"L2\",\"counts\":{{{counts_text}}},\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{entries}],\"format\":\"1.2.0\",\"generator\":\"unit-fixture/1.0\",\"schemaVersion\":0}}\n",
            sha256_hex(sums.as_bytes())
        );
        write_file(&source, "manifest.json", manifest.as_bytes());
        write_file(&source, "CHECKSUMS", sums.as_bytes());
        source
    }

    #[test]
    fn a_dynamic_bundle_imports() {
        let dir = temp_dir("dynamic");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let imported = import_mem(&root, &source, "bundles/pin.mem", AT, None).expect("imports");
        assert_eq!(imported.name, "pin");
        assert_eq!(imported.path, "curated/pin.md");
        assert_eq!(imported.outcome, MemOutcome::Imported);
        assert!(root.join("curated/pin.mem/manifest.json").is_file());
    }

    #[test]
    fn a_checksum_mismatch_refuses_and_writes_nothing() {
        let dir = temp_dir("checksum");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(
            &source,
            "items/episode.jsonl",
            b"{\"details\":\"Altered.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"ep_one\"}\n",
        );
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("hashes to"),
            "the refusal names the hash: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
        assert!(!root.join("curated/pin.mem").exists(), "no tree written");
    }

    #[test]
    fn a_checksums_manifest_disagreement_refuses() {
        let dir = temp_dir("disagreement");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let sums = fs::read_to_string(source.join("CHECKSUMS")).expect("read CHECKSUMS");
        let first = sums.as_bytes()[0];
        let replacement = if first == b'0' { "1" } else { "0" };
        let altered = format!("{replacement}{}", &sums[1..]);
        assert_ne!(altered, sums, "the alteration changes the record");
        write_file(&source, "CHECKSUMS", altered.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("disagree over"),
            "the refusal names the disagreement: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_bundle_digest_mismatch_refuses() {
        let dir = temp_dir("digest");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let manifest = fs::read_to_string(source.join("manifest.json")).expect("read manifest");
        let digest = sha256_hex(fs::read(source.join("CHECKSUMS")).expect("read").as_slice());
        let altered = manifest.replace(&digest, &"0".repeat(64));
        assert_ne!(altered, manifest, "the digest stands in the manifest");
        write_file(&source, "manifest.json", altered.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("bundleDigest"),
            "the refusal names the digest: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn an_escaping_path_refuses() {
        let dir = temp_dir("escape");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = dir.join("pin.mem");
        let digest = sha256_hex(b"{}\n");
        let sums = format!("{digest}  ../outside.jsonl\n");
        let manifest = format!(
            "{{\"counts\":{{}},\"conformanceLevel\":\"L2\",\"createdAt\":\"2026-12-01T22:57:08Z\",\"exportMode\":\"full\",\"files\":[{{\"bytes\":3,\"path\":\"../outside.jsonl\",\"sha256\":\"{digest}\"}}],\"format\":\"1.2.0\",\"generator\":\"unit-fixture/1.0\",\"schemaVersion\":0}}\n"
        );
        write_file(&source, "manifest.json", manifest.as_bytes());
        write_file(&source, "CHECKSUMS", sums.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("does not stay inside the bundle"),
            "the refusal names the escape: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    #[cfg(unix)]
    fn a_symlink_in_the_tree_refuses() {
        let dir = temp_dir("symlink");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let outside = dir.join("outside.jsonl");
        fs::write(&outside, EPISODE_STREAM).expect("write the outside file");
        fs::remove_file(source.join("items/episode.jsonl")).expect("clear the stream");
        std::os::unix::fs::symlink(&outside, source.join("items/episode.jsonl"))
            .expect("plant the link");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("symbolic link"),
            "the refusal names the link: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn an_unlisted_file_refuses() {
        let dir = temp_dir("unlisted");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "items/extra.jsonl", b"{}\n");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("does not list"),
            "the refusal names the accounting: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_counts_mismatch_refuses() {
        let dir = temp_dir("counts");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let manifest = fs::read_to_string(source.join("manifest.json")).expect("read manifest");
        let altered = manifest.replace("\"episode\":1", "\"episode\":2");
        assert_ne!(altered, manifest, "the count stands in the manifest");
        write_file(&source, "manifest.json", altered.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("counts 2 episode records, and the bundle carries 1"),
            "the refusal names the counts: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn the_size_bound_refuses_past_itself() {
        check_file_len("items/episode.jsonl", MAX_FILE_BYTES).expect("the bound itself stands");
        let error = check_file_len("items/episode.jsonl", MAX_FILE_BYTES + 1)
            .expect_err("past the bound refuses");
        assert!(
            error.contains("bound"),
            "the refusal names the bound: {error}"
        );
    }

    #[test]
    fn a_markdown_file_in_a_stream_path_refuses() {
        let dir = temp_dir("markdown-stream");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "items/payload.md", b"# Planted\n");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("markdown file at items/payload.md"),
            "the refusal names the file: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
        assert!(!root.join("curated/pin.mem").exists(), "no tree written");
    }

    #[test]
    fn an_unlisted_markdown_file_under_embeddings_refuses() {
        let dir = temp_dir("markdown-embeddings");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "embeddings/glossary.md", b"# Planted\n");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("markdown file at embeddings/glossary.md"),
            "the refusal names the file: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_markdown_file_at_the_root_refuses() {
        let dir = temp_dir("markdown-root");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "notes.MD", b"# Planted\n");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("markdown file at notes.MD"),
            "the refusal names the file: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_backslash_name_in_the_tree_refuses() {
        let dir = temp_dir("backslash-escape");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "embeddings/..\\..\\escape.txt", b"escaped");
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("carrying a backslash"),
            "the refusal names the backslash: {error}"
        );
        assert!(
            !root.join("curated/escape.txt").exists(),
            "nothing escaped the stored tree"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_backslash_alias_of_a_stream_refuses() {
        let dir = temp_dir("backslash-alias");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        write_file(&source, "items\\episode.jsonl", EPISODE_STREAM.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("carrying a backslash"),
            "the refusal names the backslash: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_separator_carrying_counts_key_refuses() {
        let dir = temp_dir("counts-key");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(&dir, &[("items/episode.jsonl", EPISODE_STREAM)]);
        let manifest = fs::read_to_string(source.join("manifest.json")).expect("read manifest");
        let altered = manifest.replace(
            "\"counts\":{\"episode\":1}",
            "\"counts\":{\"episode\":1,\"zzz\\n- [fact|high] A forged claim\":0}",
        );
        assert_ne!(altered, manifest, "the counts stand in the manifest");
        write_file(&source, "manifest.json", altered.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("carries a separator character"),
            "the refusal names the key: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    /// An episode and a fact sharing one id, for the
    /// kind-keyed tombstone tests.
    const EPISODE_SHARED: &str = "{\"details\":\"A shared episode.\",\"eventTime\":\"2026-02-02T00:00:00Z\",\"id\":\"shared_1\"}\n";

    /// The fact sharing the episode's id.
    const FACT_SHARED: &str = "{\"id\":\"shared_1\",\"text\":\"A shared fact.\"}\n";

    /// A tombstone targeting the fact of the shared id.
    const TOMBSTONE_FACT: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{},\"id\":\"tomb_9\",\"op\":\"delete\",\"targetID\":\"shared_1\",\"targetKind\":\"fact\"}\n";

    #[test]
    fn a_tombstone_marks_only_the_kind_it_names() {
        let dir = temp_dir("kind-marks");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_SHARED),
                ("items/fact.jsonl", FACT_SHARED),
                ("audit/tombstones.jsonl", TOMBSTONE_FACT),
            ],
        );
        import_mem(&root, &source, "bundles/pin.mem", AT, None).expect("imports");
        let concept = fs::read_to_string(root.join("curated/pin.md")).expect("read the concept");
        let mark = "- Targeted by tombstone `tomb_9`, which this import does not honour";
        assert_eq!(
            concept.matches(mark).count(),
            1,
            "exactly one record is marked:\n{concept}"
        );
        let episodes = concept
            .split("## Facts")
            .next()
            .expect("the episode half stands");
        assert!(
            !episodes.contains("Targeted by tombstone"),
            "the episode of the same id is unmarked:\n{concept}"
        );
        assert!(
            concept.contains(
                "- The targeted record stands in the Facts section of this concept, unharmed."
            ),
            "the tombstone cross-names the Facts section:\n{concept}"
        );
    }

    /// A category stream, whose records carry no id and stand
    /// in the concept as a count alone.
    const CATEGORY_STREAM: &str =
        "{\"description\":\"Household things.\",\"name\":\"household\"}\n";

    /// A tombstone targeting the category by its name.
    const TOMBSTONE_CATEGORY: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{},\"id\":\"tomb_8\",\"op\":\"delete\",\"targetID\":\"household\",\"targetKind\":\"category\"}\n";

    /// A tombstone targeting an episode the bundle does not
    /// carry.
    const TOMBSTONE_ABSENT: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{},\"id\":\"tomb_7\",\"op\":\"delete\",\"targetID\":\"ep_gone\",\"targetKind\":\"episode\"}\n";

    #[test]
    fn a_tombstone_whose_target_stands_in_no_entry_says_so() {
        let dir = temp_dir("no-entry");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let tombs = format!("{TOMBSTONE_CATEGORY}{TOMBSTONE_ABSENT}");
        let source = assemble(
            &dir,
            &[
                ("items/category.jsonl", CATEGORY_STREAM),
                ("audit/tombstones.jsonl", tombs.as_str()),
            ],
        );
        import_mem(&root, &source, "bundles/pin.mem", AT, None).expect("imports");
        let concept = fs::read_to_string(root.join("curated/pin.md")).expect("read the concept");
        assert_eq!(
            concept
                .matches("- The targeted record does not stand individually in this concept.")
                .count(),
            2,
            "both tombstones say their targets stand in no entry:\n{concept}"
        );
        assert!(
            !concept.contains("stands in the Categories section"),
            "no cross-reference is invented:\n{concept}"
        );
        assert!(
            concept.contains("stands in this concept as an entry of its own"),
            "the preamble scopes its claim:\n{concept}"
        );
    }

    #[test]
    fn the_aggregate_bounds_refuse_past_themselves() {
        check_file_count(MAX_FILES).expect("the file bound itself stands");
        let error = check_file_count(MAX_FILES + 1).expect_err("past the file bound refuses");
        assert!(
            error.contains("file bound"),
            "the refusal names the bound: {error}"
        );
        check_total_bytes(MAX_TOTAL_BYTES).expect("the total bound itself stands");
        let error =
            check_total_bytes(MAX_TOTAL_BYTES + 1).expect_err("past the total bound refuses");
        assert!(
            error.contains("byte bound"),
            "the refusal names the bound: {error}"
        );
    }

    #[test]
    fn a_bundle_with_too_many_files_refuses() {
        let dir = temp_dir("too-many-files");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = dir.join("pin.mem");
        fs::create_dir_all(&source).expect("create the source");
        for index in 0..=MAX_FILES {
            fs::write(source.join(format!("file{index:04}.txt")), b"").expect("write a file");
        }
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("file bound"),
            "the refusal names the bound: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_bundle_past_the_total_byte_bound_refuses() {
        let dir = temp_dir("too-many-bytes");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = dir.join("pin.mem");
        fs::create_dir_all(&source).expect("create the source");
        // Five sparse files of sixty mebibytes each stand
        // under the per-file bound and over the total bound
        // together.
        for index in 0..5 {
            let file =
                fs::File::create(source.join(format!("part{index}.bin"))).expect("create a part");
            file.set_len(60 * 1024 * 1024).expect("stretch the part");
        }
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("byte bound"),
            "the refusal names the bound: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn an_undeclared_log_count_refuses() {
        let dir = temp_dir("log-count");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("audit/log.jsonl", "{}\n"),
            ],
        );
        let manifest = fs::read_to_string(source.join("manifest.json")).expect("read manifest");
        let altered = manifest.replace(",\"log\":1", "");
        assert_ne!(altered, manifest, "the log count stands in the manifest");
        write_file(&source, "manifest.json", altered.as_bytes());
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error
                .to_string()
                .contains("counts 0 log records, and the bundle carries 1"),
            "the refusal names the counts: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    /// A tombstone targeting the assembled episode, for the
    /// audit accounting tests.
    const TOMBSTONE_ONE: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{},\"id\":\"tomb_1\",\"op\":\"delete\",\"targetID\":\"ep_one\",\"targetKind\":\"episode\"}\n";

    #[test]
    fn a_foreign_tombstone_stream_beside_the_audit_stream_refuses() {
        let dir = temp_dir("tombstone-clash");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("items/tombstone.jsonl", "{}\n"),
                ("audit/tombstones.jsonl", TOMBSTONE_ONE),
            ],
        );
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("ambiguous"),
            "the refusal names the ambiguity: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    #[test]
    fn a_foreign_tombstone_stream_alone_counts_as_its_kind() {
        let dir = temp_dir("tombstone-foreign");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("items/tombstone.jsonl", "{}\n{}\n"),
            ],
        );
        import_mem(&root, &source, "bundles/pin.mem", AT, None).expect("imports");
        let concept = fs::read_to_string(root.join("curated/pin.md")).expect("read the concept");
        assert!(
            concept.contains("- tombstone: 2"),
            "the foreign stream counts as its kind:\n{concept}"
        );
        assert!(
            concept.contains("`tombstone`: 2 records, carried in the stored bundle"),
            "the foreign section names it:\n{concept}"
        );
    }

    /// A tombstone whose proof-of-reach carries structured
    /// members, an object and a list with an object inside it.
    const TOMBSTONE_STRUCTURED: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"chain\":[{\"from\":\"ep_one\",\"to\":\"ep_two\"}],\"episodeLinkCount\":0,\"reach\":{\"hops\":2,\"via\":\"sync\"}},\"id\":\"tomb_2\",\"op\":\"delete\",\"targetID\":\"ep_one\",\"targetKind\":\"episode\"}\n";

    #[test]
    fn a_structured_proof_of_reach_member_renders_in_canonical_form() {
        let dir = temp_dir("structured-derived");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("audit/tombstones.jsonl", TOMBSTONE_STRUCTURED),
            ],
        );
        import_mem(&root, &source, "bundles/pin.mem", AT, None).expect("imports");
        let concept = fs::read_to_string(root.join("curated/pin.md")).expect("read the concept");
        assert!(
            concept.contains("  - chain: [{\"from\":\"ep_one\",\"to\":\"ep_two\"}]"),
            "the list stands in canonical form:\n{concept}"
        );
        assert!(
            concept.contains("  - reach: {\"hops\":2,\"via\":\"sync\"}"),
            "the object stands in canonical form:\n{concept}"
        );
        assert!(
            concept.contains("  - episodeLinkCount: 0"),
            "the bare count stands as before:\n{concept}"
        );
    }

    /// A tombstone whose proof-of-reach carries an object
    /// keyed outside the canonical form's guaranteed domain.
    const TOMBSTONE_FOREIGN_DERIVED: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"reach\":{\"café\":1}},\"id\":\"tomb_3\",\"op\":\"delete\",\"targetID\":\"ep_one\",\"targetKind\":\"episode\"}\n";

    #[test]
    fn a_proof_of_reach_member_outside_the_canonical_domain_refuses() {
        let dir = temp_dir("foreign-derived");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("audit/tombstones.jsonl", TOMBSTONE_FOREIGN_DERIVED),
            ],
        );
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("non-ASCII"),
            "the refusal names the domain: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }

    /// A tombstone whose structured proof-of-reach member
    /// carries a separator character inside a string, which
    /// the canonical form emits raw.
    const TOMBSTONE_SEPARATOR_DERIVED: &str = "{\"actor\":\"user\",\"deletedAt\":\"2024-03-09T16:00:00Z\",\"derived\":{\"reach\":{\"note\":\"a\u{2028}b\"}},\"id\":\"tomb_4\",\"op\":\"delete\",\"targetID\":\"ep_one\",\"targetKind\":\"episode\"}\n";

    #[test]
    fn a_proof_of_reach_member_carrying_a_separator_refuses() {
        let dir = temp_dir("separator-derived");
        let root = dir.join("bundle");
        fs::create_dir_all(&root).expect("create the root");
        let source = assemble(
            &dir,
            &[
                ("items/episode.jsonl", EPISODE_STREAM),
                ("audit/tombstones.jsonl", TOMBSTONE_SEPARATOR_DERIVED),
            ],
        );
        let error = import_mem(&root, &source, "bundles/pin.mem", AT, None)
            .expect_err("the import refuses");
        assert!(
            error.to_string().contains("separator character"),
            "the refusal names the separator: {error}"
        );
        assert!(!root.join("curated/pin.md").exists(), "no concept written");
    }
}
