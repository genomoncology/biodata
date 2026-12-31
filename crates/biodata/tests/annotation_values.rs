//! Public annotation values retain source distinctions across callers.
use biodata::{
    Accession, AlleleKey, AlleleOrigin, AminoAcids, Attribution, Base, Bound, Build, Chromosome,
    ClassificationType, ClinVarValueError, Consequence, ConsequenceError, FrameworkCode,
    FrequencyError, GeneExtent, GeneRef, GeneSymbol, GenomicInterval, NmdEscape, NmdEscapeReason,
    NmdRuleId, PopulationFrequency, Residue, ReviewStatus, SoCode, SoTerm, Span0, Strand, Term,
    Text, TranscriptAccession, TranscriptConsequence, UncertainSpan0, UniProtFeature,
    UniProtIsoform, VariantRef,
    hgvs::ProteinChange,
    peptide::{Frame, PeptideError, difference, replacement},
};

#[test]
fn legacy_consequence_keeps_allele_identity_and_deduplicates_so_terms() {
    let transcript = TranscriptAccession::new("NM_004333.4".parse().unwrap()).unwrap();
    let allele = AlleleKey::new(
        GenomicInterval::new(
            Build::GRCh38,
            Chromosome::new(7).unwrap(),
            Span0::new(10, 11).unwrap(),
        ),
        vec![Base::A],
        vec![Base::T],
    )
    .unwrap();
    let result = Consequence::new(
        allele.clone(),
        transcript,
        vec![SoTerm::Missense, SoTerm::SpliceRegion, SoTerm::Missense],
    );
    assert_eq!(result.allele, allele);
    assert_eq!(result.transcript, transcript);
    assert_eq!(result.terms().len(), 2);
}

#[test]
fn consequence_retains_distinct_source_terms_on_one_transcript() {
    let transcript = TranscriptAccession::new("NM_004333.4".parse().unwrap()).unwrap();
    let terms = vec![
        FrameworkCode::So(SoCode::Consequence(SoTerm::Missense)),
        FrameworkCode::So(SoCode::Consequence(SoTerm::SpliceRegion)),
    ];
    let source =
        serde_json::from_value::<Attribution>(serde_json::json!({"source":"VEP"})).unwrap();
    let result = TranscriptConsequence::new(
        transcript.accession(),
        None,
        terms.clone(),
        None,
        None,
        None,
        source.clone(),
    )
    .unwrap();
    assert_eq!(result.transcript(), transcript.accession());
    assert_eq!(result.consequences(), terms);
    assert_eq!(result.attribution(), Some(&source));
    assert_eq!(
        TranscriptConsequence::new(
            transcript.accession(),
            None,
            vec![terms[0], terms[0]],
            None,
            None,
            None,
            source
        )
        .unwrap_err(),
        ConsequenceError::Duplicate
    );
    assert_eq!(
        (SoTerm::Missense.system(), SoTerm::Missense.code()),
        ("so", "SO:0001583")
    );
    let rule = NmdRuleId::new("local-policy").unwrap();
    let escape = NmdEscape::new(rule, NmdEscapeReason::LastExon);
    assert_eq!(escape.rule().as_str(), "local-policy");
    assert_eq!(escape.reason().code(), "last_exon");
    assert!(NmdRuleId::new("").is_none());
}

#[test]
fn sequence_ontology_codes_keep_their_published_identity() {
    for (term, code) in [
        (SoTerm::Synonymous, "SO:0001819"),
        (SoTerm::ThreePrimeUtr, "SO:0001624"),
        (SoTerm::SpliceAcceptor, "SO:0001574"),
        (SoTerm::SpliceDonor, "SO:0001575"),
        (SoTerm::SpliceRegion, "SO:0001630"),
        (SoTerm::Intron, "SO:0001627"),
        (SoTerm::FivePrimeUtr, "SO:0001623"),
        (SoTerm::StopGained, "SO:0001587"),
        (SoTerm::Missense, "SO:0001583"),
        (SoTerm::InframeDeletion, "SO:0001822"),
        (SoTerm::InframeInsertion, "SO:0001821"),
        (SoTerm::Frameshift, "SO:0001589"),
        (SoTerm::StopLost, "SO:0001578"),
        (SoTerm::NoncodingTranscript, "SO:0001619"),
        (SoTerm::StartLost, "SO:0002012"),
        (SoTerm::ProteinAltering, "SO:0001818"),
        (SoTerm::StopRetained, "SO:0001567"),
        (SoTerm::UpstreamGene, "SO:0001631"),
        (SoTerm::DownstreamGene, "SO:0001632"),
        (SoTerm::ComplexTranscript, "SO:0001577"),
    ] {
        assert_eq!((term.system(), term.code()), ("so", code));
    }
}

#[test]
fn transcript_consequences_round_trip_start_lost_and_protein_altering() {
    let wire = |code: &str| serde_json::json!({"system":"so","code":code});
    assert!(serde_json::from_value::<FrameworkCode>(wire("SO:0001582")).is_err());

    for code in ["SO:0002012", "SO:0001818"] {
        let term: FrameworkCode = serde_json::from_value(wire(code)).unwrap();
        let result = TranscriptConsequence::new(
            "NM_004333.4".parse().unwrap(),
            None,
            vec![term],
            None,
            None,
            None,
            serde_json::from_value(serde_json::json!({"source":"VEP"})).unwrap(),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(result).unwrap()["consequences"][0],
            wire(code)
        );
    }
}

#[test]
fn consequence_refuses_nontranscript_accessions() {
    for accepted in [
        "NM_004333.4",
        "NR_123456.1",
        "XM_123456.1",
        "XR_123456.1",
        "ENST00000288602.11",
        "LRG_1t1",
    ] {
        let accession: Accession = accepted.parse().unwrap();
        assert!(TranscriptAccession::new(accession).is_some(), "{accepted}");
    }
    for refused in [
        "NC_000007.14",
        "NP_004324.2",
        "ENSG00000157764.14",
        "ENSP00000288602.6",
        "LRG_1",
        "LRG_1p1",
    ] {
        let accession: Accession = refused.parse().unwrap();
        assert!(TranscriptAccession::new(accession).is_none(), "{refused}");
    }
}

#[test]
fn nmd_reason_codes_match_serialized_values() {
    for reason in [
        NmdEscapeReason::LastExon,
        NmdEscapeReason::NearLastExonJunction,
        NmdEscapeReason::NearCodingStartSite,
        NmdEscapeReason::LongExon,
    ] {
        assert_eq!(
            serde_json::to_string(&reason).unwrap(),
            format!("\"{}\"", reason.code())
        );
    }
}

#[test]
fn gene_extent_keeps_gene_identity_with_its_reference_bounds() {
    let gene = GeneRef::new(None, None, None, "TEST1".parse::<GeneSymbol>().unwrap()).unwrap();
    let interval = GenomicInterval::new(
        Build::GRCh38,
        Chromosome::new(7).unwrap(),
        Span0::new(100, 200).unwrap(),
    )
    .with_strand(Strand::Minus);
    let extent = GeneExtent { gene, interval };
    assert_eq!(extent.gene.label().as_str(), "TEST1");
    assert_eq!(extent.interval.build(), Ok(Build::GRCh38));
    assert_eq!(extent.interval.strand, Some(Strand::Minus));
}

#[test]
fn frequency_keeps_source_strata_and_checks_published_numbers() {
    let mut wire = serde_json::json!({"subject":VariantRef::allele_hgvs("NC_000007.14:g.140753336A>T".parse().unwrap()),"build":"GRCh38","dataset":"gnomad","dataset_version":"4.1","attribution":{"source":"gnomad"},"data_type":"exomes","ancestry_group":"afr","sex":"xx","subset":"non_ukb","allele_count":2,"allele_number":100,"hemizygote_count":0,"allele_frequency":0.02,"faf95":0.01});
    assert!(
        serde_json::from_value::<PopulationFrequency>(wire.clone()).is_ok(),
        "checked frequency accepts the source stratum"
    );
    wire["allele_count"] = serde_json::json!(101);
    assert!(
        serde_json::from_value::<PopulationFrequency>(wire.clone())
            .unwrap_err()
            .to_string()
            .contains("population.count.exceeds_number"),
        "counts cannot exceed their source denominator"
    );
    wire["allele_count"] = serde_json::json!(2);
    wire["faf95"] = serde_json::json!(1.01);
    assert!(
        serde_json::from_value::<PopulationFrequency>(wire)
            .unwrap_err()
            .to_string()
            .contains("population.frequency.range"),
        "source fractions stay within the unit interval"
    );
    assert_eq!(
        FrequencyError::InvalidFraction.code(),
        "population.frequency.range",
        "the retained frequency error code stays stable"
    );
}

#[test]
fn clinvar_vocabulary_keeps_aggregate_and_submission_review_statuses() {
    assert_eq!(
        "criteria provided, multiple submitters, no conflicts".parse::<ReviewStatus>(),
        Ok(ReviewStatus::CriteriaMultipleSubmittersNoConflicts)
    );
    assert_eq!(
        "criteria provided, single submitter".parse::<ReviewStatus>(),
        Ok(ReviewStatus::CriteriaSingleSubmitter)
    );
    assert!(
        "criteria provided, three submitters"
            .parse::<ReviewStatus>()
            .is_err()
    );
    assert_ne!(ClassificationType::Somatic, ClassificationType::Germline);
    assert_ne!(AlleleOrigin::Somatic, AlleleOrigin::Germline);
    assert_eq!(
        "uniparental".parse::<AlleleOrigin>(),
        Ok(AlleleOrigin::Uniparental)
    );
    for (text, origin) in [
        ("not provided", AlleleOrigin::NotProvided),
        ("unknown", AlleleOrigin::Unknown),
    ] {
        assert_eq!(text.parse::<AlleleOrigin>(), Ok(origin));
    }
    assert_eq!(
        "criteria provided, three submitters"
            .parse::<ReviewStatus>()
            .unwrap_err()
            .to_string(),
        ClinVarValueError::ReviewStatus.code()
    );
    assert_eq!(
        "other".parse::<AlleleOrigin>().unwrap_err().to_string(),
        ClinVarValueError::AlleleOrigin.code()
    );
}

#[test]
fn uniprot_feature_retains_sequence_and_uncertain_bounds() {
    let protein = UniProtIsoform::new("P15056-2").unwrap();
    let mut feature = UniProtFeature::new(
        protein.clone(),
        UncertainSpan0::new(
            Some(Bound::new(None, Some(10)).unwrap()),
            Some(Bound::new(Some(10), None).unwrap()),
        )
        .unwrap(),
        Term::new(Text::new("domain").unwrap()),
    );
    feature.description = Some(Text::new("kinase").unwrap());
    feature.id = Some(Text::new("PRO_001").unwrap());
    feature.original = Some(AminoAcids::new("V").unwrap());
    feature.alternative = vec![AminoAcids::new("E").unwrap()];
    feature.evidence = vec![Text::new("ECO:0000269").unwrap()];
    assert_eq!(feature.span.start().and_then(Bound::max), Some(10));
    assert_eq!(feature.kind.label.as_str(), "domain");
    assert_eq!(feature.evidence[0].as_str(), "ECO:0000269");
    assert_eq!(feature.protein.as_str(), "P15056-2");
    assert_eq!(feature.original.as_ref().unwrap().as_str(), "V");
    assert_eq!(feature.alternative[0].as_str(), "E");
    let wire = serde_json::to_value(&feature).unwrap();
    assert_eq!(wire["original"], "V");
    assert_eq!(wire["alternative"], serde_json::json!(["E"]));
    assert_eq!(
        serde_json::from_value::<UniProtFeature>(wire).unwrap(),
        feature
    );
    for invalid in ["", "v", "B", "*"] {
        assert_eq!(
            AminoAcids::new(invalid).unwrap_err().code(),
            "protein.residue.invalid"
        );
    }
    for accession in ["A2BC19", "A0A023GPI8-2"] {
        assert!(UniProtIsoform::new(accession).is_some(), "{accession}");
    }
    for invalid in ["VSP_018632", "P15056-0", "P15056-01", "P15056-2-3"] {
        assert!(UniProtIsoform::new(invalid).is_none(), "{invalid}");
    }
}

#[test]
fn peptide_difference_describes_a_substitution_and_terminal_extension() {
    let original = [Residue::Ala, Residue::Lys, Residue::Ter];
    let substitution = [Residue::Ala, Residue::Arg, Residue::Ter];
    let change = difference(&original, &substitution, 1..2, 3, Frame::Preserved).unwrap();
    assert_eq!(change.to_string(), "Lys2Arg");
    let extension = [Residue::Ala, Residue::Lys, Residue::Gln, Residue::Ter];
    let change = difference(&original, &extension, 2..3, 4, Frame::Preserved).unwrap();
    assert_eq!(change.to_string(), "Ter3GlnextTer1");
}

#[test]
fn peptide_difference_uses_readable_stop_context_beyond_the_coding_window() {
    let original = [Residue::Ala, Residue::Lys, Residue::Ter];
    let extended = [Residue::Ala, Residue::Arg, Residue::Gln, Residue::Ter];
    assert!(matches!(
        difference(&original, &extended, 1..2, 3, Frame::Preserved),
        Ok(ProteinChange::Delins { .. })
    ));
    assert_eq!(
        difference(&original, &extended[..3], 1..2, 3, Frame::Preserved),
        Err(PeptideError::Unsupported)
    );
}

#[test]
fn peptide_replacement_refuses_invalid_public_spans() {
    let original = [Residue::Ala, Residue::Lys];
    for (first, end, inserted) in [
        (0, 0, vec![Residue::Lys]),
        (0, 0, Vec::new()),
        (usize::MAX, 0, vec![Residue::Lys]),
        (1, 0, Vec::new()),
        (3, 3, vec![Residue::Lys]),
        (1, 1, Vec::new()),
    ] {
        assert_eq!(
            replacement(&original, first, end, inserted),
            Err(PeptideError::Input),
            "{first}..{end}"
        );
    }
    assert_eq!(PeptideError::Input.to_string(), "peptide.input");
    assert_eq!(
        PeptideError::Unsupported.code(),
        "peptide.context.unsupported"
    );
    assert!(matches!(
        replacement(&original, 1, 2, Vec::new()),
        Ok(ProteinChange::Deletion(_))
    ));
}

fn peptide(letters: &str) -> Vec<Residue> {
    letters
        .chars()
        .map(|letter| match letter {
            'M' => Residue::Met,
            'A' => Residue::Ala,
            'G' => Residue::Gly,
            'K' => Residue::Lys,
            _ => Residue::Ter,
        })
        .collect()
}

/// Whether both readers give the change back from its own name and JSON.
fn reads_back(change: &ProteinChange) -> bool {
    let text = biodata::hgvs::parse(&format!("p.{change}")).outcome;
    let wire = serde_json::to_string(change);
    matches!(text, biodata::Outcome::Parsed(name)
        if name.change == biodata::hgvs::Change::Protein(change.clone()))
        && wire
            .and_then(|wire| serde_json::from_str::<ProteinChange>(&wire))
            .is_ok_and(|read| read == *change)
}

// Protein delins page: a change "between the translation initiation (start) and
// termination (stop) codon". Substitution page: one amino acid for one other.
// https://hgvs-nomenclature.org/stable/recommendations/protein/delins/
#[test]
fn a_stop_that_both_sides_end_with_is_not_part_of_the_change() {
    for (original, new, name) in [
        ("MAG*", "MK*", "Ala2_Gly3delinsLys"),
        ("MAG*", "MKG*", "Ala2Lys"),
        ("MAG*", "MG*", "Ala2del"),
        ("MAG*", "MKAG*", "Met1_Ala2insLys"),
        ("MAG*", "MAAG*", "Ala2dup"),
    ] {
        let (original, new) = (peptide(original), peptide(new));
        let first = original
            .iter()
            .zip(&new)
            .take_while(|(a, b)| a == b)
            .count();
        let (end, stop) = (original.len(), new.len() - 1);
        for change in [
            replacement(&original, first, end, new[first..].to_vec()),
            difference(&original, &new, first..end, 0, Frame::Terminated(stop)),
        ] {
            let change = change.unwrap();
            assert_eq!(change.to_string(), name);
            assert!(reads_back(&change), "{name}");
        }
    }
    let original = peptide("MAG*");
    let named = |first, end, inserted| {
        replacement(&original, first, end, peptide(inserted)).map(|change| change.to_string())
    };
    assert_eq!(named(3, 4, "K*").unwrap(), "Gly3_Ter4insLys");
    assert_eq!(named(1, 4, "*").unwrap(), "Ala2_Gly3del");
    // Nothing but the stop itself, for a stop: no change to name.
    assert_eq!(named(3, 4, "*"), Err(PeptideError::Input));
    // The stop is lost, and what follows it isn't known here.
    for lost in ["K", ""] {
        assert_eq!(named(1, 4, lost), Err(PeptideError::Unsupported));
    }
    // A new stop inside the protein stays in the name.
    assert_eq!(named(1, 3, "K*").unwrap(), "Ala2_Gly3delinsLysTer");
}

/// The new peptide up to its first stop, or nothing for a change that doesn't state it whole.
fn applied(original: &[Residue], change: &ProteinChange) -> Option<Vec<Residue>> {
    let index = |site: &biodata::hgvs::ProteinSite| site.position.get() as usize - 1;
    let span = |range: &biodata::hgvs::ProteinRange| {
        index(&range.start)..index(range.end.as_ref().unwrap_or(&range.start)) + 1
    };
    let (replaced, inserted) = match change {
        ProteinChange::Same(_) => (0..0, Vec::new()),
        ProteinChange::Substitution { site, to } => (index(site)..index(site) + 1, vec![*to]),
        ProteinChange::Deletion(range) => (span(range), Vec::new()),
        ProteinChange::Duplication(range) => {
            let end = span(range).end;
            (end..end, original.get(span(range))?.to_vec())
        }
        ProteinChange::Insertion {
            before, inserted, ..
        } => (index(before)..index(before), inserted.clone()),
        ProteinChange::Delins { range, inserted } => (span(range), inserted.clone()),
        _ => return None,
    };
    let mut new = original.to_vec();
    new.splice(replaced, inserted);
    Some(to_first_stop(&new))
}

fn to_first_stop(peptide: &[Residue]) -> Vec<Residue> {
    let stop = peptide.iter().position(|aa| *aa == Residue::Ter);
    let length = stop.map_or(peptide.len(), |stop| stop + 1);
    peptide.iter().take(length).copied().collect()
}

/// All peptides of three to five amino acids out of three, each with and without a stop.
fn short_peptides() -> Vec<Vec<Residue>> {
    let mut all = Vec::new();
    let mut grown = vec![Vec::new()];
    for length in 1..=5 {
        grown = grown
            .iter()
            .flat_map(|start: &Vec<Residue>| {
                [Residue::Ala, Residue::Gly, Residue::Lys]
                    .map(|next| [start.as_slice(), &[next]].concat())
            })
            .collect();
        if length >= 3 {
            all.extend(grown.iter().cloned());
            all.extend(
                grown
                    .iter()
                    .map(|p| [p.as_slice(), &[Residue::Ter]].concat()),
            );
        }
    }
    all
}

#[test]
fn every_change_between_short_peptides_reads_back_and_gives_the_new_peptide() {
    let peptides = short_peptides();
    let mut read = std::collections::HashSet::new();
    let (mut pairs, mut named) = (0, 0);
    for original in &peptides {
        for new in &peptides {
            pairs += 1;
            let first = original.iter().zip(new).take_while(|(a, b)| a == b).count();
            let stops = |peptide: &[Residue]| peptide.last() == Some(&Residue::Ter);
            let whole = replacement(original, first, original.len(), new[first..].to_vec());
            // No name without a site before the change, a site after it, or a stop that was there.
            let nameless = original == new
                || first == 0 && whole.is_err()
                || first == original.len()
                || stops(original) && !stops(new);
            assert!(whole.is_ok() || nameless, "{original:?} {new:?} {whole:?}");
            let length = new.len() as i64;
            let mut changes = vec![
                whole,
                difference(original, new, first..first, length, Frame::Preserved),
            ];
            if stops(new) {
                let frame = Frame::Terminated(new.len() - 1);
                if stops(original) {
                    // A range up to the stop is named as the two peptides compared to their ends.
                    let range = first..original.len();
                    assert_eq!(difference(original, new, range, length, frame), changes[1]);
                }
                changes.extend(
                    (first..=original.len())
                        .map(|end| difference(original, new, first..end, length, frame)),
                );
            }
            for change in changes.into_iter().flatten() {
                if let Some(applied) = applied(original, &change) {
                    named += 1;
                    let same = matches!(change, ProteinChange::Same(_));
                    assert!(same || applied == *new, "{original:?} {new:?} {change}");
                }
                if read.insert(change.to_string()) {
                    assert!(reads_back(&change), "{original:?} {new:?} {change}");
                }
            }
        }
    }
    assert_eq!(pairs, 702 * 702);
    assert!(named > pairs, "{named}");
}

fn check_clinvar_word<T>(
    word: &str,
    code: &str,
    system: &str,
    wrap: fn(T) -> FrameworkCode,
) -> Result<(), Box<dyn std::error::Error>>
where
    T: std::str::FromStr<Err = ClinVarValueError>
        + std::fmt::Display
        + std::fmt::Debug
        + PartialEq
        + serde::Serialize
        + serde::de::DeserializeOwned,
{
    let value = word.parse::<T>()?;
    assert_eq!(value.to_string(), word, "publisher spelling for {code}");
    assert_eq!(serde_json::to_value(&value)?, code, "JSON code for {word}");
    let decoded: T = serde_json::from_value(code.into())?;
    assert_eq!(decoded, value, "read {code}");

    let wire = serde_json::json!({"system":system,"code":code});
    let coding: FrameworkCode = serde_json::from_value(wire.clone())?;
    assert_eq!(coding, wrap(value), "read {system} code {code}");
    assert_eq!(serde_json::to_value(coding)?, wire, "write {code}");
    Ok(())
}

#[test]
fn clinvar_flagged_submission() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "flagged submission",
        "flagged_submission",
        "clinvar_review_status",
        FrameworkCode::ClinvarReviewStatus,
    )
}

#[test]
fn clinvar_no_classifications_from_unflagged_records() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "no classifications from unflagged records",
        "no_classifications_from_unflagged_records",
        "clinvar_review_status",
        FrameworkCode::ClinvarReviewStatus,
    )
}

#[test]
fn clinvar_origin_not_applicable() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "not applicable",
        "not_applicable",
        "clinvar_allele_origin",
        FrameworkCode::ClinvarAlleleOrigin,
    )
}

#[test]
fn clinvar_origin_not_reported() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "not-reported",
        "not_reported",
        "clinvar_allele_origin",
        FrameworkCode::ClinvarAlleleOrigin,
    )
}

#[test]
fn clinvar_origin_tested_inconclusive() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "tested-inconclusive",
        "tested_inconclusive",
        "clinvar_allele_origin",
        FrameworkCode::ClinvarAlleleOrigin,
    )
}

#[test]
fn clinvar_origin_experimentally_generated() -> Result<(), Box<dyn std::error::Error>> {
    check_clinvar_word(
        "experimentally generated",
        "experimentally_generated",
        "clinvar_allele_origin",
        FrameworkCode::ClinvarAlleleOrigin,
    )
}

#[test]
fn clinvar_refuses_unlisted_origin() {
    assert_eq!(
        "mosaic".parse::<AlleleOrigin>(),
        Err(ClinVarValueError::AlleleOrigin)
    );
}
