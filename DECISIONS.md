# DECISIONS

The locked decisions for looseleaf. This record is banked from the Phase 1
design record, which Main confirmed on 2026-11-20 with all four scope
amendments approved. Changes to this record are decisions in their own
right and are gated the same way the synthesis contract gates its own
changes. Nothing in this record is revised silently.

Rename recorded 2026-11-20. This repository was created as faircopy and
renamed to looseleaf the same day, on the owner's ruling that the earlier
name carried too much legal register. The Phase 1 design record and the
loss ledger stand as the historical gate record under the name they were
written with and are not rewritten.

## D1. The product

Looseleaf is a memory system for AI agents, stored as plain files the user
owns. The store is a bundle of Markdown files with YAML frontmatter that
follows the Open Knowledge Format (OKF) at version 0.3. Looseleaf is a
profile of that standard plus a synthesis discipline. It is not a memory
server, it holds no database, and reading and search are left to the
existing consumers of the format.

The name is the product in one word. A looseleaf binder holds pages that
can be rearranged, replaced and removed. That is the shape of the memory
itself. Daily pages are added as the days accumulate, curated pages are
replaced as the facts change, and stale pages are retired by supersession
rather than vanishing.

## D2. The two legs

The field of file-native agent memory is crowded and the generic seat is
taken several times over. Looseleaf stands on two legs and no others.

The first leg is OKF v0.3 nativity. None of the incumbent file memory
products is built on the standard. Looseleaf's bundle layout is a profile
of OKF v0.3, its trust fields carry real values under the standard's own
rules, and its bundles validate with the official validator.

The second leg is the synthesis discipline as a published and testable
method. What a synthesis pass may promote, what it may supersede, what
provenance every surviving claim carries and what stays human-gated are
written down as a contract that any host agent can execute and any
auditor can check. The discipline is proven on a real memory tree, the
Muse memory system of the repository owner, whose shape the Phase 1
conversion test ran against in full.

## D3. Ceded ground

Ground held by others is ceded, not contested.

Markdown memory with compaction and supersession is conceded to
Palinode, which shipped it first, with git versioning, rollback and
hybrid search in one tool. Supersession enforced at search time inside a
memory server is conceded to the rwnalds Engram build, which withholds
superseded notes and explains each withholding. Reading and searching an
OKF bundle over MCP is conceded to okf-agent-memory. The general OKF
upkeep engine is the engine seat's ground and the OKF trust auditor is
the auditor seat's ground. Looseleaf consumes their primitives and
checks rather than reimplementing them.

The claim that survives the concessions is narrow. Nobody else enforces
supersession in the standard's own vocabulary, in the files themselves,
with claim-level chains and no server in the loop.

## D4. The claim block convention and the registry

OKF v0.3 supersession is per concept with a single target. The memory
system looseleaf is built for supersedes at the level of the individual
claim, and the standard has no home for that. This is loss ledger entry
L-11 from the design phase, the headline finding of the Phase 1 gate.

The claim block convention carries it. A claim is a list item in a daily
or curated file with a kind and confidence tag, a stable identity that is
never reused, a verbatim quote, and its sources. A claim is never edited
in place once a later daily file exists. A correction is a new claim that
supersedes the old one, with both identities, the date and a one-line
reason recorded.

The claim registry is a generated file at the bundle root that joins
every claim chain in the bundle. The registry is a looseleaf convention
layered on OKF v0.3. It is stated as such wherever it is described and is
never presented as part of the standard itself. A superseded claim
appears in the registry as withheld, with its reason and its replacement
named, never silently dropped.

## D5. Standing directives are first-class concepts

The standing orders a memory runs under are stored as concepts of their
own type in a directives layer. A memory system that cannot represent its
own standing orders as data is missing its most load-bearing content.
This was Amendment A of the design record, approved at the gate on the
evidence of loss ledger entry L-14.

## D6. The synthesis judgment half is a skill contract

The deterministic core never calls a model. The judgment half of the
synthesis pass ships as a written skill contract in this repository,
which a host agent executes and an auditor can check. This was Amendment
C of the design record, approved at the gate.

## D7. Migration scope

The general migrator is not looseleaf's. The prototype migrator built in
the design phase stands as a test instrument for the Muse memory shape
only. A converter for the one source shape looseleaf is the product for is
a candidate to hand to the engine seat. That handoff is
provisional until that seat's own gate, and no second migration home is
built in the meantime. This was Amendment D of the design record,
approved at the gate.

## D8. Stack

A Rust workspace on the 2024 edition. The core crate is looseleaf-core and
the command line crate is looseleaf. The core is standard library only.
External crates are confined to adapters, the command line crate,
benchmarks and dev dependencies, and any exception is requested by name
with its reason. The toolchain is pinned in rust-toolchain.toml and
Cargo.lock is committed. Licensing is MIT OR Apache-2.0. The bundle
writer is byte-stable and preserves frontmatter keys it does not own.

## D9. Human gates

The following acts are never taken by the tool or by a synthesis pass on
its own authority. Creating, changing or retiring a standing directive.
Naming a relationship on a person file, which is recorded only in the
owner's own words. Superseding a claim that carries a human ruling, on
agent inference alone. Deprecating a whole concept. Deleting any file.
The first synthesis pass over any new corpus. Any change to the synthesis
contract itself.

## D10. The stated risk

Looseleaf's edge depends on the Open Knowledge Format becoming a real
interchange layer that other tools read and write. The standard is young
and that outcome is not guaranteed. If the format stays a niche
specification, looseleaf's remaining ground is the synthesis contract and
the claim convention as a method one person's agents follow, which is a
smaller product than the one designed here. This risk is accepted with
eyes open and is restated rather than buried.

A second stated risk rides with the layout. A host agent that writes
Markdown from its own templates can collide with the frontmatter type
key the profile depends on. The layout checker re-stamps the type from
the directory a file sits in, and any live memory tree stays the source
of truth until a separate cutover decision is made.

## D11. Repository transport

This repository carries its own per-repo SSH deploy key, generated on the
fleet pattern and registered to this repository alone. The repository is
not added to the existing GitHub App or token installation. Git transport
runs over SSH with that key and spends none of the REST pool.

## D12. Checkpoints

Major checkpoints take three reviews before landing. An independent
red-team re-audit of the finished state, an independent line-by-line
review of the diff on the two axes of spec fidelity and standards, and
the owner's own verification pass with the key checks re-run firsthand.
A single green run is not a review.

## D13. Writer conventions

Added 2026-11-21 with the writer slice. The frontmatter serializer
renders the canonical block form defined in PROFILE.md section 5 and
quotes a scalar only when the plain form would not parse back to the
same text, so a parsed value always renders to the same bytes. Edits
to an existing document go through a line-preserving upsert that
replaces only the target key's lines, which is the mechanism behind
the unknown-key preservation D8 requires. The claim registry format
is owned by the tool outright. Regeneration takes its generated stamp
as an input rather than reading a clock, so the same bundle state
with the same stamp renders byte-identically, and the write lands
through a sibling temporary file renamed over the target, so a failed
write never truncates the registry that was there.

## D14. Checkpoint fix pass dispositions

Added 2026-11-23 with the Phase 2 opening fix pass, which closed the
findings of the three checkpoint reviews over the checker and writer
slices. Most findings were plain repairs. The ones that are decisions
rather than repairs are recorded here.

- The layout rules the profile states as rules are errors, including
  a layer that carries no index, a daily or curated layer that
  carries no log, and a daily file whose name is not a calendar date.
  The warnings that remain are the advisory set. A directory that is
  not a profile layer, a Markdown file at the bundle root, a person
  body missing part of its six section shape, a log whose sections
  run out of newest first order, an extension key without the prefix,
  a concept whose status and replacement disagree, a supersession
  fork, and a symbolic link the walker did not follow.
- The claim kind and confidence vocabularies in PROFILE.md section 3
  are closed. A tag outside them is an error, not a new kind by use.
- The nesting rule in PROFILE.md section 5 is structural. Block
  collections nest one level under a key, a sequence item may carry
  one mapping, and the values inside those collections stay inline.
  Flow collections nest at most three deep, a cap that exists so a
  crafted value cannot recurse the parser off its stack.
- D13 stands as written. The one place the writer had drifted past
  it, quoting any scalar that contains a double quote, was brought
  back into line, because an interior double quote parses back
  unchanged in the plain form.
- The walker follows no symbolic links and skips only `.git`
  directories. Everything else in the tree is read, a file it cannot
  read is reported as unreadable rather than as empty, and a skipped
  link is reported rather than silent.
- The registry check compares identity sets in both directions and
  reads the withheld presentation in the rendered format, because a
  registry that names a claim no layer carries is as stale as one
  that drops a claim the layers carry.
- A supersession fork is a warning and a supersession cycle is an
  error. The registry renderer names the first claimant in bundle
  order while a fork is resolved, so rendering stays deterministic.

## D15. Index regeneration

Added 2026-11-23 with Phase 2 Slice 1. Layer indexes are generated
files in the shape the clean fixture already carried by hand, a
heading and one linked bullet per concept, and the renderer
reproduces the fixture's indexes byte for byte. Only layer
directories present in the bundle are written, because creating a
layer directory is a layout act rather than a writer act. A concept
with no usable title lists under its file stem, and the checker
flags the missing title on its own rule. The root index stays human
owned in this slice. Its frontmatter is the owner's, and its body
regeneration is the line-preserving edit of Slice 2.

## D16. Divergences from the official OKF skills

Added 2026-11-23 under the applicability audit of the same date. The
synthesis contract and the profile were read against the two official
Agent Skills that shipped with OKF v0.3, okf-generate and okf-consume,
including the consume skill's trust reference. Where a host agent
holding the official skills would read or write a looseleaf bundle
differently than this product expects, the divergence and its
disposition are recorded here. The claim level machinery is this
product's own by design, loss L-11 in the Phase 1 record, and is out
of scope for this entry except where the official skills touch it.

- Index entry shape. Okf-generate writes each index entry as a linked
  title followed by the concept's description, grouped under
  headings. Looseleaf layer indexes are a heading and one bare linked
  bullet per concept, byte stable across regenerations.
  Disposition, ours stands. Index entry format is not one of the
  standard's conformance rules, the description lives in the
  concept's frontmatter where consumers read it, and byte stability
  is what makes a bad regeneration visible in a diff.
- The claim registry reads as a concept. Claims.md carries the type
  Claim Registry, so an okf-consume host treats it as a concept and
  may cite it as knowledge. Disposition, accepted. Its description
  states that it is a generated index, its content is a truthful
  index of the bundle's own claim chains, and carrying a type is
  what keeps the file visible to standard tooling and to this
  product's own layout rules.
- Claim level provenance. Okf-generate cites a specific claim with a
  body footnote whose label is a sources entry id. Looseleaf carries
  claim provenance in claim blocks and the registry, so a consume
  host sees concept level sources only and no claim level citations.
  Disposition, by design under L-11. The standard has no home for
  claim level supersession. The pass keeps each concept's body
  current, so a consumer is never served superseded claim text as
  current body content.
- Sources containment. Okf-consume treats a path that resolves
  outside the bundle as an external reference to weigh, and a
  resource containing spaces as a scope descriptor rather than a
  path. The profile requires a sources resource to resolve inside
  the bundle or be an absolute URL, and the checker errors
  otherwise. Disposition, a deliberate tightening, and it stands.
  This product's provenance must be re-readable by the pass that
  verifies quotes against their sources, and unverifiable provenance
  is the defect the checker exists to catch. The dogfood run against
  the Phase 1 prototype bundle showed the rule working, 45 sources
  named the living source tree the bundle was converted from and
  none resolved in bundle.
- Generated on format only edits. Okf-generate keeps the existing
  generated value when a change only fixes format, whitespace or
  links, and restamps it on a change in meaning. The profile stamps
  the pass in generated without drawing that line. Disposition,
  adopted into the synthesis contract. The pass restamps generated
  only when it creates a concept or changes one in meaning, so a
  cosmetic edit never lapses a verification that was current against
  the earlier stamp.
- The verified self stamp. Okf-generate never records a verification
  on content its own run generated. The contract had the pass
  stamping its actor for checks it truly ran, without excluding
  content the same pass created or changed. Disposition, adopted
  into the synthesis contract. The pass never stamps a verification
  on a concept it created or changed in meaning in the same pass.
  Those concepts enter the re-verification queue instead.
- Checked and aligned, no divergence recorded. The root index
  carries frontmatter with a title, a scope description and a
  license, and consumers choose bundles by that description. Layer
  index and log files carry no frontmatter. Log entries sit under
  dated headings, newest first. Status and superseded_by carry the
  standard's meanings, including following superseded_by from a
  deprecated concept to its replacement. Verified written as one
  mapping or as a list of mappings is read natively by the consume
  trust rules, which treat a single mapping as a list of one.
  Unknown keys are preserved by every writer on both sides. Path
  fields written with a leading slash resolve from the bundle root,
  and the checker's resolver accepts that form.

## D17. Root index regeneration and log appends

Added 2026-11-23 with Phase 2 Slice 2. The root index body is a
generated layer list. Regenerating it preserves the frontmatter
span and the heading line byte for byte and rewrites only what
sits below the heading, one bullet per layer directory present in
the bundle, in profile order, rendered as a link to the layer
directory followed by the layer's concept count. A hand written
description in the old bullet shape does not survive regeneration,
because the list is generated in full and a half generated list is
how indexes drift. A root index with no frontmatter or no heading
is refused, since both are the checker's findings to report and
the owner's to supply, never the writer's to invent.

Log appends are the one dated mechanical edit. An append whose
date equals the log's newest section joins that section after its
last entry. A newer date opens a new section at the top. An older
date is refused, because placing it would edit history into order
rather than append to it. Appends exist only for the three logs
the profile names, the bundle log and the curated and daily layer
logs. A missing one of those is created with the heading the clean
fixture carries, so a checker finding about the missing file does
not block the append that repairs it. An entry is one non-empty
line, rendered as one bullet, and every date is a real calendar
date given as an argument, never a clock reading.

## D18. Synthesis pass mechanics

Added 2026-11-24 with Phase 2 Slice 3. The pass module holds the
three deterministic steps inside one synthesis pass. Staleness is
a report, never an edit. A concept is stale when its stale_after
date is earlier than the date of a stamp the caller supplies, the
report names the newest verification the concept carries, and the
tool reads no clock to produce it.

Promotion copies one claim from the daily layer into a named
curated concept with its identity, quote and sources unchanged,
landing after the target's last claim block so a promoted claim
never falls inside the superseded claims section. When the
curated layer already carries the identity, promotion compares
text, quote, sources and the supersedes link, and any difference
is drift, refused with nothing written, because overwriting drift
is how a memory product silently rewrites its own past. An
identical claim is a no-op, except that a supersession entry the
section is missing is still written, so an interrupted promotion
completes on a later pass instead of reporting itself done.

When a promotion carries a supersedes link it needs its one-line
reason, and the target's superseded claims section gains the
entry in the exact line shape the registry scanner reads, dated
by the daily file the promoted claim lives in. The entry's text
is the superseded claim's own text, read from wherever in the
bundle it lives. The daily file is never touched, because the
daily layer is append-only, and a daily claim carrying a reverse
link is refused outright, since the daily layer never holds one.

A promoted block renders its quote sub-item always as a
double-quoted scalar, the shape every quote in the daily files
and the curated layer already carries, because a quote is an
excerpt whose exact wording is the evidence and the quoted form
keeps a comma or a colon inside it unambiguous to any reader.
The first hosted run of this slice caught the renderer using the
frontmatter writer's plain form for a quote containing a comma,
which parses back correctly under this product's own scanner and
still broke the established shape.

## D19. Phase 2 checkpoint dispositions

The Phase 2 checkpoint ran the three reviews over Slices 1 to 3,
a red-team re-audit, a spec fidelity review and a standards
review, plus the owner's own verification. What they found and
what was done about it is recorded here. Two findings were
material. The rest were real and are fixed or dispositioned
below.

D18 placed the superseded claims section entry in the promotion
target. The profile places it in the concept that holds the
superseded claim, and the checker enforces the profile, so a
promotion whose replacement landed in a different concept than
the superseded claim reported success and left the bundle
failing its own check. D18's placement sentence is corrected by
this entry. The entry now goes to the concept holding the
superseded claim's curated copy, and to the target only when the
superseded claim was never promoted, which is the case the
registry has always read for a daily-only claim. The profile
also assigns the superseded-by reverse link to the promotion
moment, and promotion now writes it onto the superseded claim's
curated copy in the same pass, refusing when that copy already
names a different replacement.

Promotion's drift refusal was scoped to the named target, while
the checker's duplication and drift rules span the whole curated
layer. Promotion now scans the layer. An identity carried by
another concept refuses outright, and the target's own copy is
compared as before. The comparison still covers the supersedes
link alongside text, quote and sources, a deliberate superset of
the checker's wording-only drift rule, because a carried copy
whose chain link differs is not the same claim.

The writers never write through a symbolic link. The bundle
walker does not follow one, so a layer directory that is a link
holds no concepts the tool can see, and the index and log
writers now refuse it instead of landing files outside the
bundle. Promotion targets come from the walker and were never
exposed.

The promotion reason is validated as one non-empty line before
anything is written, because it lands inside a section entry the
registry harvests, and a reason spanning lines could forge an
entry. A superseded claim whose own text carries the words
Replaced by cannot be recorded in the section's line shape,
which the scanner splits on those words, so that promotion is
refused with the cause named rather than written unreadably.

The quote renderer's escaping is now the registry's own shared
escaping, after the review found the promotion copy escaped only
backslashes and quotes and would have written a multi-line quote
raw across lines. Body edits in the index, log and pass writers
now carry existing lines as raw slices with their own endings,
matching the frontmatter writer's preservation discipline, and a
leading byte order mark rides inside the frontmatter span, so
regeneration no longer strips it. The root index renderer
preserves the body up to and including its heading as a raw
slice, and finds the heading outside fenced code blocks. A log
append on an equal date joins after the section's last entry
rather than its last content line. A promoted block landing in a
concept that carries a superseded claims section but no claim
blocks goes before the section, never inside it. Layer index
links name the path inside the layer directory, so a concept in
a nested subdirectory points at its own file.

Staleness reporting now covers only files inside the bundle's
layers, since a root-level file is not a concept. The slice
scope's phrase about concepts carrying a verified entry and
D18's report rule conflicted, and D18's rule stands, the report
names the newest verification a concept carries and says never
when it carries none. A malformed stale_after no longer vanishes
in silence, because the checker now warns on it under
FM_STALE_AFTER and the profile states the shape the value
carries.

On the standards axis, the integration test harness is extracted
into a shared module after three phases of copies, the log scope
type names exactly the three logs the profile gives, the error
constructors and the line ending rule are shared from the writer
module, and the crate documentation names the full writer
surface. Two review observations are accepted without a change.
The write window in promotion pairs a body computed from the
bundle snapshot with a frontmatter span re-read at write time,
and a host edit inside that window is the contract's concern,
since the host is the bundle's only other writer. The synthesis
contract speaks of promotion into an entity page while the
profile confines claim blocks to the daily and curated layers,
and the implementation follows the profile. The contract phrase
is flagged here for the human gate that owns contract changes,
not amended by this pass.

## D20. Phase 3 design dispositions (2026-11-24)

Phase 3 mechanizes the pass's paperwork, the two frontmatter
stamps, the Synthesis report concept and the re-verification
queue. Its scope was reviewed before building under the three
review shape, a red team pass, a spec fidelity pass against the
design record, the profile and the contract, and a standards
pass. What they found and what changed:

- The queue's membership is the contract's created or changed
  set only. The scope's first draft folded the staleness report
  into the queue, and no source puts stale concepts there. The
  staleness report stays its own mechanic.
- The report is one concept per run, named from the run's stamp
  as synthesis/<date>-<time>.md. The first draft's one file per
  date merged two runs into a single audit unit and left the
  second run's changes carrying the first run's stamp.
- Stamp and date arguments are validated mechanically before
  any write, an actor as one non-empty line and a stamp's date
  as a real calendar date, because the staleness report orders
  verifications as strings and one garbage stamp would falsify
  it permanently.
- Stamps resolve their target through the bundle walker and
  refuse the claim registry, whose frontmatter the registry
  renderer owns outright, so a stamp there would vanish at the
  next regeneration, and any directive concept, which the
  contract human-gates against change.
- The report writer creates a missing synthesis directory and
  regenerates that layer's index in the same operation, so its
  own write never leaves the bundle failing the layout check.
- The actor prohibitions, that a machine actor never stamps a
  human actor and that a pass never verifies a concept it
  changed in the same pass, stay in the contract. A stateless
  command cannot know its caller or what else the caller
  changed, so neither is mechanically enforceable here, and
  this entry records that division openly instead of letting
  the tool pretend to enforce it.
- The queue's overlap with the upkeep engine's general
  mechanism is surfaced to Main under the design record's
  boundary. This tool builds the looseleaf pass's own instance
  only, its membership fixed by the contract.
- Accepted without change, two asymmetries the reviews noted.
  Report appends are not idempotent, matching the log writer,
  and a restamp over another actor's generated stamp proceeds
  without a warning, the diff in the bundle's history being the
  record of the change of hands.

## D21. The pass report writer (2026-11-24)

Phase 3 Slice 2 adds write-report, appending one entry to one
section of the run's Synthesis report concept. The writer
creates the report at synthesis/<date>-<time>.md from the run's
stamp, which is validated as a real calendar date and a real
time before it becomes a file name, with the profile's
frontmatter and all six contract sections in order, so every
later append is a lookup. Its generated stamp is applied
through Slice 1's stamp-generated, so the one construction of
that mapping serves both. Sections are named by pinned tokens
on the LogScope pattern, a section ends at the next level two
heading, and an existing report missing the named section is
refused as malformed. When the synthesis directory is absent
the writer creates it and regenerates that layer's index in
the same operation, through a per-layer regeneration extracted
from the index writer, so the tool's own write never leaves
the bundle failing the layout check. The convention is banked
in PROFILE section 7, and the checker warns REPORT_SHAPE on a
report-named synthesis file whose body lacks one of the six
sections, so the audited artifact is itself auditable.

## D22. The re-verification queue (2026-11-24)

Phase 3 Slice 3 adds queue, printing the re-verification queue
a pass hands on. Its membership is the contract's set and
nothing else, the concepts the pass created or changed in
meaning in the same pass, supplied one by one as --changed
paths after the stamp. Each path is resolved through the
bundle walker and refused when it names no concept, a reserved
file, the claim registry, or a daily file, and duplicates fall
out by resolved path. The output is one line per concept and a
closing count, a list and never an edit, so the host pastes
the printed queue into the report's queue section and the
report carries the queue the tool printed. The general queue
mechanism for any bundle remains the upkeep engine's under
the design record's boundary, surfaced in D20. This command is
the looseleaf pass's own instance.

## D23. Phase 3 checkpoint repairs (2026-11-24)

The phase checkpoint reviews over the landed slices found no
defect that corrupts a bundle, and the repairs below. Stamp
validation now covers the whole stamp through one shared rule,
a real calendar date plus an optional real time with digit
checks and at most a trailing Z, because the staleness report
orders stamps as strings and a garbage tail falsified that
order within the day. The report writer requires the time and
derives its file name from the same rule, so two runs at
different instants can no longer share one report through an
unvalidated tail. A report left unstamped by an interrupted
creation is healed on the next append instead of being appended
over forever. The checker's report shape test strips the file
extension case-insensitively, matching the walker, reads
sections fence-aware, and warns when the six sections stand
out of the contract order the profile states. The report
writer's heading search is fence aware on the same reasoning.
The created report's section headings are rendered from the
same constant the checker reads, so the two cannot drift. The
stamp's record reading now matches the checker's rule exactly,
scalar by and at required, other entries ignored, the whole
verified list validated before the duplicate check runs, and
an empty list refused as the malformed shape the checker flags.
Both stamps also re-read their own rendered output before
writing and refuse when it no longer parses, because wrapping
a record into a list can carry a nested value past the depth
the subset parser reads, and a stamp never writes a document
its own reader cannot take back.
The queue refuses a path carrying a line break, since its
output is pasted into the report as the audited record. The
sibling temp and rename write and the bare segment helper are
shared from the writer module now, and the command line surface
gained end-to-end tests pinning the four subcommands' output
lines and usage exits. Two findings were accepted without
change. The fixed predictable temp path beside each target is
the standing house pattern from the earlier writers, on the
owner's own tree. Two runs sharing one wall clock second still
share one report file, since the name is derived from the
run's stamp and nothing else the tool may use distinguishes
them, and telling such runs apart is the caller's stamp
discipline.

## D24. Phase 4 design dispositions (2026-11-24)

Phase 4 mechanizes concept deprecation and closes the
writer render consolidation, and its design reviews cut the
phase's other proposed command. A record-supersession
command for supersessions born inside the curated layer is
not built. The profile's chain rule puts every claim in a
daily log first and promotion is the only route into the
curated layer, so the flow the command served is one no
source authorizes, and promotion's completion semantics
already finish interrupted supersession paperwork on a
later run. The deprecation command writes the status the
profile and the checker use, deprecated, in one composed
write of the act's three keys, status, superseded_by and
the generated restamp built with the stamps' shared
construction, guarded by a re-read of the composed document
before the single write. Its target ladder is the stamps'
own, directives refused with the rest, since the contract
human-gates any change to a directive. Its replacement is
any managed concept the walker resolves, with no layer
confinement, never the target itself and never a file that
did not read cleanly. A partial act already standing is
completed, a pointer naming a different replacement is
refused as a new decision rather than an execution, a
replacement that is itself deprecated is accepted
deliberately, and the concept's claims are untouched
because the profile keeps the concept and claim axes
separate. The writer consolidation is proven by golden
byte literals captured across the render dispatch's branch
matrix before the change, not by the suite's parse
round-trips, which are blind to the indentation drift that
matters.

## D25. Phase 4 checkpoint repair dispositions (2026-11-24)

The Phase 4 checkpoint reviews found no defect in the
deprecation act's shape, and the repair pass closes the
edges they named. Deprecate now refuses to close a
supersession cycle, walking the replacement's own pointer
chain and refusing when it leads back to the target, since
D24's deliberate acceptance covers chains and a cycle is
not a chain. The repoint comparison normalizes a standing
pointer the way the checker's resolver does, so a
non-canonical pointer naming the same file completes and
is canonicalized instead of drawing a repoint refusal. A
replacement path carrying an anchor is refused, because a
pointer written with one would not resolve under the
checker. A non-scalar status is refused on the same rule
as a non-scalar pointer, that refusal itself being the one
D24 left unrecorded, and a target whose frontmatter does
not parse is now named as such. A synthesis pass report is
refused as a replacement, since a report is a run's record
and not a successor concept, while every other layer the
profile does not exclude stays eligible. The two refusal
ladders the act grew are factored into one shared rule the
stamp targets and the replacement both pass through, and
the act reads the bundle once. Two corrections to D24's
record stand here. The golden pins landed in the writer
module's own tests rather than the integration test file
the scope named, the substance being that they landed
against the unconsolidated code and held through the
consolidation. And the pin matrix covers every shape the
subset can construct, the remaining enumerated cells, a
mapping nested inside a first entry's mapping value and
the collection shapes at deeper indents, being shapes the
parser's depth cap and the profile's nesting bar keep out
of any bundle, with equivalence for them resting on the
consolidation's uniform delegation to the one entry path.

## D26. Phase 5 opening dispositions (2026-11-25)

Phase 5 opens on Main's charge with the README status
correction as its early slice and the design reviews'
dispositions recorded here before any building, as D20 and
D24 did for their phases. The cycle rule's reporting
diverges from the claim precedent deliberately. The claim
rule fires once per cycle at the registry, which is the
claim graph's natural home, and keeps self-supersession
under its own code. The concept rule fires once per
participating concept at that concept's file and treats a
self-pointer as a cycle of one, since the concept checks are
per-file in idiom and a concept cycle has no registry to be
located at. Only the cycle's own members fire, never a
concept whose chain leads into the cycle from outside. The
staleness escaping lives at the print site and covers the
verified stamp beside the path, since both fields of the
printed line can carry a line break out of a quoted
frontmatter scalar. Its one accepted ambiguity is that a
path literally holding a backslash and an n prints the same
as an escaped line break, accepted because the line's
consumer is the person reading the audited record and no
parser reads these lines. The fixture completion stands as
its own slice landing last, since it is surgery on a fixture
the whole suite stands on and the earlier slices assert
finding sets against the fixture as it stands.

## D27. Phase 5 checkpoint dispositions (2026-11-25)

The checkpoint reviews over the Phase 5 diff found the phase
faithful to its scope, and the repairs and corrections stand
here. The cycle finding's message now names the member's own
pointer beside the cycle's membership, as the scope's wording
asked. The staleness and queue closing lines escape the
caller's stamp they echo, since the stamp is validated on its
date alone and a line break in its tail would otherwise forge
a second summary line in the output the phase exists to keep
line-safe. One correction to D26 stands in this entry, since
D26 is landed history. Its accepted-ambiguity note concedes
that a path holding a literal backslash and n prints the same
as an escaped line break, and that is not so. The printer
doubles backslashes first, so the literal prints doubled and
the escaped break prints single, and a reader can reconstruct
every printed path exactly. The concession is withdrawn, and
no reader should reshape the printer to match it. Accepted
without change, with reasons. The cycle walk's cost grows
with the cube of a long chain's length in the worst case, the
same shape as the claim walk it follows, and bundles at the
product's scale sit far below the size where that binds. The
walk skeleton is shared in shape with the claim walk but not
extracted, since the two differ in edge type and reporting
and a third walk is the point where extraction pays. The
check printer and the caller-argument success lines print
their values raw, a boundary kept deliberately, since the
line-safety invariant binds the pass outputs that are pasted
into the audited record, which the closing-line repair now
covers in full. Non-ASCII line separators in file names pass
the escaping untouched, the ASCII pair being the record's
line discipline. The registry stands in the walk's node set,
so a cycle routed through a hand-edited claims file fires on
that file, which is correct detection on a bundle no tool
writes.

## D28. Phase 6 opening dispositions (2026-11-25)

Phase 6 opens on Main's charge with its design reviews'
dispositions recorded here before any building, as D20,
D24 and D26 did for their phases, and it reverses two
banked acceptances by name. D23 accepted the fixed
predictable temp path beside each target as the standing
house pattern from the earlier writers. That acceptance is
reversed. Six implementations of the sibling temp and
rename write stand in the core, the shared helper
write_via_temp serving the stamps and the report writer
and five hand-rolled copies in regenerate_layer,
regenerate_root_index, append_log, write_body and
regenerate_registry, and every one writes its temp with
fs::write, which follows a symlink planted at the temp
path. The five copies route through the one helper, and
the helper removes any file standing at the temp path
before creating its temp with create_new, so a planted
link is unlinked rather than followed and a path planted
in between refuses the write. The removal ignores exactly
the absent case, refuses on any other failure with an
error naming the temp path, and is remove_file only, so
no directory is ever removed and a directory standing at
the temp path refuses the write and stays intact. Create
failures are wrapped in an error naming the temp path as
well. The hardening's one honest delta is recorded, in a
read-only directory the failure now arrives at the removal
step rather than at the rename, with the outcome
unchanged. D27 accepted the check printer and the
caller-argument success lines printing their values raw
under one boundary. The check half of that acceptance is
reversed on the dogfood evidence, since the dogfood
records bank check output as their evidence and the
boundary D27 drew around the pass outputs does not match
where the audited record comes from. The finding's path
and message are escaped at the check print site with the
Phase 5 helper and the core values stay raw. The fields
left unescaped are closed sets, the severity label, the
static rule code and the summary's counts, and a future
change making any of them dynamic reopens this question.
The success half of D27's sentence stands, on this phase's
own reasoning that those lines echo the caller's arguments
back to the caller, and error lines on stderr stay raw as
operator diagnostics. The remaining acceptances stand as
recorded, the one-second report collision, report appends
not idempotent, a restamp proceeding without warning, the
cycle walk's cost and its unextracted skeleton, the
registry in the walk's node set, the write_body window,
and non-ASCII line separators outside the escaping
alphabet.

## D29. Phase 6 checkpoint dispositions (2026-11-25)

The checkpoint reviews over the Phase 6 diff found the
phase faithful to its scope, no defect that lets a write
follow a plant or a printed check line carry a break, and
the repairs below. The temporary write's rename step now
refuses like its other steps, wrapped in an error naming
the step and the temporary path, completing the naming
discipline the scope pinned for the removal and creation
steps and that the write step already followed. Every
refusal from the helper now keeps the underlying failure's
kind instead of re-kinding it to invalid input, since a
permission refusal is not invalid input and a caller may
match on the kind, a behaviour delta D28 did not record
and this entry does. One sentence of D28 is corrected
here, since D28 is landed history. Its read-only
directory sentence says the failure arrives at the removal
step, and that holds only when a stale temporary file
stands there to fail its unlink. With nothing standing,
the removal reports the path absent and proceeds, and the
failure arrives at the creation step. The outcome is
unchanged either way. The test net gains the two helper
consumers it lacked, a plant at the root index writer's
temp path and one at the report writer's, so every
production caller of the helper now stands behind a plant.
The family tests' shared scaffolding, the sentinel plant
and the three closing assertions, is extracted into the
shared test harness the suite already keeps, with the
sentinel file removed by a guard on both the pass and the
panic path. Accepted without change, with reasons. The
planted concept document stands verbatim in both the core
and the CLI test, inherent to a pin that spans two crates
whose harnesses cannot be shared, as the Phase 5
checkpoint recorded for the same pattern. The helper's
call sites keep two idioms, import and full path, each
file consistent with its own standing style for the same
module.

## D30. Phase 7 design dispositions (2026-11-25)

Two standings from the earlier phases are reversed here,
by name. The non-ASCII line separators standing outside
the escaping alphabet, accepted in D27 and carried in
D28's standing list, is reversed. The ground D27 recorded
was a definition, that the ASCII pair is the record's
line discipline, and the readers of the banked records
decide the question the other way, since Python's
splitlines and several editors and log readers treat the
line tabulation, the form feed, the next line control,
the line separator and the paragraph separator as line
boundaries too. The printer's helper now renders all five
as backslash u escapes beside the ASCII pair, and the
Phase 6 ground that widening would alter landed lines is
answered on the banked output, since no landed staleness,
queue or check line carries one of the five, a claim that
rests on the banked transcripts and the prototype bundle's
file names rather than on a mechanical census. Three
further characters splitlines alone treats as boundaries,
the information separators U+001C through U+001E, stand
outside the alphabet by name, since no editor or log
reader the phase can name breaks a line on them. As part
of the same reversal's completion, the re-verification
queue's refusal of a path carrying a line break widens to
the same seven characters the printer escapes, one set
stated in two places, since the queue prints one line per
path and its refusal is the only protection those lines
have. The promotion reason refusal keeps the ASCII pair
deliberately, since a written bundle file is read by the
tool's own parser, whose line discipline is the line feed
alone, and the written record's boundary is the parser's,
not the transcript's.

The second reversal is D29's acceptance of the planted
concept document standing verbatim in two crates' tests
as inherent. The harnesses cannot be shared and the
documents can, since the CLI tests already reach into the
core crate's fixture tree for their bundle copies, and
the phase's second slice moves all three verbatim plant
documents, the check plant, the staleness plant and the
separator plant this entry's phase adds, into shared
fixture files outside the clean fixture, the plant names
standing inline in both crates as the recorded residue.
The same slice takes up D29's second acceptance, the
helper's two call-site idioms, and unifies them on the
import form at the four full-path call sites in
indexes.rs, registry.rs and stamps.rs. The remaining
standings are re-weighed and stand. The one-second report
collision stands on D23's recorded reason, with this
phase's observation added that the report protocol is
several appends under one stamp by design, so a file
already standing at the run's name is the normal case the
writer must join rather than a collision it could detect.
D20's companion acceptances stand on their recorded
reasons, report appends not idempotent matching the log
writer, and a restamp over another actor's generated
stamp proceeding without a warning, the diff in the
bundle's history being the record of the change of hands.
The cycle walk's cubic cost stands on termination and
correctness rather than on bundle scale alone, since the
checker runs over trees whose provenance is not yet
trusted and a crafted long chain makes the walk slow on
input the tool is expected to face, and it terminates by
its position check and is never wrong. The unextracted
walk skeleton stands on its third-walk trigger, which the
chain follow in stamps.rs does not trip, since it walks
toward a named target and extracts no ring. The registry
in the walk's node set stands as correct detection, and
the write_body window stands under the contract's
single-writer term. The success lines and the stderr lines
stand raw on the reasoning D28 recorded.

## D31. Phase 7 checkpoint dispositions (2026-11-25)

The checkpoint reviews over the Phase 7 diff found the
phase faithful to its scope, the spec review with no
findings at any severity and the red team with none, every
printed surface either sealed by the widened alphabet or
standing inside a disposition the phase re-weighed. The
repairs below come from the standards review. The shared
plant helper the second slice added stands once in the
core crate's shared test harness, where this crate keeps
its test scaffolding, instead of once per core test file
that uses it, and the two core copies are removed. The CLI
crate's copy stands, since the crates share no harness and
its base path differs. The queue refusal test now pins
every member of the widened set, the planted line
separator case joined by the remaining four characters
against constructed paths, matching the printer side's
complete pin. One phrase of D30 is noted here, since D30
is landed history. Its second paragraph says this entry's
phase where the register's standing form is this phase.
The sentence's content is accurate and stands.

## D32. Phase 8 design dispositions (2026-11-25)

This phase opens by correcting its own scope draft on
the programme's records. The draft stated that the
registry writer, the re-verification queue and the stamp
commands had only ever run against the clean fixture,
never against a real converted tree. The Phase 6 dogfood
record shows write-registry run over a fresh copy of the
prototype bundle, the registry created on claims.md and
its standing absence resolved in the final check. The
Phase 3 dogfood record shows stamp-generated and
stamp-verified run over the prototype copy and the queue
run over one real concept in it, and the Phase 6 dogfood
ran stamp-generated over the prototype again. The stamps
act on concepts rather than claims in any case, and the
queue never reads a registry, its membership being the
concepts a pass changed, supplied one by one under D22.
The draft's slice, a fresh conversion of the current
tree by the prototype migrator, is withdrawn on four
grounds the design reviews established. The migrator
emits no claim registry and no directives layer. A
directives layer cannot be produced mechanically at all,
directive creation standing at the human gate under the
contract. The migrator's daily sample is three fixed
days, so a rerun's claim bearing layer is the layer every
dogfood already carries. And the migrator's output path
is the prototype directory itself, so a rerun would
overwrite the Phase 1 snapshot and rewrite the loss
ledger, the two records the draft's own never list
promised to protect.

What the phase takes is the narrower ground the reviews
found standing. Phase 6 created the registry as a plant
target and banked no census of its contents, so no
dogfood has examined a generated registry against the
corpus it was generated from, and the queue has never
run over more than the one hand fed concept of Phase 3.
The phase closes both gaps over the existing prototype
under the Phase 1 fixture sharing as approved, on a
fresh copy the dogfood makes, the banked prototype never
written to. The registry closure rests on a mechanical
comparison, a census taken independently from the copy's
daily and curated layers set against the generated
registry entry by entry, with the design record's Phase
1 census of the same tree standing as the independent
expectation. The queue closure rests on a derivation,
the expected membership worked out from the verified
registry and the concepts' stamps before the command
runs and matched against the printed queue line for
line. Findings the run surfaces are classed before any
is acted on, a checker verdict over the converted tree
being a corpus finding that is banked and counted, and a
command's output contradicting the corpus evidence, the
derived expectation or the tool's own contract being a
tool finding, which alone earns a repair or a standing
recorded here. Tool findings past three stop the phase
for a report to Main rather than growing it.

The standings D30 carried are re-weighed and stand, the
one-second report collision on D23's reason with the
multi-append observation, D20's companions on their
recorded reasons, the cycle walk's cost on termination
and correctness with the untrusted provenance caveat, the
unextracted walk skeleton on its third-walk trigger, the
registry in the walk's node set as correct detection,
the write_body window under the single-writer term, and
the success and stderr lines raw on D28's reasoning.
The host writer type key collision logged as L-05 in the
design record stands at risk by its Phase 1 disposition,
the checker re-deriving the expected type from the
directory, and this entry is its first re-weighing since
Phase 1, the Phase 6 and Phase 7 scopes nowhere
mentioning it, its standing resting in part on the
dogfood records' silence, which is named here as the
absence claim it is. The set is recorded as settled, to
be reopened only by a finding with evidence behind it.

## D35. Phase 9 design dispositions (2026-11-26)

Phase 9 closes the one member of the validator and
renderer disagreement family D34 left standing and runs
the pass for the first time as the cycle the contract
describes. The residue's mechanics are these. The
renderer's scan of the curated layer's superseded
sections builds its map by the superseded identity alone,
skipping reserved files, and inserts over earlier
entries, so the last entry in bundle order supplies the
date and reason printed beside whichever replacement the
claims' own map names, the first claimant in bundle
order. The validator searches the same entries by
identity and replacement together and demands the first
matching entry's reason in the withheld line. On a corpus
carrying duplicate entries for one claim the two
disagree, the writer printing one supersession's reason
where the checker demands another's, and a registry the
writer generated fails the tool's own check. The
alignment moves the renderer to the validator's keying,
the first entry in bundle order whose identity and
replacement both match the line being printed supplying
its date and reason, with the standing fallback to the
replacement's daily date and no reason when no entry
matches. The move retires the renderer's documented last
entry rule, its comment recording that the last in path
order wins, and adopts the first match both replacements
maps already use, so on a corpus with duplicate matching
entries the printed date moves with the printed reason.
The boundary of the closure is stated as plainly. The
validator reaches a withheld line's replacement by its
prefix and its reason by substring and never checks its
date, so the family closed here is the reason and
replacement disagreement, the date standing outside the
validator's reach by design. The closure is recorded
against the standing D34 left, and two tests pin it with
their plant order fixed in the scope, duplicate entries
naming one replacement and entries naming different
replacements with the other replacement's entry standing
last. The evidence half of the phase is the pass cycle
itself, a pass changing a concept in meaning, the queue
carrying exactly that changed set under D22, the report
recording the pass, a second registry regeneration over
the registry the first one wrote examined line by line,
and the re-verification act standing separate after the
pass closes, on the division D20 records. Its closure
rests on a derivation made before the run, the queue's
membership, the stampability of every concept the run
will stamp, the second regeneration's shape and the final
check's delta share by share, each read from the
baseline's own lines. What the cycle does not close is
recorded with it, a changed set larger than one concept
awaiting a pass that authors changes at scale. The two
prose supersedes pointers banked in Phase 8 stand as
corpus findings still, their treatment complete under
D33 and their repair no act of this product. The
acceptance set stands as D32 as corrected by D34 left it,
settled, to be reopened only by a finding with evidence
behind it.

## D36. Phase 9 checkpoint dispositions (2026-11-26)

The checkpoint reviews over the Phase 9 diff found the
phase faithful to its scope, the standards review with no
findings at any severity, the spec review with one minor,
and the red team with no P1 or P2 and three P3, all record
precision and none touching the code. The dispositions
stand here. The alignment's reach is one corpus shape
wider than D35's mechanics paragraph states. Where a
claim carries exactly one section entry and that entry
names a replacement no claimant carries, the old renderer
lent the withheld line the stray entry's date and reason
and the new keying misses it, so the line falls back to
the daily date with no reason. The change is the intended
direction, a rendering correction beside the disagreement
that charged it, and the second test covers the shape in
its fork form. The dogfood record's account of the second
regeneration is bounded here to what its examination
proves, the interposed acts having touched one concept's
frontmatter and added a claimless synthesis concept, the
rendering consulting curated bodies for claims and
section entries and neither act having moved one. The
queue's premise in that record holds as of the queue's
own moment, the report concept the pass also created
standing after the queue printed, outside it by the
design D22 records, the printed queue pasted into the
report the pass then wrote. The spec review's minor, the
report's sections executed under the writer's fixed
vocabulary where the scope had named a section it does
not carry, stands dispositioned in the dogfood record
where the run produced it.

## D37. Phase 10 design dispositions (2026-11-26)

The re-verification queue's refusal ladder and the stamp
ladder disagree on one concept class. The stamp ladder
refuses a directive concept in terms, the path being a
directive concept, which the contract human-gates against
change, and the one ladder serves both stamps and
deprecate's target and replacement, so no stamp and no
deprecation can touch a directive. The queue refuses a
path carrying a separator, a path naming no file, the
claim registry, a file that is not a managed concept and
a daily file, and nothing else, so a directive concept
passes its checks and prints as changed in a pass. The
admission is the seam this phase closes. The queue's
membership is the concepts a pass created or changed in
meaning, and creating, changing or retiring a directive
stands reserved to the human gate under D9, so no pass
change can place a directive in the set honestly, and the
printed queue hands the concept to a verification stamp
that refuses it, the handoff D22 built breaking at its
receiving step. The alignment gives the queue a directive
arm carrying the ladder's own reason, placed after the
managed concept check beside the daily refusal, so every
refusal the ladder already makes keeps its order and its
message, the categories being exclusive by construction.
The reservation the alignment rests on is bounded as the
ladder keeps it, to acts on a directive concept itself,
its stamps, its deprecation and now its queueing. The
layer's index regeneration and the staleness report's
listing are mechanical acts that change no directive's
content or standing and stand outside it. The seam was
named latent by Phase 9's design reviews and stood inert
on the prototype, which carries no directives layer, and
the phase's evidence is a dogfood over a copy carrying a
planted one, the refusal exercised inside the run beside
a second execution of the pass cycle. What the evidence
does not close stands as Phase 9 left it, a changed set
larger than one concept awaiting a pass that authors
changes at scale, which no dogfood fabricates. The two
prose supersedes pointers stand as corpus findings
still, their treatment complete under D33 and their
repair no act of this product, and the settled acceptance
set stands as D32 as corrected by D34 and bounded by
D36 left it, settled, to be reopened only by a finding
with evidence behind it.

## D38. Phase 10 checkpoint dispositions (2026-11-26)

The checkpoint reviews over the Phase 10 diff found the
phase faithful to its scope, the standards review with no
High and no Moderate findings, the spec review with no
MATERIAL and no moderate, and the red team with no P1 or
P2. The dispositions stand here. D37's ground rests on
D20 as well as D9, the stamp ladder's refusal of a
directive concept and its recorded reason being D20's
entry, and the citation the scope's pin named stands
supplied here, the entry's substance having carried the
ground without its number. The refusal table's new case
pins the directive ground by its phrase, the table's
standing shape, so a future rewording of the message's
tail would pass the case unnoticed. The bound is accepted
as the house's shape for this ladder, its mitigation on
this phase's own evidence being the dogfood transcript,
which prints the full sentence from the shipped binary
beside the stamp ladder's identical words. The dogfood's
refusal run stood before the pass opened rather than
after the deprecate step as the scope's sequence
paragraph listed it, the ordering the scope's sentence
charged, refusal before membership, having held between
the two queue runs themselves. The placement is inert,
the queue being a list that never edits and reads neither
the registry nor any stamp, and the record disclosed it
in its own text.

## D33. The withheld obligation scoped to carried claims (2026-11-25)

The Phase 8 dogfood surfaced a tool finding, the first
under the triage rule D32 recorded. Over the prototype
copy, write-registry produced a registry the checker
then faulted with two REGISTRY_WITHHELD errors that no
action can clear, each demanding a withheld line for a
supersedes pointer whose target no layer carries. The
corpus carries two such pointers, claims in the daily
layer whose supersedes names the superseded claim in
prose rather than by identity, the source convention's
drift, and the supersession graph already flags each as
CLAIM_SUPERSEDES_DANGLING at its own file. The registry
validator built its withheld expectation from every
supersedes pointer in every layer, while the renderer
presents only claims the bundle carries and the graph
checker scopes its edges to the daily and curated layers
and to carried targets, so a registry the tool itself
wrote could never satisfy the tool's own check on such a
corpus. The repair scopes the validator's expectation to
the renderer's and the graph checker's discipline, the
daily and curated layers and targets a layer carries, so
a dangling pointer is the graph's one finding and creates
no withheld obligation. No finding code, severity or
message changes for any satisfiable case, and the two
prose pointers stand as corpus findings, banked in the
Phase 8 dogfood record with their evidence.

## D34. Phase 8 checkpoint dispositions (2026-11-25)

The checkpoint reviews over the Phase 8 diff found the
phase faithful to its scope, the spec review with no
material or moderate findings and the standards review
with none above a Low. The repairs below come from the
red team's one P2 and the findings it stood beside. The
second repair test D33 carried, planting a claim block
in a bank concept, pinned nothing, since the bundle
loader scans claims only in the daily and curated layers
and the planted block was invisible to the validator, the
renderer and the graph alike before the repair and after
it. The test is removed, and D33's sentence crediting two
tests is corrected here, one test pinning the repair, the
dangling pointer case, and the layer guard in the
validator standing as a statement of the discipline under
the loader's older guarantee rather than as a behaviour
the suite can catch. The same review found the
validator's scan of superseded sections wider than the
renderer's by the reserved curated files, so a section
entry standing only in a layer log would have made the
validator demand a reason the writer never prints, an
obligation of the family D33 repaired. The scan now
skips reserved files as the renderer's does, and a test
pins the case on a writer generated registry, its
withheld line asserted present in its printed form.
Duplicate superseded section entries for one claim
carrying different reasons stand as a recorded residue,
the renderer's map keeping the last entry's reason while
the validator searches by identity and replacement
together, so the two can disagree only on a corpus
carrying such duplicates, and no case stands in any
record. The standards review's Low is corrected here as
the register's convention provides, D32's sentence
resting the queue closure on the verified registry and
the concepts' stamps, where the derivation the dogfood
ran followed the bundle walker's eligibility rules and
the queue's rule consults neither, as the dogfood record
already states. The spec review's three minors stand as
recorded corrections in the dogfood record, the census
premise, the queue movement's supplied set, and the
derivation sentence this entry also corrects.

## D39. Phase 11 design dispositions (2026-11-26)

The closures of Phases 9 and 10 state one bound in the
same words, a changed set larger than one concept
awaiting a pass that authors changes at scale, which no
dogfood fabricates. The bound stood because those
phases' corpus offered one change the record supported.
This phase retires the bound by performing the act it
names, a synthesis pass over the prototype bundle under
the shipped contract, promoting daily claims into the
curated layer at the scale the corpus honestly supports,
and this entry records the pass's design before any run,
as D32, D35 and D37 recorded theirs.

The census behind the design was taken over the
prototype bundle with the claim grammar and stands
banked with the scope's evidence. The daily layer
carries 170 claim openings, of which 136 carry
identities and 34 carry none and cannot be promoted,
promotion being by identity. No concept in any layer
carries any of the 136 identities, the curated layer
having been built from the standing memory's prose
rather than from claim blocks. Of the 136, 106 carry a
quote and 30 carry none. Every claim's sources are
message references, 190 distinct identities in bare and
assistant prefixed forms, and every quoted claim's
sources resolve in the runtime message store on this
box. One hundred and four quotes verify as verbatim
substrings of a named source message's body. Two do not,
a1d5b8eec0aca964d7a0c498c0a2fa2e and
f49ece3f572d99160cd755bd6798e855, and those two stand
blocked under the contract's blocked promotion rule,
recorded here by identity and destined for the pass
report's blocked section, never promoted and never
dropped silently. Two further claims,
a3e7a6d9531679e36183a524af63b30f and
281ff8d19533e0bbf087d1853d50c859, carry supersedes
pointers naming no carried identity, the prose pointers
standing since Phase 8, and the discipline's fourth gate
excludes them. One hundred and two candidates stand
before target assignment.

The selection discipline follows the contract's and the
command's rules together. A candidate carries an
identity no concept already carries, a gate that
excludes nothing on this corpus and stands recorded as
vacuous here. It carries a quote and sources. Its quote
verifies against a source re-read under the census's
procedure, the runtime message store keyed by message
identity with the quote tested as a verbatim substring
of the body. And any supersedes pointer it carries names
a carried identity, the promotion command refusing a
claim whose pointer resolves to nothing. Targets are the
curated layer's 27 concepts only, the command refusing
every other layer, and a candidate promotes only into
the curated concept whose stated subject, its title and
description, covers the claim. A candidate no curated
subject covers is not promoted and stands in the blocked
list with that reason. No catch-all target exists, no
new concept is created, and no claim's wording is
altered.

The contract's sentence permits promotion into the
curated layer or an entity page, and the shipped command
lands only in the curated layer, refusing the bundle's
people and group pages outright. That gap stands
recorded here as a standing finding. This phase follows
the command, the narrower instrument. Amending the
contract's text is a change to the contract itself and
stands human gated, and teaching the command a second
target layer is code work no charge in this phase
carries, so the gap is recorded for the gate that owns
it and neither repaired nor coded around here.

The contract's human gates are engaged one by one. No
directive is created, changed or retired and no
directive concept is touched. No relationship is named,
no entity page being a target. No supersession of any
kind is performed, no promotable claim carrying a
resolvable supersedes pointer on this corpus, so no
claim recording a human ruling can be superseded, on
inference or otherwise. No concept is deprecated and no
file is deleted. The first pass gate does not bite, the
prototype having been passed over in eight phases and
standing as no new corpus, though this is its first
promotion pass and the record says so rather than
letting the earlier passes' shallower acts carry the
point. No change to the contract is made.

The pass performs the restamp the contract binds it to.
The contract requires generated to be restamped with the
pass's own actor and the pass time on every concept the
pass creates or changes in meaning. The deprecation the
earlier cycles used performs that restamp inside its own
operation, which hid the obligation for eight phases.
Promotion carries the target's frontmatter byte for byte
and restamps nothing, so the pass runs stamp-generated
over each concept its promotions change, under the
process actor process:looseleaf-synthesis, inside the
pass before the queue is drawn.

The re-verification act stands as the earlier phases
shaped it and is addressed at this pass's size. The pass
closes with its report before the act opens, the queue
standing between them as D22's handoff. The act is the
human's own recorded act, stamp-verified by human:david
over the queued concepts, each stamp in its own command,
not a machine stamping a human actor and not the pass
verifying its own changes, D20's two prohibitions
addressed in terms and the reservation grounded in D9.
The census bounds the queue at the curated layer's 27
concepts. What the act verifies at any size is one
thing, each promoted claim's verbatim carry, its
identity, quote and sources standing unchanged against
its daily original, which the run's record exhibits
claim by claim for this act. The promotion list is
authored only as large as that verification can honestly
cover in the act's own sitting, and any candidate beyond
it stands blocked as not promoted in this pass rather
than waved through to enlarge the set.

The run's derivations are fixed here. The census is re-
derived over the run's fresh copy and must match this
entry's census claim for claim. The promotion list, each
candidate's identity, target and one line reason, with
the blocked list beside it, is printed before the first
promotion runs. Five derivations print with it, the
expected queue as the changed set with the holder of a
superseded claim argued and unable to arise here, no
identity supersession existing in the corpus, the
expected registry movement derived from the census as no
movement at all, promotions changing neither the
identity set nor the replacements map, the stampability
of every concept the run will stamp read from the
baseline's own finding lines, the final delta per code
with the duplication rules stated, and the disposition
that a lawful refusal the derivations did not predict
stands as a tool finding, the run's coverage reported as
it stands.

The two prose supersedes pointers stand as D35 records
them under D33, untouched by this phase, their claims
excluded on the command's own ground rather than on any
new ruling. The settled acceptance set stands as D32 as
corrected by D34 and bounded by D36 and D38 left it,
settled, to be reopened only by a finding with evidence
behind it.

## D40. Phase 11 checkpoint dispositions (2026-11-26)

The checkpoint reviews over this phase found the pass's
mechanical integrity complete and its judgment defective
in one place. The spec review found no MATERIAL and no
moderate finding, with three minors. The standards
review found no High and no Moderate, with three Low and
five Nits. The red team found one P2 and four P3. Every
derivation the run printed held under all three audits,
the check counts reproduced on a pristine copy under the
red team's own hand, the registry and the report read as
recorded, and every promoted claim's carry proved exact
as parsed values. What failed was placement judgment,
and it failed in the open, under the audit the phase
exists to face.

The P2 stands against three of the eight promotions. The
dusk.fm claims e7598e15, 75a4d811 and edc5837c, in the
short forms the dogfood record gives in full, were
placed in the Maidan connected apps strategy concept,
whose stated subject is Maidan's strategy and whose body
is Maidan's decisions, on reasons that bridged the gap
with the shared phrase connected apps. The claims are
about dusk.fm, and the covering home stood inside the
target set, the Facts concept's body carrying the
dusk.fm connected app goal in the survey claim's own
words. The placements were wrong under the target rule
this phase banked, and the error was the list author's.
The repair is a corrected run, executed on a fresh copy
with the three claims promoted into the Facts concept
under reasons naming the goal its body carries, the
first run preserved in the stage as the audit's evidence
and the corrected run standing as the phase's executed
pass. The remaining placements were audited claim by
claim and held, the poisoning ladder report in the
programme's own concept and the three flagship claims on
the six flagships concept's own text, the summit
direction the weakest of them and within the subject
through the link the concept's body itself draws.

Three P3 corrections ride with the repair. The blocked
list's blanket reason was false for the four verirun
claims, whose programme the greenfield flagships concept
already carries in completed form with the same tally
the claims report in intermediate form, and the
corrected list states their true reason, that promotion
would plant a stale state under a carried fact. The
Facts promotion's reason now states the rule that
separates it from the blocked operational claims, a
durable personal fact as against operational state, one
of the blocked family being outright superseded by a
later claim in the same log. And the census figure D39
banks is corrected here. The bundle carries 168 claim
openings, of which 32 carry no identity, not the 170 and
34 the design reviews' scan produced and the scope and
D39 inherited. The shipped tool is a third count and
sides with the mirror, its registry listing 136
identities and its baseline carrying 32 CLAIM_NO_ID
findings over the pristine prototype. No gate, list or
derivation is affected, every population the pass acts
on standing corroborated by the tool's own counts, and
D39's sentence stands corrected in this entry under the
register's convention.

The remaining findings are of record and instrument
precision, each dispositioned. The second write-registry
in the first run ran at the pass stamp rather than a
later one, a deviation from the scope's letter with no
evidentiary loss, the byte comparison being the stronger
examination, and the corrected run follows the letter,
its second registry at a later stamp with the generated
line alone moving. The report's queue section in the
first run omitted the printed queue's closing line, and
the corrected run pastes the queue whole. The dogfood
record's CLAIM_KIND sentence credited the runner with an
append order simulation it does not contain, and the
correction stands here, the kind check being the
operator's pre run analysis of the promoted kinds
against the baseline's own CLAIM_KIND lines, its outcome
confirmed independently by the exact final delta. The
transcript's census line mislabeled its count, 144 being
the distinct claim tuples across all extracted rows with
the 136 identified among them, and the instrument now
states what it counts. The runner's report leg was write
only, and the corrected run's runner reads the report
back and counts its sections. The standards Nits, a
broad sentence in D39 on source resolution where the
precise form is the per claim rule, and matters of the
record's own form, stand noted without repair. The
settled acceptance set stands as D32 as corrected by D34
and bounded by D36 and D38 left it, settled, to be
reopened only by a finding with evidence behind it, and
the changed set bound stands retired by the corrected
run, its coverage reported as it stands at 8 of 102, the
remainder naming the families a future pass that creates
concepts would weigh, which no charge in this phase
carried.

## D41. Phase 12 design dispositions (2026-11-26)

Phase 11's executed pass closed the coverage question the earlier phases had bounded, promoting 8 of 102 candidates and blocking 98, and the blocked list is this phase's evidence. Four of the blocked stand outside the phase's question, two on quotes that do not verify and two on the fourth gate, neither pair blocked for want of a covering subject. Ninety four were blocked for coverage. Four of those, the verirun claims, are already carried in completed form in the greenfield concept, as D40 corrected their reason. Ninety stand with no covering subject. The phase's charge, approved by Main on David's order, is to weigh whether growing the curated layer beyond the source memory's own organization, by a pass creating concepts for those ninety, is this product's act at all or the human's, with the question engaged in the scope rather than prejudged.

The scope's first draft claimed the contract answers that question, and its design reviews showed the claim false, spec fidelity finding no MATERIAL and no moderate with four minors, the red team finding six P2 and five P3 with one P1 weighed and not taken, and standards finding two Moderate, five Low and three Nits. The draft's certainty is withdrawn here in the open, as the folded scope withdrew it. The contract's text, stated exactly, is this. The list of what a pass may do grants no creation of curated or topic concepts. Its one creation adjacent bullet grants two proposal kinds, new topic concepts when a curated concept outgrows its grain and directive lifts when standing orders are found buried in prose, and neither kind is the no coverage case. The human gated list reserves creating a Directive concept by name and reserves deprecating a whole concept in unlimited terms, and it nowhere names creating a topic concept. The restamp sentence and the verification prohibition both speak of concepts a pass creates, and the verification sentence's created concepts cannot be the pass report alone, since they enter the re verification queue and the report, created after the queue is drawn, never does. The text contemplates created concepts and grants no creation for the case at hand. On the no coverage family the contract is silent.

The phase fills the gap with a policy, recorded as policy and not as the contract's answer. The policy is to propose and not create. Its grounds are prudential. Proposing is reversible and creating is not, and a pass that could create what it could never retire, concept deprecation standing human gated, would grow the bundle's subjects in one direction only. The bundle is a person's memory in files they own, and its organization is part of what they own, so a taxonomy imposed on resemblance is the placement error Phase 11's audit corrected, at taxonomy scale. And the stakes on this corpus are small, the dispositions below showing the durable unhoused material to be nine claims in three families, so the gate costs little. The phase prejudges no disposal. Its reading of the gap and its recommendation on amendment are its own, offered for the gate to weigh.

The census stands as D40 corrected the bundle's figures, 168 claim openings of which 32 carry no identity and 136 carry one, all in the daily layer. The ninety no coverage candidates group by the subject they report into fifteen families. Fleet Runtime audit programme, counters and per repo closures, 17. Gate Truth bench closures and findings, 15. Placekit audit rounds, 13. Agent setup, its docs, its lanes and the access facts its doctrine codified, 13. Maidan repo status, 9. Fleet Operations status and corrections, 6. Spectacle line, 4. Retrospective line, 3. Telorama milestones, 2. The templates and skills research project, 2. Workspace and records operations, 2. Rekick A, 1. Canaryfield, 1. Recognitio, 1. A Peira design resource pointer, 1. The families sum to the ninety.

The dispositions stand at claim grain, the grain Phase 11's audit established, a blanket reason across a family being the defect D40 corrected. Proposals for a topic concept, two. The templates and skills research project, claims 05ac4c1c26a93331e76cfba1d883f1da and 04d8fb54dc6dca91dc67b3d54463c662, a commission and its completion, on the narrow ground that the project stands unhoused and completed, its two claims being event reports, so a concept created on them would carry the fact of the work and its summary rather than the taxonomy and data model the summary names, a memorial character the proposal states plainly. And the Fleet Runtime programme's terminal states, claims ed52f87bfebb342a82d553afae03767b, 2214ea34ce5d02aa09da1aa4a59a942e, 69a6d10e390bba4f6de830ca114aa638 and 48b983d80bd635c283a868301aaaca6f, the completions of deadbolt, dibs, mayfly and switchyard at 50 of 50, which nothing supersedes and which stand unhoused, the verirun completion they resemble having had an owning concept in the greenfield concept and this programme having none, the family's other thirteen claims expressly excluded as serial. A proposal for a directive lift, one, carrying claims 6401b9e3660685d2a4ef245bd539b287, b01a14263f94a8c8edf37fa79c553cb2 and 667aeaed771ec763b3ae8d3e90efb573, the token bridge rejection, the deploy key rollout and the inverted token rule, its rationale formalization rather than rescue, two of the three rules already standing carried in the decisions and state concept's prose and the lift proposing what the bundle nowhere has, a Directive concept in a bundle with no directives layer.

No proposal, already carried, one family. Telorama's two claims, 6c6899e8aa8d4d06566887c4b0842b19 and 4401aa2fe8b2746f76ee0cd2b6139a34, report the M5 closure and its follow up fix, and both stand carried in substance and in detail in the laggard bench seat concept's body, which records the milestone's five slices, the follow up's test count and its main hash. The scope's first draft proposed a concept here on the premise that the layer merely names the programme, and the premise was false on a body the draft had not read. The disposition is the verirun disposition, no new home over a carried fact, the reason stated truly and the false premise owned here rather than dropped. No proposal, serial status, seven families, the Fleet Runtime remainder of 13, the Gate Truth bench's 15, Placekit's 13, Maidan repo status's 9, Fleet Operations' 6, Spectacle's 4 and Retrospective's 3, their claims superseding each other inside single logs or standing overtaken by the next window. No proposal, the agent setup remainder of 10, the two doc deliveries, the review handoff and the five lane launches and updates serial, the GitHub App access fact a1522510f811614205ea7497cca383a4 standing as an antecedent the doctrine claims codified, and the SSH pool claim b75c571d9f40776e98474b8f276c4426 superseded inside its own log by the deploy key claim the lift carries. No proposal, singles and operations, five families, Rekick A, Canaryfield and Recognitio one closure each, the Peira design pointer a single resource named in passing, and workspace and records operations an incident and a prune. The accounting closes, proposals touching 9 claims in 3 families and twelve families receiving no proposal, every one of the ninety disposed by identity or by a family whose membership the census fixes.

Proposals land in the pass report, the home the contract names for them. Within the report they ride in the blocked section, as the dispositions of the run's own blocked entries, the writer's flags section having been the draft's choice by elimination until the red team read the writer's own doc comment against it, flags carrying shape and health findings the run raised, which a creation proposal is not. The blocked section's semantics are promotions the run blocked and why, and a proposal is exactly a blocked family's disposition, the entry naming the claim, its no coverage reason, and the concept or directive proposed for it. The bundle log alternative was weighed and set aside, the contract naming the report as the proposals' home and the report being the unit the checkpoint audits. For the blocked section to describe the run honestly, the run does its own blocking, and Slice 2 is built that way.

The run's derivation protocol stands as the folded scope fixed it. The census is re derived over the run's fresh copy by the Phase 11 procedure and must match this entry's census claim for claim or the run ends as a finding. The proposal list, each proposal's family, claims by identity, proposed concept with its stated subject or proposed directive with its text, and reason, is printed into the transcript before the first act, with five numbered derivations, the baseline standing at 58 files, 137 errors and 40 warnings, the created registry carrying 136 current lines and no withheld line, the queue over the run's changed set empty with the shipped command printing its zero line at exit 0, the final delta standing at 61 files, 135 errors and 40 warnings with the movement exactly the registry, the report and the synthesis index created and the two layout findings resolving, and the finished report read back and compared entry by entry against the printed list, its blocked section carrying 98 entries each the run's own act, the four gate outcomes restated on the same evidence among them, and the final check's closing line cited in the report as the contract requires. There is no re verification act, there being no changed set to verify, and the record states that plainly rather than performing an empty one.

On amendment, the phase's recommendation is to let the proposal course stand and not amend the contract on this corpus. The gap is young, one corpus has presented it, and its stakes here are nine claims in three families, each of which the proposal course carries to the gate in disposable form. An amendment admitting creation as a pass act under conditions may earn its case on a corpus where durable unhoused material accumulates faster than a gate can dispose of proposals, and that case, if it comes, arrives as its own proposal to the gate that owns contract changes, with its evidence behind it.

The human gates stand engaged one by one. Directive creation is not taken, the lift being a proposal for the gate to dispose of, not an act. Concept deprecation and file deletion are not taken, and no proposal asks for either. The first pass gate does not bite, the corpus having been passed over in eleven phases, though this is its first proposals pass. Superseding a claim that records a human ruling is not taken, the phase superseding nothing. Naming a relationship is not taken. A contract change is not taken, the amendment question standing as a recommendation to its gate. The entity gap stands where D39 left it, a standing finding for the human gate that owns contract changes, and this phase neither repairs it nor routes around it. The two prose supersedes pointers stand as corpus findings under D33, and the phase owes them no slice. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it, reopened by nothing in this phase. The SKILL.md promotion phrase stands at its human gate and publication stands uncharged, both reserved and outside this phase's scope.

## D42. Phase 12 checkpoint dispositions (2026-11-26)

The checkpoint reviews over Phase 12 stand complete. Spec fidelity found no MATERIAL and no moderate, with two minors. Standards found no High and no Moderate, with two Low and one Nit. The red team found no P1, one P2 and two P3. The mechanical integrity of the phase held under independent reproduction, the red team re running the shipped binary over a pristine copy and over the post run bundle and finding the counts and the finding line diff exact, auditing the report's blocked set at 98 of 98 against a census it re derived itself, and diffing the post run bundle exhaustively to find exactly the registry, the report and the synthesis index added and nothing else, and the spec review re running the proposal comparison mechanically against the report file and finding it clean. The findings below are the phase's residue, and the first of them is the phase's real defect.

The red team's P2 is a claim identity error in the Fleet Runtime proposal, banked in the scope and in D41 and faithfully executed by the run. The claim D41 names for the deadbolt completion, ed52f87bfebb342a82d553afae03767b, is in its own text a counters snapshot of the whole programme, deadbolt complete at 50 of 50 standing among six intermediate states, dibs at 49 of 50 among them, a state another member of the same proposal supersedes. As a unit it is serial status of exactly the kind the disposition excludes. The true deadbolt completion claim is 6b5b147592c1acb022fbaadc9f47f69c, recording the programme closed and complete at 50 of 50, the first of the seven repos to finish, and in the executed report it carries the plain no coverage entry with no proposal. The error's origin is the disposition author's own, a gloss inherited from the census listing, which named the snapshot for its first line, carried into the scope and D41 without the claim's full text being re read against the terminal test the other three members passed. The correction stands here in the register's own discipline, a later entry naming the swap rather than any landed text rewritten. The claim ed52f87bfebb342a82d553afae03767b moves to the Fleet Runtime family's excluded serial remainder, which stands at thirteen with it counted in place of the claim that leaves it, and the claim 6b5b147592c1acb022fbaadc9f47f69c enters the Fleet Runtime proposal as the deadbolt completion, the proposal carrying four claims as before and the phase's proposals touching nine claims in three families as before. The executed report stands as the run's faithful execution of D41 as banked, and any disposal of the Fleet Runtime proposal by the human gate proceeds on the corrected identity set this entry records, not on the report's uncorrected line. No gate has disposed, nothing was created or promoted on the error, and the correction lands before any disposal could rely on it.

The red team's two P3 stand dispositioned as one residue class, the report's entries carrying less than D41 banks. The Telorama pair's blocked entries carry the plain no coverage reason and not the carried state disclosure D41 makes central to their disposition, where the verirun four's entries in the same section carry theirs in full, and the agent setup remainder pair named in D41, the antecedent a1522510f811614205ea7497cca383a4 and the superseded b75c571d9f40776e98474b8f276c4426, likewise carry the plain reason without their sub reasons. Each entry's stated reason is literally true under the stated subject test, no proposal was made or withheld on any of them, and D41 carries the full dispositions for the gate. The asymmetry stands recorded as a residue, charged to any later proposals pass, whose blocked entries are to carry each family's banked sub reason where one exists. Standards' first Low and the red team's third P3 are one point between them, the phrase compared entry by entry in D41 and the dogfood record overstating the runner's read back, which binds the section counts and, per proposal claim, the entry's identity, its proposal marker and its proposed path, and does not compare the other entries' full text against a printed list. The bound stands corrected here, and the full text comparison the phrase promised was performed by the spec checkpoint review mechanically against the report file, which found the three printed proposal texts standing verbatim in their entries and the blocked set exact, so the evidence the phrase claimed exists, supplied by the review rather than the runner.

The remaining findings are coordinates and citations. Standards' second Low is repaired by banking the first attempt's transcript hash here, df414955b8a5e148cd9cd02995fb632e436b2c923ca8bf8d7d851cd1bc6f73ee, beside the corrected run's ee646d4402b4b6deeb526d1b4d206e3de3f42d904fff30174168bab136ba7b78, both transcripts and both bundles standing preserved in the stage. Standards' Nit is noted for precision, the run's re derivation covering extraction and the population arithmetic, with the quote verification half inherited from the banked census as the Phase 11 procedure D41 pins provides. Spec fidelity's first minor is repaired in the D38 pattern, the prose pointers' standing being as D35 records it under D33, the citation D41 dropped supplied here with the standing itself unchanged. Its second minor completes derivation five's enumeration, the report's queue section carrying the zero line being the queue the sequence ran and the contract's standing shape for a pass report, executed and disclosed in the record, and the enumeration stands corrected to include it.

The phase's bound stands as executed and corrected. The creation question stands recorded as a gap the contract does not answer, the phase's policy stands recorded as policy, and three proposals over nine claims, with the deadbolt identity as this entry corrects it, stand before the human gate in the executed report at synthesis/2026-11-26-210000.md in the dogfood stage, their disposal the gate's and no act of this phase's. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it, reopened by nothing in this phase, and the two reserved items stand untouched.

## D43. Phase 13 design dispositions, OSI support in the reader form (2026-11-29)

David's ruling of 2026-11-29 charged the OKF repos with building support for Apache Ossie and the OSI specification, not only researching it, on his framing that the repos should support the biggest and most popular specifications and frameworks in their domains. For this repo the charge named three candidate forms, an OSI profile for bundles, an export of bundle concepts in OSI shape, or a reader that takes OSI models in, and required the specification read at the primary source first, an interop run against a real OSI artifact as the proof, and the form chosen named with its reasons. The scope was drafted from the specification read firsthand in the apache/ossie repository at its main head 4d70c2a1, from this programme's records and from the shipped code. Its design reviews found, spec fidelity one MATERIAL with three moderate and four minor, the red team three P1, eight P2 and five P3 with a verdict of do not approve as drafted, and standards two Moderate, four Low and two Nits. The folded scope stands approved by Main as folded on 2026-11-29, and this entry banks its decisions before any code.

The specification facts the decisions rest on are these. The released version is 0.1.1 of 2025-12-11, whose documents wrap their models in a semantic_model array at the root and whose model schema carries no version field, so a released-shape document is known by its shape and not by a declaration. The specification on main is 0.3.0.dev0, unreleased and mutable by its own warning, its documents flat with one model at the root. An earlier development label, 0.2.0.dev0, was folded into the current draft without ever being released, its documents flat with the earlier extension form. The extension area is named custom_extensions with each entry's data a JSON-encoded string in the released shape and under the earlier development label, and nonportable_extensions with each entry's data an object in the current shape, the change history recording both moves as breaking and recording that consumers must preserve extension data they do not understand. Expression objects are dialect lists alone in the released shape and carry a primary sql form beside optional dialect variants in the current shape. The ai_context field stands at model, dataset, relationship, field and metric level as instructions, synonyms and examples for AI tools. The specification defines no provenance or verification fields of its own, and its name resolution changed between the development labels.

The mapping is decided as follows. An OSI profile for bundles is refused, because a bundle is not a semantic model and holds no datasets over physical sources, no fields and no metric expressions, and because OSI defines no bundle format, so a profile would be this product's private format wearing OSI's name rather than OSI support. An export of bundle concepts in OSI shape is refused on fabrication, a dataset requiring a source and a field and a metric each requiring an expression that a curated concept, being prose knowledge with claim anchors, does not have, and the suggested provenance home does not hold either, ai_context being defined as instructions, synonyms and examples, while the extension area carries the specification's own rule that behaviour defined only through extensions is non-portable and must not be presented as portable Ossie behaviour. The reader is adopted. A semantic model is knowledge of the kind agent memory exists to hold, what the data means, which datasets and metrics exist, what they are called in the business's own words and what instructions the data team wrote for AI tools about them, and an importer landing a model in the bundle as a curated concept, faithfully rendered and carrying its provenance in the bundle's own forms, puts the model under the bundle's standing discipline from that moment. The grain is one concept per model, the document being the unit of authorship, of versioning, of the import's atomicity and of the byte comparison the no-op rule rests on, with the cost recorded that a very large model makes a very large concept the upkeep treats as one lump, matching how the document itself versions. The layer is the curated layer over the topics layer, the model's facts being standing facts of the curated kind and its upkeep, restamping on meaning change and entering the re-verification queue, being the curated layer's discipline. The auditor's grading of OSI documents and the engine's scheduling of their upkeep stand outside this repo, and the import reimplements neither.

The carriage rules are decided as follows, and Slice 2 implements them as decided here. The reader is a bounded YAML reader for the OSI document grammar, carrying block mappings, block sequences, flow sequences of scalars, empty flow collections, plain scalars with their continuations folded, single and double quoted scalars, block scalars in literal and folded form with plain or strip chomping, and comments, and refusing with a named error the constructs outside that set, anchors and aliases, tags, non-empty flow mappings, multi-document streams, keep chomping and duplicate mapping keys among them. JSON documents stand outside this slice as a named follow-on. Dispatch is by shape first, a root semantic_model key placing the document under the released shape's rules with its extension area in the string form, a flat document declaring its version, the current shape read under 0.3.0.dev0 with its extension area in the object form, and 0.2.0.dev0 accepted in its own flat shape with the string extension form and recorded under the version it declares, acceptance standing more faithful than a refusal whose implied remedy, editing the version line, would relabel a model under a later label's different name resolution that this importer never parses and so cannot migrate. Any other version, and a flat document declaring the released version against its wrapped shape, are refused by name. Validation is structural carriage, a model name, a non-empty datasets array, each dataset carrying a name and a source with dataset names unique, each field and metric carrying a name and an expression valid under its version's rule, field names unique within a dataset and sharing no name with a dataset-scoped metric of that dataset, keys naming fields the dataset declares, each relationship carrying its name, its datasets and its column arrays, model names unique within a wrapped document, and every name free of the seven separator characters, with expression text carried verbatim and never parsed or evaluated. Every model in a document is parsed, validated and occupancy-checked before the first write, and a failure anywhere refuses the document whole with nothing written.

Occupancy is decided before any write, in the pattern of the promotion and stamp refusals. The derived path is the curated layer and the model name lowered and collapsed by the scope's stated rule, a derivation landing on a reserved name or on no name refused by name, and two models in one document deriving one path refusing the document whole. Nothing standing at the path, the import writes. A standing import of the same model whose stored copy is byte-identical to the document handed in is reported already imported and writes nothing at any stated time, the no-op resting on byte comparison of documents and never on the rendering's stamp. A standing import of the same model whose stored copy differs is a changed re-import under the preservation rules. Anything else at the path, a human-authored concept, an import of a different model, or an import of the same model from a different stored copy, is refused by name, the import overwriting nothing its marker does not match.

Provenance stands in the stored copy. The import stores the document's bytes verbatim beside the concept at the derived path with the document's form appended as a second extension, and the concept's sources name that stored path, the bundle walker collecting only Markdown files, as bundle.rs shows, so the copy moves no file count and no check, while the source resolution test, a filesystem test, resolves it. The origin as handed to the command is recorded as data in an extension key and never as a source. The concept's frontmatter carries the layer's expected type, the model name as title, the model's description where the document gives one and otherwise a derived description stating the model name and that the concept is an OSI import under the document's governing version, the sources naming the stored copy, the generated stamp of the import act under the tool's own actor at the stated time, and three extension keys in the checker's prefixed form, x-looseleaf-osi-version, x-looseleaf-osi-model and x-looseleaf-osi-source. Preservation governs the changed re-import under the profile's rule that unknown keys are preserved untouched by every looseleaf writer. Unknown frontmatter keys carry over. The verified stamp and any stale_after do not carry over, verification attesting content that has changed, and the command's output reports both drops. A standing superseded_by refuses the re-import, the import reversing no deprecation. A standing body differing from the rendering of the stored copy refuses it too, a human having edited the concept since its import, the refusal directing reconciliation by hand.

Neutralization governs every document-derived string, a curated body being grammar-bearing in this codebase and an OSI document being untrusted input. A string carrying line breaks renders blockquoted in full, each line prefixed as a quotation, so no document line ever stands at the start of a body line where the claim grammar, the superseded-section grammar or a heading could take hold of it. A single-line string renders inline inside the renderer's own authored structure, and document names render inside authored list lines in backticks. Extension data renders verbatim, the exact source span of the data value inside a fenced block for the object form and the string as written for the string form, never re-typed. Planted hostile documents pin the rule in the tests, an instructions string carrying a claim block, a forged superseded claims section and a reused claim identity among them.

The human gates stand engaged one by one. Directive creation is not taken, the import creating no directive. Concept deprecation and file deletion are not taken, and a changed re-import of a deprecated concept is refused rather than reversing its deprecation. Superseding a claim that records a human ruling is not taken, the import authoring no claims. Naming a relationship is not taken. A contract change is not taken. The first pass gate is engaged and answered on its ground, the gate governing a synthesis pass ranging over a corpus while the import is a tool act a human invokes over one document they hand it, in the family of the registry and index writers, its product landing under the refusal discipline those writers keep. The entity gap stands where D39 left it, a standing finding for the human gate that owns contract changes, and this phase neither repairs it nor routes around it. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it, settled, reopened only by a finding with evidence behind it. The SKILL.md promotion phrase stands at its human gate and publication stands uncharged, both reserved and outside this phase's scope.

## D44. Phase 13 checkpoint dispositions, the OSI importer reviewed and repaired (2026-11-29)

Phase 13 stands closed. The importer landed as PR 68 at 0186e429, the interop proof passed on that head against the three real artifacts of the pinned apache/ossie clone, and the three checkpoint reviews then ran over the landed state. The spec fidelity axis found no MATERIAL deviation, one moderate and six minor. The standards axis found no High, one Moderate, three Low and two Nits, and no tautological tests anywhere in the new set. The red team found no P1, four P2 and six P3, and recorded that the design's load-bearing claims held under direct attack, occupancy, neutralization, the frontmatter escape, preservation and pre-write atomicity among them. Every finding is dispositioned below. The repairs landed as PR 69 at c8b1d7df, branch head b41b2235, and the interop proof re-ran on that landed head with all 22 derivations passing, so the stricter validation the repairs brought still carries every real artifact whole.

Two findings correct this register itself, and the corrections stand here rather than in any edit to D43. D43's validation list omitted two checks the specification requires, relationship column membership and the parity of the two column arrays, and the importer as first built was faithful to the list and so diverged from the spec. The list stands corrected. Relationship columns name declared fields of their endpoint datasets under the current shape, and the two arrays carry the same number of columns under every shape. D43's carriage also applied the rule that keys name declared fields to all three shapes, where the specification's own name resolution makes it the current shape's rule only. Under the released and earlier flat shapes, keys and relationship columns name source columns, which the importer does not carry and so cannot check, and no membership check runs for them there. The released text's own worked example, keys naming columns over an empty fields list, imports under the corrected rule. Name resolution under the current shape is case-insensitive, as its text states, and every validation comparison under that shape now resolves without case through one helper, where the first build compared exactly and so refused spec-valid documents and accepted spec-invalid ones in both directions.

The remaining repairs, each pinned by a test that can fail. The dataset source passes the separator check at carriage, closing the one document-derived body string that reached the rendering unchecked. An sql value that is empty text is no form, so it refuses alone under the current shape and never renders beside a dialect. A standing superseded_by refuses the re-import ahead of the byte-equality no-op as well as on the changed path, so D43's sentence governs both. Writes run in two phases, every stored copy before any concept, and the no-op path verifies the standing body against the stored copy's rendering before it certifies an import as already standing, so the residue of an interrupted write refuses loudly instead of certifying. A mid-write failure can still leave staged copies behind, and that residue is the recorded limit of the repair, loud by name at the next import rather than silent. The reader's escaped break in double-quoted scalars, its folded breaks around more-indented lines, and a plain scalar's key-shaped continuation line are fixed, the last as a named refusal. Verbatim spans no longer swallow comment lines standing after a value. The separator set stands shared between the importer and the re-verification queue from one constant, and the slice's three small duplications are folded away.

The standings, recorded rather than repaired, each with its reason. A non-empty sql key in a released or earlier document is carried and rendered though those shapes' expressions are dialects alone, a faithful transcription leniency the carriage keeps. The blockquote screen quotes some single-line strings the scope's letter renders inline, in the safe direction. Extension fences stand blockquoted and multi-line string-form data renders fenced, the faithful resolution of the verbatim and neutralization claims on the same bytes. The stamp validity and empty origin guards stand as house-consistent strictness beyond the letter. A CRLF document's rendered extension span is LF-normalized while its stored copy stands byte-exact, the verbatim promise that carries weight. A lone document-start marker and a UTF-8 byte order mark refuse rather than misread, and neither construct appears in the project's own artifacts. The stored copy's path reads the scope's phrase as replacing the concept extension, on the brief's pinned example. The queue's pre-existing unescaped printing in the promote path stands outside this phase, untouched.

The phase's charges stand discharged. The form chosen stands as D43 recorded it, the reader, one concept per model in the curated layer, proven against real artifacts of the genuine upstream at its pinned head and not against fixtures written to pass. The coverage flags stand as the scope recorded them, adjacent semantic formats named as the converter projects' surface and no completeness claimed. The entity gap stands where D39 left it. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it. The SKILL.md promotion phrase stands at its human gate and publication stands uncharged, both reserved.

## D45. Phase 14 design dispositions, Neo4j Ontology Graph Specification support in the reader form (2026-11-29)

David named the Neo4j Ontology Graph Specification personally, and Main charged this seat with assessing the reader fit on the OSI importer's pattern and scoping it as the next phase. The assessment and scope stand at PHASE-14-SCOPE.md in the programme records, folded after the three design reviews and approved by Main on the folded text. The specification is Neo4j's, announced 2026-11-05, documented at neo4j.com/docs/ontology-graph-spec and housed in github.com/neo4j/ontology-graph-spec under Apache 2.0. The seat's clone stands verified at head d3b4ec6de7d570139e3ba3aef5d64990155440e4 in the evidence home at ~/workspace/looseleaf-pass/ogs-repo, with both published schemas fetched beside it.

The facts the phase builds on. A model is a single document in YAML or JSON, the two syntaxes carrying the same model. The root object admits exactly eight properties, schema, version, id, name, description, nodes, relationships and extensions, with schema, version and id required. The schema member declares the specification version by its versioned address. The version member is the author's own revision. Nodes and relationships are maps keyed by author-chosen identifiers. A node requires nothing, a property requires nothing, a relationship requires its type and both ends, and a constraint requires its type, one of EXISTS, KEY, PROPERTY_TYPE and UNIQUE, and the properties it covers. Property types stand in a closed set of 39 tokens. Extensions stand at every level, their defined members being indexes and display at the node level, indexes at the relationship level, and data source tables and mappings at the model level, with a custom member of arbitrary user data admitted in every envelope and on several objects directly. The specification defines no provenance fields at the model or element level and no namespace, and no single instructions field, its agent-facing meaning standing in description, aliases and reference. Published versions are 1.0.0 and 1.1.0. The seat diffed the two published schemas and found them structurally identical apart from the identifier line, against the versioning page's statement that 1.1.0 adds the property aliases member, which stands in both. The schemas govern, the discrepancy stands recorded in the scope, and one validation set carries both versions on that evidence. The complete real example stands in the specification's own repository as a 307-line JSON document declaring 1.1.0, and the movies model of the Getting started guide stands in the clone in both syntaxes declaring 1.0.0.

The form chosen is the reader, as D43 chose it for OSI, and the refused forms refuse on the same grounds. A profile invents a bundle form the specification does not define. An export fabricates the node types, property types, cardinalities and meaning fields a bundle concept does not carry. The reader lands one curated concept per model under the grain and layer D43 settled, with the stored verbatim copy standing as the concept's resolvable source. The command is import-ogs beside import-osi, in the same CLI shape and output discipline, its markers x-looseleaf-ogs-schema, x-looseleaf-ogs-model and x-looseleaf-ogs-source in the OSI family's shape, the stored copy named by the concept's sources entry. Path, title and marker identity derive from the model's id, the one identifier every document carries, the title being the model's name when the document gives one and its id when it does not, and the description being the model's own or a derived fill naming it as an imported ontology under its declared schema.

The carriage decisions that differ from the OSI shape stand as follows. A strict JSON reader is built, producing the same node tree the YAML reader produces with exact source spans, because JSON is half this format and its complete artifact is a JSON document. Syntax is determined by the document's first non-whitespace character, an opening brace reading as JSON and anything else as YAML, with no fallback between readers, a determined reader's refusal being final, and the same rule re-reading stored copies. The JSON reader refuses trailing content after the root value, compares object keys after decoding, and refuses past a maximum nesting depth of 128 levels. A non-string scalar in a string position refuses by name, a null in a nullable member counts as the member not standing, and exact source tokens are carried only where the format types the value as other than text. Occupancy keys on the stored copy, so the same model arriving in the other syntax refuses as an import from a different stored copy and no copy is ever stranded or deleted. Shorthand and expanded forms render as they stand, expansion being the SDK's decode step and not this importer's.

The validation set is the importer's own, fixed in the folded scope. Closedness stands at every level the schema closes, an unknown member refusing by name. All six reference rules of the format's rules page stand in the set, covering relationship ends, both constraint kinds, both index kinds and relationship mapping keys, and the rules page's remaining validity rules stand in it as well, the single-property coverage of EXISTS and PROPERTY_TYPE constraints, the pattern and value list exclusivity, the cardinality count rules, the no-repeat lists and the five length caps. The data source shapes carry their schema-required members, and their reference discipline stands kind by kind in the scope, with foreign key reference columns carried unchecked on the genuine example's own evidence. The importer does not run the JSON Schema itself and makes no conformance claim. Defined extension members render structurally and the custom member renders verbatim by its exact source span under the blockquoted fence discipline, and every other standing discipline of the OSI importer, the occupancy ladder, the two-phase write, the divergent-state check, preservation and the refusal register, carries without restatement.

The human gates stand engaged one by one in the folded scope on D43's ground, none taken. The entity gap stands where D39 left it. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it. The SKILL.md promotion phrase stands at its human gate and publication stands uncharged, both reserved.

## D46. Phase 14 checkpoint dispositions, the ontology importer reviewed and repaired (2026-11-30)

Phase 14 closes with this entry. The ontology importer landed as PR 72 at main 80601e8b and its checkpoint repair as PR 73 at main 32cf4030. The interop proof passed on both heads, 65 of 65 derivations across the complete JSON example declaring 1.1.0 and the movies model in its YAML and JSON forms declaring 1.0.0, each leg in its own fresh copy of the prototype bundle, and the record stands at PHASE-14-DOGFOOD.md in the phase papers.

The hosted gate on the first staging failed two tests in the new target, and both repairs stand in the landed code. The preservation function read the wrong element of the pair the frontmatter span returns, scanning the concept body where the OSI module reads the frontmatter itself, so a changed re-import dropped unknown keys in silence. It now stands on the OSI discipline whole, span element, marker handling and wanted set alike. The second failure was the test side of the line. An index fixture omitted the labels a node index requires, so the required member refusal fired before the reference rule the case meant to pin, and the seat repaired the fixture rather than the implementation. The checkpoint's specification review upheld that judgment with one nuance this entry banks. The folded scope fixes a validation set and not a universal refusal sequence, and the ordering the judgment rests on is the carried architecture's, extraction refusing a malformed construct as it reads it and the cross checks running over the extracted model, not a sequence the scope dictated line by line. The full local run the repair discipline added caught the same fixture defect in the table's two neighbouring index cases before the restaging, and all three fixtures now carry their labels.

The red team found one P1 and proved its whole chain live. Three fields reached the concept body inside backticks with no separator check anywhere on their path, a property's restricted value list entries, a constraint's name and an index's name, and a forged claim block planted through a document superseded a genuine claim in a clean bundle's registry while the checker reported the bundle clean. All three carriers now pass the separator check at extraction, each pinned by a refusal test. Its P2 stood in the shared YAML reader, which recursed with no depth bound where the JSON reader refuses past 128 levels, and a hostile document at depth 2000 killed the importer through memory exhaustion. The shared reader now carries the same 128 level bound, which lands for both importers, pinned in both test files. Its remaining P3s are repaired with the specification findings below, the stored copy's determined syntax now checked against the extension it stands under in the divergent state path, refusing loudly where body equality alone once certified a swapped copy.

The specification review found two moderates, both repaired. The FULLTEXT index options definition named four members the format does not define and refused four it does, a transcription error in the names alone, and the definition now carries the schema's own eventually consistent member names with a carriage test using them. The null discipline had been generalized past the folded scope's sentence, a null reading as the member not standing at every optional member, and it now stands confined to the members the schema types as nullable, decided at each call site, with refusal cases pinning the boundary. Its two minors are repaired in the same pass, the constraint and index names gaining the separator check the P1 repair shares, and the dimension and cardinality counts rendering as their exact source tokens as the folded scope fixes. Two judgments the builder had stated stand upheld and are banked here. A foreign key's own columns stand carried unchecked as an explicit widening of D45's sentence, on the same genuine example evidence that freed its reference columns, the format's own complete example naming a key column its table never declares. And the refusal of an options object on a RANGE, TEXT or LOOKUP index stands as the faithful reading of the schema's options definition, a oneOf of exactly three closed branches with no branch for those types.

The standards review approved with no High and no Moderate. Its three Lows are repaired, the sources entry read in both its forms as the OSI module reads it, the two property reference validators merged into one helper serving both levels, and the options extractor's fallback branch standing as a loud refusal under a stated invariant where a silent pass once stood. Its nits are disposed in the same pass, the relationship extensions gaining their named struct and the relationship end refusal cases refiling under their own test name, with one cosmetic nit standing as recorded, two match arms stating one refusal, no behaviour at stake. One item stands recorded rather than repaired. The shared YAML reader reads the literal null and tilde tokens as text, its only null being the empty value, the subset discipline Phase 13 settled, and widening that subset is a reader change beyond this phase. The repair lane itself died in a runtime restart with its work banked on disk and no report, and the seat recovered the slice by auditing the banked tree firsthand rather than reseating it, the standing lane survival discipline.

The human gates stand as D45 left them, none taken. The entity gap stands where D39 left it. The settled acceptance set stands as D32 as corrected by D34 and bounded by D36 and D38 left it. The SKILL.md promotion phrase stands at its human gate and publication stands uncharged, both reserved.


## D47. The lockfile provenance mechanism, the concept naming its fetch lockfile (2026-11-30)

The slice charged by Main on the G4 record's own naming of it landed the third provenance reading. Both import commands take an optional --lockfile flag, the core entry points taking the lockfile as optional bytes, and an import handed a lockfile stores its bytes verbatim at the concept path with its extension replaced by .lock.json, names it in the concept's sources with a second entry carrying the id lockfile and the title Fetch lockfile recorded as provenance, and records it in one more managed marker, x-looseleaf-osi-lockfile or x-looseleaf-ogs-lockfile, carrying the stored path. The marker carries the path and never a checksum, on the ground the scope argued and Main approved. The family's integrity discipline is byte comparison on every path, the codebase holds no hash primitive, and its dependency count stands at zero by design. Occupancy extends to the lockfile on the stored copy's ladder, a missing standing lockfile refusing as divergent state, an unexplained standing file refusing as an orphan on the fresh and standing paths alike, a re-import without the flag preserving the standing lockfile and its naming whole, a changed re-import replacing the bytes in the same write pass, both stored files landing before the concept on every writing path, and deprecation refusing above all of it. Every invocation without the flag behaves byte for byte as before, and the lockfile's contents are never parsed, validated or rendered.

One tension inside the approved scope is recorded with its ruling, as the spec fidelity review required. The scope's discipline sentence makes a handed-in lockfile differing from the standing file a provenance-only change, answered with the re-imported outcome, no drops, and the standing verified and stale_after carried through the rewrite. Its proof sentence asks a hand-altered standing file to refuse loudly on the no-op path. Under the scope's own no-hash decision the two are observationally identical when bytes are handed in, since nothing distinguishes a fetch's legitimately updated lockfile from a standing file altered by hand, and refusing on every difference would annul the provenance-only decision and make legitimate lockfile updates impossible. The ruling follows the discipline sentence. Differing handed-in bytes re-import with no drops and the handed-in bytes stand again, so altered bytes are never certified as already imported, and the proof sentence's wording stands corrected from refuses to is not certified. The protection's boundary is stated as plainly. With no lockfile handed in, standing bytes are not compared, there being nothing to compare against, so a hand alteration is detected only at the next hand-in. The dogfood exercised the mechanism with the genuine CLI-produced contract-baseline ohi.lock.json from the verified ohi clone beside the SCOTT import, the stored bytes identical, the check delta exactly one file, and the no-flag re-import preserving the provenance whole, its record standing in the programme papers.

The checkpoint reviews ran over the staged diff. Spec fidelity approved with no material or moderate finding, ruling the tension disposition sound and naming the records this entry carries. Standards approved with two cosmetic nits, of which the stale doc line on the OGS write plan was repaired and the CLI arms' duplicated read block stands as the arms' pre-existing pattern. The red team returned one P2 and one P3, both about how standing lockfile state was read rather than how it is written, and both are repaired in the slice as landed. Standing is now decided by reading, the planning pass taking metadata and the file's bytes so a directory or other non-regular occupant at the lockfile path refuses by name as not a readable file instead of being certified on the no-flag paths or hanging a handed-in import on a FIFO, and the concept's sources entry naming the lockfile is verified wherever the marker stands, a stripped entry refusing as altered naming rather than passing silently. One observation is recorded without repair. A hand-forged verified stamp survives a provenance-only rewrite, which no tool anywhere in the product authenticates, stamps standing as contract-level assertions since D20, and the preservation answers the scope's own reasoning. The full suite stands at 260 tests green on the repaired tree, and the seat re-proved the directory refusal live on the dogfood stage before this entry was written.

## D48. Phase 15 closes with the Ossie ontology reader inside import-osi, the YAML null token widening, and the proposals refresh pass, its checkpoint dispositions recorded here

Phase 15 ran its three slices in the order the folded scope named. Slice 1 built the ontology reader inside import-osi as a second family dispatched on the root member and never on the version string, with the mapping family and the two mixed roots refused as their own cases, acceptance of exactly the current dev label and the hub label in the current member shape, a form marker written on every import and governing occupancy, the reference rules the scope enumerated, and the rendering in the family shape with embedded mappings counted and never expanded. Its interop proof imported the genuine prov-o ontology fetched from the ohi hub against its own publication record, the artifact checksum matching the value the publication declares and the copy the G4 evidence home already held, with a lockfile the seat constructed from that publication under the published lock contract and stated as constructed in the dogfood record, and the dcat ontology followed as the second leg. Slice 2 widened the shared YAML reader so the plain tokens null and the tilde read as the null an empty value carries, after a regression pass over every standing fixture and genuine artifact found no dependence on the old reading anywhere. Slice 3 ran the proposals refresh pass over a fresh prototype copy, re-derived the no-coverage population at exactly ninety with the fifteen family partition intact, refreshed the three standing proposals at two, four and three claims with every ground holding, and answered the thirteen remainder sub-reasons claim by claim with none changed, creating nothing and disposing nothing. The three checkpoint reviews then ran over the whole phase diff. The standards axis approved with one Low and three Nits. The spec fidelity axis found the phase conforming on every named decision but one, with one moderate finding and two minor. The red team returned one P1 and two P3 findings. The dispositions follow.

The P1 is repaired. The ontology prefixes rendering authored its line raw, the one line on the new surface bypassing the family neutralization discipline, and a prefix IRI carrying a claim block through a block scalar or an escaped line break smuggled a forged claim into the concept at column zero, which the registry derivation then honoured over a genuine claim. Prefix IRIs now pass the same separator check at extraction that the concept and relationship iri members already passed, and two constructed vectors pin the refusal with the bundle proven unwritten. The moderate spec finding is repaired. The widening missed the reader production path where a value stands on the line below its key, so a model named by an indented null still imported under that name. That branch now routes through the one classification, and both importers pin the below-key reading. The red team's first P3 is repaired on the scope's own ground. A root carrying both a semantic_model member and an ontology member is valid under neither Apache root schema, the same ground the scope gave the sibling refusal, and it now refuses as its own case instead of the ontology member passing silently unrendered. The second P3 is repaired. An ai_context entry whose value is a null now reads as not standing in the shared extractor, so no dangling empty label renders, and a wholly null ai_context reads as absent. The minor spec finding about the markerless standing concept is repaired with a pin. A concept whose form marker line is stripped by hand no-ops as a semantic model and refuses an ontology of the same name as a collision, which is the absent marker rule the scope named. The standards Low is repaired by gathering the repeated expression list loops behind one helper, and two of its Nits with it, the empty form value now naming itself as an unmarked import in the collision refusal and the Unit body method renamed so it stops shadowing the free function.

Two findings stand banked without repair, with their reasons. A URN form iri would be refused as a QName with an undeclared prefix, since the prefix exemption covers only IRIs carrying the hierarchical marker. No genuine artifact carries a URN form iri, and the alternative readings are heuristics the import cannot ground in the spec text, so the refusal stands loud rather than the acceptance widening on a guess. The verbalizes wording Nit stands as built. The absent and empty cases share one refusal sentence from two sites while empty entries carry their own wording below, and the sentence names the construct and the failure either way, the distinction carrying no decision for any reader. Two corrections the seat made to test expectations during the build were put to both review axes by name and both judged them conforming. The ontology expected concept records the shared render treatments the family has carried since Phase 13 rather than treatments no code path produces, and the block scalar assertions pin the tokens surviving as text in the blockquoted form the standing neutralization gives a multi-line description. One cost of the widening stands as the builder recorded it. A plain null token inside verbatim carried extension or annotation data renders as the empty value renders rather than as the word null, which is the same YAML value under the reading the widening adopts, and no standing document depends on the old rendering.

The verification state is stated plainly because it differs from the phase's own earlier slices. The phase tree before the checkpoint repairs stands at 275 tests green locally with formatting clean, and the repairs were staged on the phase branch as they were made. A write fault wave then closed over the box and refused every compiler and test subprocess write, so the repaired head's suite could not be run locally despite repeated attempts across two temp locations and a cache clearing, and its gate is owed to the hosted run on the pull request Main opens, which is the fleet's merge verdict in any case. The repaired head is staged and blob verified against the worktree, and this entry does not claim a local green it does not hold.


## D49. Phase 16 builds the Portable Memory reader, import-mem beside the family, with the tombstone quarantine

David's standing trigger for the reader fired on 2026-12-02, when the steward repository released format 1.2.0 with RFC-0003 accepted and implemented, its typed provenance standing as per-record fields with claim-level lineage, and Main approved the folded scope as written, the tombstone quarantine approved in its quarantine form with the refusal form held as the checkpoint's fallback. The phase built in three slices over the evidence record banked first. Slice 1 carried the primitives, a hand-written SHA-256 proven against the published FIPS digests, a Canonical JSON serializer proven against all twenty-six of the steward's conformance vectors inside the domain the spec guarantees and refusing outside it, and an NDJSON reader over the strict JSON reader the OGS importer proved. Slice 2 built the importer on them, verification in the spec's own order and whole in planning before any write, the manifest and CHECKSUMS proven against each other and against every file's re-hashed bytes, the bundleDigest recomputed where it stands, counts proven against the streams in both directions, and the bundle stored verbatim as a tree beside one curated concept under the family markers, with occupancy, preservation, the no-op ladder, the two-phase write discipline, the deprecation refusal and the lockfile mechanism transferred from the landed importers. Rendering carries the source's account unupgraded, typed provenance in the format's own terms, lineage ids resolving inside the stored copy, foreign fields named by key with their values left to the tree, foreign kinds named with their counts, and absence rendered as absence. The concept claims the read-side L1 shape only and says so in its own lines, beside the bundle's declared level labelled as declared, and the two supersession accounts are never conflated. The interop proof ran against the steward's three sample bundles on the landed tree, each imported into a fresh prototype copy, the check rising by exactly one file on every leg, every stored tree byte-identical to its fixture, the 1.2 leg's merged fact rendering with its class, its asserter and its merged-from lineage, and the 1.0 leg's tombstone rendering in full with its proof-of-reach while its target stood nowhere in the bundle and was named as not standing individually in the concept. No record was deleted, redacted or withheld on any leg. The dogfood record stands at PHASE-16-DOGFOOD.md.

The checkpoint reviews ran over the phase diff. Spec fidelity conformed on every named decision with three minor findings. Standards returned no High, one Moderate, two Low and three Nits. The red team returned three P1 findings, two P2 and P3 findings in support, and its charged judgment on the quarantine. The first P1 is a surface neither earlier importer had, a markdown file carried inside the stored tree standing in the target bundle as a concept whose claims the registry honours, plantable as a listed stream, as a root member, or unlisted under embeddings. The second P1 is the walk rewriting backslashes in file names into path structure, letting an embeddings file escape the stored tree on write and letting an alias silently shadow a real stream. The third P1 is the manifest's counts keys rendering unchecked into the concept, the claim-smuggling class through a key set the design had treated as a closed vocabulary. Every finding was repaired in the phase. The walk refuses a markdown name wherever it stands and builds its keys component by component with backslash and non-normal components refused. Counts keys pass the name check at manifest parse. Tombstone marks and cross-references key on the target kind as well as the target id. The tombstone preamble is scoped to what the rendering does and a target standing in no entry of its own is named as such in the tombstone's entry. Aggregate bounds on file count and total bytes stand in the walk beside the per-file bound. The audit log counts unconditionally and the audit stream owns the tombstone count key, a foreign tombstone stream beside it refusing as ambiguous. A structured proof-of-reach member renders through the canonical serializer on its labelled line, with the repair lane's own addition that a canonical form carrying a separator character refuses in planning, and that consumer retires the serializer's dead_code allow. Sixteen tests pin the repairs. The preserved-blocks triplication the standards axis recorded stands as a later slice's extraction candidate, taken or refused on the record when that slice comes. The concept's name derives from the handed-in directory's base name, a point the scope left open, and this entry owns the choice knowingly with the digest marker carrying the bundle's own identity from its manifest. On the charged question the red team judged the quarantine is not a false certification and the fallback to the refusal form is not triggered, its reasoning standing in its report, and the quarantine stands as built.

The landing carries two disclosures this entry records rather than smooths over. The staging file list omitted ogs.rs, whose parse_json widening to pub(crate) the first slice had made for the reader's reuse, so the branch as first staged did not compile and the hosted gate failed with that single error on both jobs. The repair carried exactly the widening, and a blob-level diff of the worktree against main's tree now stands as the definitive account of the phase diff at eight files. The box's write fault stood in a closed wave through the checkpoint, so the repaired tree's tests first executed on the hosted gate, which stood fully green on the repaired head, and after the landing and the wave's opening the full suite executed locally at 330 tests with none failing, the MSRV library suite at 84, with format and clippy clean under the CI invocations. The red team's attack battery script was lost when its /tmp home was wiped during the closed wave, and its constructions stand executed in the form of the sixteen repair tests and the importer's refusal tests rather than as the standalone script, as the dogfood record states plainly. The phase never built the export, never honoured a tombstone, never fetched anything a bundle names, and never executed bundle or fixture content as code. Phase 16 is closed.


## D50. The preserved-blocks extraction is taken and the D49 candidate is discharged

The later slice D49 named has run. The preserved-blocks pair stood in three verbatim copies across the three importer modules, one logic differing only in the managed key set each importer reads, and it now stands once in osi.rs as pub(crate) functions taking the calling importer's managed keys as a parameter. The ogs and mem copies are deleted, their call sites pass their own managed keys, and the provenance-only keep set is named once as KEPT_STAMPS for the whole family. The imports the deletions orphaned are removed with them. No behavior changes. The full workspace suite stands at 330 tests with none failing, the same count as before the extraction, with format and clippy clean under the CI invocations and the MSRV library suite at 84, and the hosted gate stood green on the staged head. The slice landed as PR 81 at 47d69b70. The candidate the Phase 16 standards review recorded and D49 banked is discharged, and the importer family's shared machinery now stands shared in fact wherever the three copies had already converged.
