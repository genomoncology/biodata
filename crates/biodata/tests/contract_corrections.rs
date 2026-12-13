//! Each record writes a field once, a build agrees with the assembly its source states, no
//! published syntax lacks a checked form, and a schema refuses what its reader refuses.
#![cfg(feature = "schema")]
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

type Check = Result<(), Box<dyn std::error::Error>>;

fn schema_accepts<T: JsonSchema>(wire: &Value) -> Result<bool, Box<dyn std::error::Error>> {
    let schema = schemars::schema_for!(T).to_value();
    Ok(jsonschema::validator_for(&schema)?.is_valid(wire))
}

fn both_accept<T: DeserializeOwned + JsonSchema>(wire: Value) -> Check {
    assert!(schema_accepts::<T>(&wire)?, "the schema accepts {wire}");
    serde_json::from_value::<T>(wire)?;
    Ok(())
}

fn both_refuse<T: DeserializeOwned + JsonSchema>(wire: Value) -> Check {
    assert!(!schema_accepts::<T>(&wire)?, "the schema refuses {wire}");
    assert!(
        serde_json::from_value::<T>(wire.clone()).is_err(),
        "the reader refuses {wire}"
    );
    Ok(())
}

#[test]
fn structured_eligibility_writes_its_unlisted_sex_once() -> Check {
    let wire = json!({
        "unlisted_sex": "SYNTHETIC_SEX",
        "minimum_age_number": {"value": 18.0, "unit": "Years"}
    });
    both_accept::<biodata::TrialStructuredEligibility>(wire.clone())?;
    let value: biodata::TrialStructuredEligibility = serde_json::from_value(wire.clone())?;
    assert_eq!(
        value.eligibility.unlisted_sex.as_deref(),
        Some("SYNTHETIC_SEX"),
        "the shared eligibility holds the unlisted sex"
    );
    let raw = serde_json::to_string(&value)?;
    assert_eq!(
        raw.matches("\"unlisted_sex\"").count(),
        1,
        "one key on the wire: {raw}"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&raw)?,
        wire,
        "reads back as written"
    );
    Ok(())
}

fn representation(build: &Value, assembly: &Value) -> Value {
    json!({
        "source": "synthetic",
        "expression": {"syntax": "hgvs.g", "value": "NC_000001.10:g.1000C>T"},
        "build": build,
        "assembly": assembly
    })
}

#[test]
fn representation_refuses_a_build_that_disagrees_with_a_known_stated_assembly() -> Check {
    for (build, assembly) in [
        ("GRCh37", "GRCh38"),
        ("GRCh38", "GRCh37"),
        ("GRCh37", "NCBI36"),
        ("GRCh38", "NCBI36"),
    ] {
        both_refuse::<biodata::Representation>(representation(&json!(build), &json!(assembly)))?;
    }
    for (build, assembly) in [
        (json!("GRCh37"), json!("GRCh37")),
        (json!("GRCh38"), json!("GRCh38")),
        (json!("GRCh37"), json!("synthetic assembly")),
        (json!(null), json!("NCBI36")),
        (json!("GRCh38"), json!(null)),
    ] {
        both_accept::<biodata::Representation>(representation(&build, &assembly))?;
    }
    Ok(())
}

#[test]
fn the_constructor_and_setter_refuse_the_same_disagreement() -> Check {
    use biodata::{Build, Expression, ReferenceAssembly, Representation, Text};
    let expression = Expression::hgvs(Text::new("NC_000001.10:g.1000C>T")?)?;
    let source = Text::new("synthetic")?;
    let refused = Representation::new(
        source.clone(),
        expression.clone(),
        Some(Build::GRCh37),
        Some(ReferenceAssembly::GRCh38),
        None,
    )
    .err()
    .map(|error| error.code());
    assert_eq!(
        refused,
        Some("representation.build.mismatch"),
        "the constructor refuses"
    );
    let mut value = Representation::new(
        source,
        expression,
        Some(Build::GRCh37),
        Some(ReferenceAssembly::GRCh37),
        None,
    )?;
    assert!(
        value
            .set_placement(Some(Build::GRCh37), Some(ReferenceAssembly::Ncbi36))
            .is_err(),
        "the setter refuses"
    );
    assert_eq!(
        value.build(),
        Some(Build::GRCh37),
        "a refusal changes nothing"
    );
    assert_eq!(
        value.assembly(),
        Some(&ReferenceAssembly::GRCh37),
        "a refusal changes nothing"
    );
    Ok(())
}

#[test]
fn a_stated_assembly_never_implies_a_build() -> Check {
    for assembly in ["GRCh37", "synthetic assembly"] {
        let value: biodata::Representation =
            serde_json::from_value(representation(&json!(null), &json!(assembly)))?;
        let wire = serde_json::to_value(value)?;
        assert!(wire.get("build").is_none(), "no build is inferred: {wire}");
    }
    Ok(())
}

#[test]
fn karyotype_text_is_unchecked_notation_through_every_entry_point() -> Check {
    both_refuse::<biodata::Expression>(json!({"syntax": "iscn", "value": "46,XX"}))?;
    assert!(
        "iscn".parse::<biodata::ExpressionSyntax>().is_err(),
        "no checked syntax names ISCN"
    );
    let variant =
        json!({"unchecked_representations": [{"source": "synthetic", "notation": "46,XX"}]});
    both_accept::<biodata::Variant>(variant.clone())?;
    let value: biodata::Variant = serde_json::from_value(variant.clone())?;
    assert_eq!(
        serde_json::to_value(value)?,
        variant,
        "the text is kept as written"
    );
    Ok(())
}

fn with_extra(mut wire: Value) -> Value {
    if let Some(object) = wire.as_object_mut() {
        object.insert("synthetic_extra".into(), json!(true));
    }
    wire
}

fn strict<T: DeserializeOwned + JsonSchema>(wire: &Value) -> Check {
    both_accept::<T>(wire.clone())?;
    both_refuse::<T>(with_extra(wire.clone()))
}

#[test]
fn strict_readers_and_their_schemas_refuse_the_same_extra_property() -> Check {
    let gene = json!({"label": "SYNTH1"});
    let consequence = json!({
        "transcript": "NM_000001.1",
        "consequences": [{"system": "so", "code": "SO:0001583"}],
        "attribution": {"source": "synthetic source"}
    });
    strict::<biodata::TranscriptConsequence>(&consequence)?;
    strict::<biodata::ProteinSite>(&json!({"gene": gene, "position": 1}))?;
    strict::<biodata::GeneRef>(&gene)?;
    strict::<biodata::Region>(&json!({"kind": "exon", "number": 1, "total": 2}))?;
    strict::<biodata::vcf::Site>(&json!({
        "chromosome": "chr1",
        "position": 10,
        "reference": "A",
        "alternates": ["T"]
    }))?;
    // Embedded copies refuse it too.
    both_refuse::<biodata::ProteinSite>(json!({"gene": with_extra(gene.clone()), "position": 1}))?;
    let mut embedded = consequence;
    embedded["gene"] = with_extra(gene);
    embedded["region"] = with_extra(json!({"kind": "exon", "number": 1, "total": 2}));
    both_refuse::<biodata::TranscriptConsequence>(embedded)?;
    Ok(())
}
