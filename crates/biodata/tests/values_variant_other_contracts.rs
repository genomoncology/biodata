//! Hotspot, COSMIC-shaped, predictor context, AlphaGenome and VCF site contracts, from synthetic values.
use biodata::{
    AlphaGenomeNonfiniteKind, AlphaGenomeScalar, AlphaGenomeStrand, AlphaGenomeTrack, CosmicRecord,
    vcf::Site,
};
use serde_json::json;
type Check = Result<(), Box<dyn std::error::Error>>;

#[test]
fn alphagenome_scalars_keep_nonfinite_values_named() -> Check {
    let cases = [
        (f32::NAN, json!({"kind": "nan"})),
        (f32::INFINITY, json!({"kind": "positive-infinity"})),
        (f32::NEG_INFINITY, json!({"kind": "negative-infinity"})),
        (0.5, json!(0.5)),
    ];
    for (value, expected) in cases {
        let scalar = AlphaGenomeScalar::from_float32(value)?;
        assert_eq!(serde_json::to_value(scalar)?, expected);
        assert_eq!(
            serde_json::from_value::<AlphaGenomeScalar>(expected)?,
            scalar
        );
    }
    assert_eq!(
        AlphaGenomeScalar::from_float32(f32::NAN)?,
        AlphaGenomeScalar::Nonfinite {
            kind: AlphaGenomeNonfiniteKind::Nan
        }
    );
    Ok(())
}

#[test]
fn alphagenome_track_keeps_a_strand_number_outside_the_list() -> Check {
    let unlisted: AlphaGenomeTrack =
        serde_json::from_value(json!({"name": "synthetic track", "unlisted_strand": 99}))?;
    assert_eq!(unlisted.strand, None);
    assert_eq!(unlisted.unlisted_strand, Some(99));
    assert_eq!(
        serde_json::to_value(&unlisted)?,
        json!({"name": "synthetic track", "unlisted_strand": 99})
    );
    let listed: AlphaGenomeTrack =
        serde_json::from_value(json!({"name": "synthetic track", "strand": "STRAND_NEGATIVE"}))?;
    assert_eq!(listed.strand, Some(AlphaGenomeStrand::Negative));
    assert!(
        serde_json::from_value::<AlphaGenomeTrack>(
            json!({"name": "synthetic track", "strand": "STRAND_SIDEWAYS"})
        )
        .is_err(),
        "a typed strand holds only listed spellings; others arrive as numbers"
    );
    Ok(())
}

#[test]
fn alphagenome_track_keeps_an_ontology_term_whose_vocabulary_is_outside_the_list() -> Check {
    let reply = json!({
        "name": "synthetic track",
        "unlisted_ontology_namespace": 99,
        "unlisted_ontology_id": 7
    });
    let unlisted: AlphaGenomeTrack = serde_json::from_value(reply.clone())?;
    assert_eq!(unlisted.ontology_term, None);
    assert_eq!(serde_json::to_value(&unlisted)?, reply);
    assert!(
        serde_json::from_value::<AlphaGenomeTrack>(
            json!({"name": "synthetic track", "ontology_term": {"id": 7}})
        )
        .is_err(),
        "an ontology identifier always names its vocabulary"
    );
    Ok(())
}

#[test]
fn cosmic_shape_holds_a_checked_interval() -> Check {
    let record: CosmicRecord = serde_json::from_value(json!({
        "cosmic_id": "COSM999999",
        "hg19": {"build": "GRCh37", "chromosome": "1", "span": {"start": 9, "end": 10}}
    }))?;
    let interval = record.hg19.ok_or("interval")?;
    assert_eq!((interval.span().start(), interval.span().end()), (9, 10));
    assert!(
        serde_json::from_value::<CosmicRecord>(json!({
            "cosmic_id": "COSM999999",
            "hg19": {"chromosome": "1", "span": {"start": 10, "end": 9}}
        }))
        .is_err(),
        "reversed bounds are refused"
    );
    Ok(())
}

#[test]
fn vcf_site_round_trips_and_refuses_invalid_fields() -> Check {
    let value = json!({"chromosome": "chr1", "position": 10, "id": "synthetic", "reference": "AC", "alternates": ["A", "<DEL>", "."]});
    let site: Site = serde_json::from_value(value.clone())?;
    assert_eq!(site.position().get(), 10);
    assert_eq!(site.alternates().len(), 3);
    assert_eq!(serde_json::to_value(&site)?, value);
    let without_id =
        json!({"chromosome": "chr1", "position": 10, "reference": "A", "alternates": ["T"]});
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<Site>(without_id.clone())?)?,
        without_id
    );
    for invalid in [
        json!({"chromosome": "chr1", "position": 10, "reference": "", "alternates": ["T"]}),
        json!({"chromosome": "chr1", "position": 0, "reference": "A", "alternates": ["T"]}),
        json!({"chromosome": "chr1", "position": 10, "reference": "A", "alternates": [""]}),
        json!({"chromosome": "chr1", "position": 10, "reference": "A", "alternates": ["T"], "extra": 1}),
    ] {
        assert!(serde_json::from_value::<Site>(invalid).is_err());
    }
    Ok(())
}
