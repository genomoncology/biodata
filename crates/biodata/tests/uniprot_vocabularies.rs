//! UniProt isoform statuses and feature types from uniprot.xsd and REST JSON (CC BY 4.0 / synthetic).
use biodata::{
    FrameworkCode, ProteinIsoform, ProteinIsoformStatus, SourceText, UniProtFeature,
    UniprotFeatureTypeCode,
};
use serde_json::{Value, json};

const ALL_FEATURE_TYPES: [(UniprotFeatureTypeCode, &str, &str, &str); 36] = [
    (
        UniprotFeatureTypeCode::ActiveSite,
        "active_site",
        "active site",
        "Active site",
    ),
    (
        UniprotFeatureTypeCode::BindingSite,
        "binding_site",
        "binding site",
        "Binding site",
    ),
    (UniprotFeatureTypeCode::Chain, "chain", "chain", "Chain"),
    (
        UniprotFeatureTypeCode::CoiledCoilRegion,
        "coiled_coil_region",
        "coiled-coil region",
        "Coiled coil",
    ),
    (
        UniprotFeatureTypeCode::CompositionallyBiasedRegion,
        "compositionally_biased_region",
        "compositionally biased region",
        "Compositional bias",
    ),
    (
        UniprotFeatureTypeCode::CrossLink,
        "cross_link",
        "cross-link",
        "Cross-link",
    ),
    (
        UniprotFeatureTypeCode::DisulfideBond,
        "disulfide_bond",
        "disulfide bond",
        "Disulfide bond",
    ),
    (
        UniprotFeatureTypeCode::DnaBindingRegion,
        "dna_binding_region",
        "DNA-binding region",
        "DNA binding",
    ),
    (UniprotFeatureTypeCode::Domain, "domain", "domain", "Domain"),
    (
        UniprotFeatureTypeCode::GlycosylationSite,
        "glycosylation_site",
        "glycosylation site",
        "Glycosylation",
    ),
    (UniprotFeatureTypeCode::Helix, "helix", "helix", "Helix"),
    (
        UniprotFeatureTypeCode::InitiatorMethionine,
        "initiator_methionine",
        "initiator methionine",
        "Initiator methionine",
    ),
    (
        UniprotFeatureTypeCode::IntramembraneRegion,
        "intramembrane_region",
        "intramembrane region",
        "Intramembrane",
    ),
    (
        UniprotFeatureTypeCode::LipidMoietyBindingRegion,
        "lipid_moiety_binding_region",
        "lipid moiety-binding region",
        "Lipidation",
    ),
    (
        UniprotFeatureTypeCode::ModifiedResidue,
        "modified_residue",
        "modified residue",
        "Modified residue",
    ),
    (
        UniprotFeatureTypeCode::MutagenesisSite,
        "mutagenesis_site",
        "mutagenesis site",
        "Mutagenesis",
    ),
    (
        UniprotFeatureTypeCode::NonConsecutiveResidues,
        "non_consecutive_residues",
        "non-consecutive residues",
        "Non-adjacent residues",
    ),
    (
        UniprotFeatureTypeCode::NonStandardAminoAcid,
        "non_standard_amino_acid",
        "non-standard amino acid",
        "Non-standard residue",
    ),
    (
        UniprotFeatureTypeCode::NonTerminalResidue,
        "non_terminal_residue",
        "non-terminal residue",
        "Non-terminal residue",
    ),
    (
        UniprotFeatureTypeCode::Peptide,
        "peptide",
        "peptide",
        "Peptide",
    ),
    (
        UniprotFeatureTypeCode::Propeptide,
        "propeptide",
        "propeptide",
        "Propeptide",
    ),
    (
        UniprotFeatureTypeCode::RegionOfInterest,
        "region_of_interest",
        "region of interest",
        "Region",
    ),
    (UniprotFeatureTypeCode::Repeat, "repeat", "repeat", "Repeat"),
    (
        UniprotFeatureTypeCode::SequenceConflict,
        "sequence_conflict",
        "sequence conflict",
        "Sequence conflict",
    ),
    (
        UniprotFeatureTypeCode::SequenceVariant,
        "sequence_variant",
        "sequence variant",
        "Natural variant",
    ),
    (
        UniprotFeatureTypeCode::ShortSequenceMotif,
        "short_sequence_motif",
        "short sequence motif",
        "Motif",
    ),
    (
        UniprotFeatureTypeCode::SignalPeptide,
        "signal_peptide",
        "signal peptide",
        "Signal",
    ),
    (UniprotFeatureTypeCode::Site, "site", "site", "Site"),
    (
        UniprotFeatureTypeCode::SpliceVariant,
        "splice_variant",
        "splice variant",
        "Alternative sequence",
    ),
    (
        UniprotFeatureTypeCode::Strand,
        "strand",
        "strand",
        "Beta strand",
    ),
    (
        UniprotFeatureTypeCode::TopologicalDomain,
        "topological_domain",
        "topological domain",
        "Topological domain",
    ),
    (
        UniprotFeatureTypeCode::TransitPeptide,
        "transit_peptide",
        "transit peptide",
        "Transit peptide",
    ),
    (
        UniprotFeatureTypeCode::TransmembraneRegion,
        "transmembrane_region",
        "transmembrane region",
        "Transmembrane",
    ),
    (UniprotFeatureTypeCode::Turn, "turn", "turn", "Turn"),
    (
        UniprotFeatureTypeCode::UnsureResidue,
        "unsure_residue",
        "unsure residue",
        "Sequence uncertainty",
    ),
    (
        UniprotFeatureTypeCode::ZincFingerRegion,
        "zinc_finger_region",
        "zinc finger region",
        "Zinc finger",
    ),
];

#[test]
fn unchanged_existing_isoform_statuses_serialize_identically()
-> Result<(), Box<dyn std::error::Error>> {
    for (variant, expected) in [
        (ProteinIsoformStatus::Displayed, "Displayed"),
        (ProteinIsoformStatus::Described, "Described"),
        (ProteinIsoformStatus::External, "External"),
    ] {
        assert_eq!(
            serde_json::to_value(&variant)?,
            json!(expected),
            "existing isoform status {expected} serializes identically"
        );
        let parsed: ProteinIsoformStatus = serde_json::from_value(json!(expected))?;
        assert_eq!(
            parsed, variant,
            "existing isoform status {expected} deserializes to the same variant"
        );
        let wire = json!({
            "ids": ["Q13705-1"],
            "sequence_status": expected,
            "direct_sequence": "not_checked"
        });
        let isoform: ProteinIsoform = serde_json::from_value(wire.clone())?;
        assert_eq!(
            serde_json::to_value(&isoform)?,
            wire,
            "ProteinIsoform with {expected} round-trips identically"
        );
    }
    Ok(())
}

#[test]
fn unchanged_uniprot_feature_with_empty_codings_round_trips()
-> Result<(), Box<dyn std::error::Error>> {
    let wire = json!({
        "protein": "P51587",
        "span": {"start": {"min": 0, "max": 0}, "end": {"min": 3418, "max": 3418}},
        "kind": {"label": "Chain"}
    });
    let feature: UniProtFeature = serde_json::from_value(wire.clone())?;
    assert!(
        feature.kind.codings.is_empty(),
        "empty codings stay empty on UniProtFeature.kind"
    );
    assert_eq!(
        serde_json::to_value(&feature)?,
        wire,
        "UniProtFeature with omitted codings round-trips identically"
    );

    let explicit = json!({
        "protein": "P51587",
        "span": {"start": {"min": 0, "max": 0}, "end": {"min": 3418, "max": 3418}},
        "kind": {"label": "Chain", "codings": []}
    });
    let parsed: UniProtFeature = serde_json::from_value(explicit)?;
    assert_eq!(
        serde_json::to_value(&parsed)?,
        wire,
        "explicit empty codings serialize identically to omitted codings"
    );
    Ok(())
}

#[test]
fn not_described_and_future_isoform_statuses_stay_on_sequence_status()
-> Result<(), Box<dyn std::error::Error>> {
    let not_described = json!({
        "ids": ["Q13705-2"],
        "sequence_status": "Not described",
        "direct_sequence": "not_available"
    });
    let parsed: ProteinIsoform = serde_json::from_value(not_described.clone())?;
    assert_eq!(
        parsed.sequence_status,
        Some(ProteinIsoformStatus::NotDescribed),
        "Not described deserializes into ProteinIsoformStatus::NotDescribed"
    );
    assert_eq!(
        serde_json::to_value(&parsed)?,
        not_described,
        "Not described round-trips on ProteinIsoform"
    );

    for (xml, expected) in [
        ("displayed", ProteinIsoformStatus::Displayed),
        ("described", ProteinIsoformStatus::Described),
        ("external", ProteinIsoformStatus::External),
        ("not described", ProteinIsoformStatus::NotDescribed),
    ] {
        let mapped = ProteinIsoformStatus::from_xml_label(xml);
        assert_eq!(mapped, expected, "XML label {xml} maps to {expected:?}");
        assert!(!mapped.is_unknown(), "XML label {xml} is known");
    }

    for future in ["Inferred", "inferred"] {
        let from_xml = ProteinIsoformStatus::from_xml_label(future);
        assert_eq!(
            from_xml,
            ProteinIsoformStatus::Unknown(SourceText::from(future)),
            "from_xml_label keeps future status {future} verbatim"
        );
        assert!(from_xml.is_unknown(), "future status {future} is unknown");
        assert_eq!(from_xml.as_str(), future, "as_str keeps {future} verbatim");

        let wire = json!({
            "ids": ["Q13705-9"],
            "sequence_status": future,
            "direct_sequence": "not_checked"
        });
        let isoform: ProteinIsoform = serde_json::from_value(wire.clone())?;
        assert_eq!(
            isoform.sequence_status,
            Some(ProteinIsoformStatus::Unknown(SourceText::from(future))),
            "future status {future} stays in sequence_status::Unknown"
        );
        assert_eq!(
            serde_json::to_value(&isoform)?,
            wire,
            "future status {future} round-trips unchanged"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn protein_isoform_schema_drops_unlisted_status_and_accepts_future()
-> Result<(), Box<dyn std::error::Error>> {
    let isoform_schema = schemars::schema_for!(ProteinIsoform).to_value();
    let props = isoform_schema
        .get("properties")
        .and_then(Value::as_object)
        .ok_or("ProteinIsoform schema must have properties")?;
    assert!(
        !props.contains_key("unlisted_sequence_status"),
        "unlisted_sequence_status must be removed from ProteinIsoform schema"
    );
    let validator = jsonschema::validator_for(&isoform_schema)?;
    for status in [
        "Displayed",
        "Described",
        "External",
        "Not described",
        "Inferred",
    ] {
        let sample = json!({
            "ids": ["Q13705-2"],
            "sequence_status": status,
            "direct_sequence": "not_checked"
        });
        assert!(
            validator.is_valid(&sample),
            "ProteinIsoform schema must accept sequence_status {status}"
        );
    }
    Ok(())
}

#[test]
fn all_36_uniprot_feature_types_parse_xml_json_and_framework_codes()
-> Result<(), Box<dyn std::error::Error>> {
    for (variant, code, xml_label, json_label) in ALL_FEATURE_TYPES {
        assert_eq!(variant.code(), code, "code matches for {variant:?}");
        assert_eq!(
            UniprotFeatureTypeCode::from_xml_label(xml_label),
            Some(variant),
            "XML label {xml_label} maps to {variant:?}"
        );
        assert_eq!(
            UniprotFeatureTypeCode::from_json_label(json_label),
            Some(variant),
            "JSON label {json_label} maps to {variant:?}"
        );
        let coding = FrameworkCode::from_system_code("uniprot_feature_type", code)?;
        assert_eq!(
            coding,
            FrameworkCode::UniprotFeatureType(variant),
            "from_system_code resolves {code} to {variant:?}"
        );
        assert_eq!(
            coding.system(),
            "uniprot_feature_type",
            "system is uniprot_feature_type for {code}"
        );
        assert_eq!(coding.code(), code, "coding.code() matches {code}");
        let wire = json!({"system": "uniprot_feature_type", "code": code});
        assert_eq!(
            serde_json::to_value(coding)?,
            wire,
            "FrameworkCode serializes {code}"
        );
        assert_eq!(
            serde_json::from_value::<FrameworkCode>(wire)?,
            coding,
            "FrameworkCode deserializes {code}"
        );
    }
    Ok(())
}

#[test]
fn p51587_json_feature_types_parse_and_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    // All 12 JSON feature types present on P51587.json (BRCA2).
    for (json_label, expected) in [
        ("Beta strand", UniprotFeatureTypeCode::Strand),
        ("Chain", UniprotFeatureTypeCode::Chain),
        (
            "Compositional bias",
            UniprotFeatureTypeCode::CompositionallyBiasedRegion,
        ),
        ("Helix", UniprotFeatureTypeCode::Helix),
        ("Modified residue", UniprotFeatureTypeCode::ModifiedResidue),
        ("Motif", UniprotFeatureTypeCode::ShortSequenceMotif),
        ("Mutagenesis", UniprotFeatureTypeCode::MutagenesisSite),
        ("Natural variant", UniprotFeatureTypeCode::SequenceVariant),
        ("Region", UniprotFeatureTypeCode::RegionOfInterest),
        ("Repeat", UniprotFeatureTypeCode::Repeat),
        (
            "Sequence conflict",
            UniprotFeatureTypeCode::SequenceConflict,
        ),
        ("Turn", UniprotFeatureTypeCode::Turn),
    ] {
        assert_eq!(
            UniprotFeatureTypeCode::from_json_label(json_label),
            Some(expected),
            "P51587 JSON feature type {json_label} maps to {expected:?}"
        );
        let wire = json!({
            "protein": "P51587",
            "span": {"start": {"min": 0, "max": 0}, "end": {"min": 10, "max": 10}},
            "kind": {
                "label": json_label,
                "codings": [{"system": "uniprot_feature_type", "code": expected.code()}]
            }
        });
        let feature: UniProtFeature = serde_json::from_value(wire.clone())?;
        assert_eq!(
            feature.kind.codings.as_ref(),
            &[FrameworkCode::UniprotFeatureType(expected)],
            "UniProtFeature keeps coding for {json_label}"
        );
        assert_eq!(
            serde_json::to_value(&feature)?,
            wire,
            "coded UniProtFeature round-trips for {json_label}"
        );
    }
    Ok(())
}

#[test]
fn future_feature_label_stays_uncoded_on_uniprot_feature() -> Result<(), Box<dyn std::error::Error>>
{
    for unknown in ["synthetic feature", "Signal peptide", "Domain [FT]"] {
        assert_eq!(
            UniprotFeatureTypeCode::from_xml_label(unknown),
            None,
            "from_xml_label returns None for {unknown}"
        );
        assert_eq!(
            UniprotFeatureTypeCode::from_json_label(unknown),
            None,
            "from_json_label returns None for {unknown}"
        );
    }
    assert!(
        FrameworkCode::from_system_code("uniprot_feature_type", "synthetic_feature").is_err(),
        "unknown UniProt feature type code is refused"
    );

    let future_feature = json!({
        "protein": "P51587",
        "span": {"start": {"min": 0, "max": 0}, "end": {"min": 10, "max": 10}},
        "kind": {"label": "synthetic feature"}
    });
    let parsed: UniProtFeature = serde_json::from_value(future_feature.clone())?;
    assert_eq!(
        parsed.kind.label.as_str(),
        "synthetic feature",
        "future feature type keeps its label"
    );
    assert!(
        parsed.kind.codings.is_empty(),
        "future feature type leaves codings empty"
    );
    assert_eq!(
        serde_json::to_value(&parsed)?,
        future_feature,
        "future feature type round-trips unchanged"
    );
    Ok(())
}
