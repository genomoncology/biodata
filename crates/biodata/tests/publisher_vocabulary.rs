//! A publisher's stated assembly and an unparsed published notation are kept as text.
//! Every value here is synthetic.
use biodata::{
    Expression, ReferenceAssembly, Text, UncheckedNotation, UncheckedRepresentation, Variant,
};

#[test]
fn listed_assemblies_read_as_known_values() {
    for (text, known) in [
        ("GRCh38", ReferenceAssembly::GRCh38),
        ("GRCh37", ReferenceAssembly::GRCh37),
        ("NCBI36", ReferenceAssembly::Ncbi36),
    ] {
        let read: ReferenceAssembly = serde_json::from_str(&format!("\"{text}\"")).unwrap();
        assert_eq!(read, known);
        assert!(!read.is_unknown());
        assert_eq!(serde_json::to_string(&read).unwrap(), format!("\"{text}\""));
    }
}

#[test]
fn an_unknown_assembly_round_trips_unchanged() {
    let text = "\" synthetic assembly 99 \"";
    let read: ReferenceAssembly = serde_json::from_str(text).unwrap();
    assert!(read.is_unknown());
    assert_eq!(read.as_str(), " synthetic assembly 99 ");
    assert_eq!(serde_json::to_string(&read).unwrap(), text);
}

#[test]
fn a_genbank_notation_is_kept_as_text_and_is_not_an_expression() {
    let written = "CM000001.1:g.1000C>T";
    assert!(Expression::hgvs(Text::new(written).unwrap()).is_err());
    let notation = UncheckedNotation::from(written);
    assert_eq!(notation.as_str(), written);
    assert_eq!(
        serde_json::to_string(&notation).unwrap(),
        format!("\"{written}\"")
    );
}

#[test]
fn a_variant_keeps_stated_assemblies_and_unchecked_notations() {
    let fixture = r#"{"representations":[{"source":"synthetic","expression":{"syntax":"hgvs.g","value":"NC_000001.10:g.1000C>T"},"assembly":"NCBI36"}],"unchecked_representations":[{"source":"synthetic","notation":"CM000001.1:g.1000C>T","assembly":"NCBI36"},{"source":"synthetic","notation":"CM000001.2:g.2000C>T"}]}"#;
    let variant: Variant = serde_json::from_str(fixture).unwrap();
    assert_eq!(serde_json::to_string(&variant).unwrap(), fixture);
    let [stated] = &*variant.representations else {
        panic!("one representation")
    };
    assert_eq!(stated.build(), None);
    assert_eq!(stated.assembly(), Some(&ReferenceAssembly::Ncbi36));
    let [first, second] = &*variant.unchecked_representations else {
        panic!("two unchecked notations")
    };
    assert_eq!(
        first,
        &UncheckedRepresentation {
            source: Text::new("synthetic").unwrap(),
            notation: UncheckedNotation::from("CM000001.1:g.1000C>T"),
            assembly: Some(ReferenceAssembly::Ncbi36),
        }
    );
    assert_eq!(second.assembly, None);
}

#[test]
fn closed_vocabularies_keep_unlisted_publisher_values_beside_them() {
    let cases = [
        serde_json::to_value(
            serde_json::from_str::<biodata::TrialLocation>(
                r#"{"unlisted_status":"SYNTHETIC_STATUS"}"#,
            )
            .unwrap(),
        ),
        serde_json::to_value(
            serde_json::from_str::<biodata::TrialContact>(r#"{"unlisted_role":"SYNTHETIC_ROLE"}"#)
                .unwrap(),
        ),
        serde_json::to_value(
            serde_json::from_str::<biodata::TrialOfficial>(r#"{"unlisted_role":"SYNTHETIC_ROLE"}"#)
                .unwrap(),
        ),
        serde_json::to_value(
            serde_json::from_str::<biodata::TrialReference>(
                r#"{"unlisted_kind":"SYNTHETIC_KIND"}"#,
            )
            .unwrap(),
        ),
    ];
    for case in cases {
        let value = case.unwrap();
        let object = value.as_object().unwrap();
        assert_eq!(
            object.len(),
            1,
            "only the unlisted value is written: {value}"
        );
        assert!(object.keys().all(|key| key.starts_with("unlisted_")));
    }
}
