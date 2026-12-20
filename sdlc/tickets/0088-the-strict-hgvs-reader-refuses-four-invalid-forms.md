# 0088 — The strict HGVS reader refuses four invalid forms

Status: COMPLETE.
Landed: aa7cd3aa3146dda2cd041d9e6ab36fbf0045d481

## Outcome

`hgvs::parse` refuses four forms that HGVS 21.1.5 calls invalid and that it accepts today. `parse_loose` reads `X` written for a stop, and says that it did.

A public service needs this before it launches. `p.Trp24X` from a writer who meant a stop comes back as `p.Trp24Xaa`, an unspecified amino acid, with no warning.

Depends on: 0078

## Starts from

`crates/biodata/src/hgvs/mod.rs`, `nucleotide.rs`, `protein.rs` and `loose.rs`; `crates/biodata/src/residue.rs`; the alteration shorthand in `crates/biodata/src/alteration/coding.rs`, which shares this parser.

## Behavior

1. Read the standard's own page for each form before changing it, and cite the page in the report. If the page doesn't settle one, leave it and tell the PM.
   - A negative genomic position, such as `g.-1A>G`.
   - A protein extension whose new start is written without its required form, such as `p.Met1Valext-4`.
   - A coding change on an LRG that doesn't name its transcript, such as `LRG_199:c.357+1G>A`.
   - A one-letter `X` in a protein change, such as `p.Trp24X` and `p.(Trp24X)`.
2. `hgvs::parse` refuses each one the page confirms, with a named code and a span. Look for the same fault in neighboring forms, such as other molecules with no negative positions.
3. Three-letter `Xaa` keeps reading as an unspecified amino acid wherever HGVS allows it.
4. `parse_loose` reads a final `X` in a single-residue change as `Ter` and names the rewrite, so a caller can show both spellings. It takes the three-letter and one-letter spellings, `p.Trp24X` and `p.W24X`, with or without the prediction parentheses. Old reports write stops both ways. Where the text doesn't settle whether a stop or an unspecified amino acid is meant, it refuses as ambiguous.
5. A stated base or sequence after `del` or `dup` stays readable in `hgvs::parse`. ClinVar writes it.
6. If the alteration shorthand relies on `X`, keep what it reads today and tell the PM.

## Keeps

- Every other text gives the same outcome, value and JSON, and `crates/biodata/tests/hgvs_layout.rs` is unchanged.
- No other breaking change joins this ticket.

## Proof

- Integration tests cover each refused form, its valid neighbor, `Xaa`, and `X` through both readers. They fail on current main.
- `relay ticket check` passes. The handoff lists every input form whose outcome changes, and every new code. It also lists every public type, field and function that changed since `3d2e7d1`, because two consumers move from that commit to this one.

## Lands

The PM sends the commit and the list of newly refused forms to every consumer.

## Report

### Consumer changes since `3d2e7d1`

When upgrading, check which HGVS reader each caller uses. A strict protein substitution ending in one-letter `X` used to return `Xaa` silently. Call `hgvs::parse_loose` explicitly to read the historical stop spelling or ClinVar positions before a noncoding transcript. Exhaustive matches on `iscn::Item` need two new arms, and seven schema families moved to new major IDs.

### HGVS refusals in 0090

Both HGVS readers now use the following codes when the complete form is recognized and no value is read. This includes predictions and the applicable DNA and RNA prefixes. These refusals have no span or expected token. Previously parsed values, their JSON, the layout and alteration shorthand stay unchanged.

| Input form | Previous invalid code | New unsupported code |
| --- | --- | --- |
| Local range after ins or delins, optionally inverted | `hgvs.base.invalid` | `hgvs.inserted_reference.unsupported` |
| Range with copy number in braces | `hgvs.base.invalid` | `hgvs.copy_number.unsupported` |
| Methylation suffix gom, lom or met= after a vertical bar | `hgvs.base.invalid` | `hgvs.methylation.unsupported` |
| Unknown intronic offset written +? or -? | `hgvs.position.invalid` | `hgvs.unknown_offset.unsupported` |
| Origin-spanning deletion, duplication or inversion on m. or o. | `hgvs.position.invalid` | `hgvs.circular_range.unsupported` |
| Genomic terminal range with del, dup, inv, terminal delins or whole-chromosome sup | `hgvs.position.invalid` | `hgvs.telomere.unsupported` |
| Whole-chromosome bracketed repeat count | `hgvs.position.invalid` | `hgvs.repeat.unsupported` |
| Whole nucleotide identity followed by a slash or double slash and a change | `hgvs.position.invalid` | `hgvs.mosaic.unsupported` or `hgvs.chimeric.unsupported`, respectively |
| Counted deletion at an uncertain interval | `input.trailing.invalid` or predicted `hgvs.edit.invalid` | `hgvs.deleted_length.unsupported` |
| Caret-separated alternative reference descriptions | `input.trailing.invalid` | `hgvs.alternatives.unsupported` |
| Protein change on a YP reference | `hgvs.molecule.invalid` | `hgvs.protein_reference.unsupported` |
| Protein site identity followed by a slash or double slash and a replacement, deletion or duplication | `input.trailing.invalid` or predicted `hgvs.molecule.invalid` | `hgvs.mosaic.unsupported` or `hgvs.chimeric.unsupported`, respectively |
| Caret-separated replacement residues | `input.trailing.invalid` or predicted `hgvs.molecule.invalid` | `hgvs.protein_residue_choice.unsupported` |
| Protein alleles separated by (;) after a prediction | `input.trailing.invalid` | `hgvs.protein_allele.unsupported` |
| Protein ins or delins with a bracketed Xaa count or a numbered stop | `input.trailing.invalid` or predicted `hgvs.molecule.invalid` | `hgvs.protein_inserted_count.unsupported` |
| Parenthesized protein site followed by a repeat count | `hgvs.protein_edit.invalid` | `hgvs.protein_repeat.unsupported` |

New variants are `HgvsCode::{AlternativesUnsupported, ProteinReferenceUnsupported}` and `NaCode::{CircularRangeUnsupported, CopyNumberUnsupported, DeletedLengthUnsupported, MethylationUnsupported, TelomereUnsupported, UnknownOffsetUnsupported}`. The other codes already existed. The [HGVS 21.1.5 examples](../../crates/biodata/tests/cases/hgvs-standard/names.tsv) record each page and the reasons for retaining existing parses. Restoring brackets and complete outer descriptions in the source list also recovered examples that already receive allele or inserted-reference refusals.

### Existing readers

The four strict HGVS changes below apply to complete, formerly accepted descriptions, including predictions and descriptions with a reference. Each returns `Outcome::Invalid` with a byte span and a new `hgvs::HgvsCode`. The linked rules were checked in HGVS 21.1.5.

| Input to `hgvs::parse` | New variant and code | Span and neighboring forms |
| --- | --- | --- |
| Negative anchors in `g.`, `m.`, `o.` or `n.`, including range and uncertain bounds | `NegativePositionInvalid` → `hgvs.negative_position.invalid` | The minus sign. [Numbering](https://hgvs-nomenclature.org/stable/background/numbering/) starts these sequences at 1. Negative coding and RNA anchors and negative transcript intronic offsets retain their meaning. |
| An explicit replacement between the initial methionine and `ext-`, in either residue alphabet, including an unknown distance | `StartExtensionInvalid` → `hgvs.start_extension.invalid` | The replacement. [Extension](https://hgvs-nomenclature.org/stable/recommendations/protein/extension/) keeps the initial residue in an upstream extension. `p.Met1ext-8` and stop extensions still parse. |
| A coding `c.` change on an LRG without a transcript, including a gene-only annotation or a protein suffix alone | `LrgTranscriptInvalid` → `hgvs.lrg_transcript.invalid` | The outer accession. [Reference sequences](https://hgvs-nomenclature.org/stable/background/refseq/) distinguishes the genomic record and its transcripts. A transcript suffix or a parenthesized transcript accession supplies the transcript. Genomic changes on the bare record still parse. |
| A lone `X` residue anywhere in a protein change, including the reference site, range endpoints, replacement, frameshift, extension or inserted sequence | `SingleXInvalid` → `hgvs.single_x.invalid` | The first lone `X` in the change. [Amino acid codes](https://hgvs-nomenclature.org/stable/background/standards/) reserve `Xaa` for the unspecified residue. `Ter` and `*` retain their stop meaning. |

The checks follow the shared grammar. Stated bases after `del` and `dup` still parse. Previously unsupported forms such as counted insertions and the legacy frameshift stop marker keep their refusals. Alteration shorthand uses `X` for `Xaa` and keeps that behavior, including with a `p.` prefix. Its start extensions and nucleotide grammar also stay unchanged. The strict value types, their JSON and the layout test are unchanged.

| Existing reader and input | Previous outcome | Current outcome |
| --- | --- | --- |
| `iscn::parse` or isolated `alteration::parse` events with `marN` or bare `rN`, including copy multipliers and event qualifiers | Invalid | Parsed. A positive decimal label without a leading zero fits `NonZeroU32`. A prefix count still requires an unnumbered item. |
| The same readers with chromosome `?` and a single whole breakpoint group `?` in a ring segment, including dicentric and tricentric rings and derivative changes | Invalid | Parsed. Both unknowns survive in the existing `Part`. |
| First clone using `idem`, `sl` or `sdl`, including numbered stemlines and sidelines and optional multipliers | Parsed | Invalid with `iscn::IscnCode::CloneBaseInvalid` → `iscn.clone_base.invalid`. Later clones may still refer back. |
| Complete events separated by ` or ` in either reader, including chains and signed whole chromosomes | Invalid | Unsupported with `iscn::IscnCode::AlternativeUnsupported` → `iscn.alternative.unsupported`. Single-band alternatives still parse. |

`iscn::Item` adds `NumberedMarker(NonZeroU32)` and `NumberedRing(NonZeroU32)`. Event display writes the label before copies. JSON uses `numbered_marker` and `numbered_ring`. `Event.prefix_count` keeps its type. Its documentation now specifies unnumbered items.

### New readers and their public API

- `hgvs::parse_loose(&str) -> Parsed<LooseHgvs>` accepts strict HGVS or one departure. `Parsed.source` keeps the original. `LooseHgvs` exposes `hgvs()`, `spelling()` and `departure()` for the value, its spelling and the optional departure from strict HGVS. The JSON field is `departure`.
- `hgvs::Departure::OutsideTranscript` preserves a negative `n.` anchor before the first transcript base, including in ranges. This is the only case where the strict reader refuses `spelling()`. It cannot be combined with another departure.
- `hgvs::Departure::LegacyStop` replaces a final substitution `X` with `Ter`, for one- and three-letter reference residues with or without prediction parentheses. Other ambiguous residue uses, including inserted and deleted sequences, are refused. Explicit `Xaa` gets no stop rewrite.
- Other `Departure` variants are `Length { stated_length, check }` for counts after del, dup or inv and between del and ins, `InversionBases { bases, check }`, `RangeReplacement { check }` for a nucleotide range arrow, `DnaCase`, `ClosingParenthesis` for an extra final close, `ProteinReplacement` for a protein range arrow and `DeletedResidues { residues }` for a protein range deletion. `hgvs::LengthCheck` is `Checked` or `Unchecked` according to whether the range determines the length.
- New `HgvsCode` variants `ClaimContradictionInvalid` → `hgvs.claim_contradiction.invalid` and `AmbiguousRewriteInvalid` → `hgvs.ambiguous_rewrite.invalid` cover conflicting claims and competing readings. Strict parsing never opts into repairs.
- New module `fusion` supplies `SO_CODE` (`SO:0001565`) and `parse(&str) -> Parsed<Fusion>`. The reader prefers `::` over hyphens, keeps every valid hyphen split and preserves the trailing text. `Separator` has `DoubleColon` and `Hyphen`. `Fusion` implements display and exposes `separator()`, `candidates()` (ordered gene-symbol pairs), `unread()` and `unique_known(predicate)` (exactly one pair with both partners known).
- `RefusalCode::Fusion(fusion::FusionCode)` extends `RefusalCode::name()` with `SeparatorInvalid` → `fusion.separator.invalid`, `PartnerInvalid` → `fusion.partner.invalid` and `CountInvalid` → `fusion.count.invalid` for missing separators, invalid partners and excess double colons.

### Record and validation changes

The new fields on existing records are optional on the wire. Deserialization now checks and retains them where the previous reader ignored them. Malformed values can therefore fail. Absent counts and empty defaulted lists are omitted on output. Existing constructor signatures are unchanged.

- `GnomadCounts.hemizygote_count` and `Constraint.obs_lof` are `Option<u64>` with the JSON safe-integer bound. `Constraint.exp_lof` is `Option<ExpectedCount>`. New `ExpectedCount` implements `TryFrom<f64>` and conversion back via `From<ExpectedCount> for f64`. It accepts finite nonnegative fractions. Negative counts add `Error::CountNegative` → `count.negative`. Nonfinite input uses the existing number error.
- `ClinvarVariationTitle.classifications` is a boxed slice of new `ClinvarSummaryClassification` records. `new(domain, classification)` requires `ClinvarClassificationCode` and `Text`. Optional fields are `review_status` and `evaluated` (publisher date).
- `ProteinIsoform.transcripts` is a boxed slice of new `ProteinIsoformTranscript` values. `new(database, transcript, protein_id)` takes a database name, versioned `TranscriptId` and optional protein ID. Accessors are `database()`, `transcript()` and `protein_id()`. Missing versions add `Error::ProteinTranscriptVersionRequired` → `protein.transcript.version_required`.
- New `ProteinEvidence::new(code)` requires a `Curie` and has optional `source` and `id`. `ProteinDisease::new(name)` has optional `id`, `acronym`, `description` and `xref`, plus an `evidence` list. `ProteinDiseaseNote::new(text)` has its own `evidence` list. These records expose their constructor fields as well.
- New `ProteinDiseaseComment::new(disease, notes, molecule)` requires a disease or at least one note. Accessors are `disease()`, `notes()` and `molecule()`. Empty comments add `Error::ProteinDiseaseEmpty` → `protein.disease.empty`. All three new value errors are available through `Error::code()`.

### Schemas and TypeScript

`schema::published()`, the checked-in schemas and the TypeScript declarations change together. IDs below omit the common `biodata.` prefix.

| Change | Families |
| --- | --- |
| Major 1 → 2 | `iscn-item`, `iscn-event`, `iscn-clone`, `iscn-karyotype`, `alteration-cytogenetic` |
| Major 3 → 4 | `alteration-kind`, `alteration` |
| New at major 1 | `expected-count`, `clinvar-summary-classification`, `protein-isoform-transcript`, `protein-evidence`, `protein-disease`, `protein-disease-note`, `protein-disease-comment`, `fusion`, `fusion-separator`, `hgvs-length-check`, `hgvs-departure`, `hgvs-loose-hgvs` |
| Optional additions | `constraint/1`, `gnomad-counts/2`, `gnomad-population/2`, `clinvar-variation-title/1`, `protein-isoform/1` |
| Description only | `copy-change/1`, `copy-number-change/1` clarify `CopyChange::CompleteGenomicLoss` for the reported region. |

The departure and loose-value schemas include `legacy_stop` and `outside_transcript`. The strict HGVS schemas retain their IDs and contents.

### Verification

I compared the source, generated declarations and schema manifests against `3d2e7d1`. Jobs 3051 and 3053 ran the same 29 synthetic inputs through the baseline and updated readers with separate build directories. The new integration test failed against the pre-fix reader on negative positions and silent stop handling. Focused lint and all six integration suites passed after the fix, including the unchanged layout test. The existing licensed corpus now records eight negative noncoding positions and one changed-start extension as reviewed differences.

Job 3056 checked whether the newly recognized JSON fields could change outcomes for existing records. Across nine inputs, the baseline dropped the new fields. The updated reader retained valid values and refused negative or fractional whole counts, negative expected counts, an incomplete classification and an unversioned transcript. The two builds reported 703 and 715 published schemas respectively. The initial comparison harness in job 3050 lacked its required crate documentation and was corrected before the comparison ran.
