//! A transcript reference reads back from JSON as the same value it was written from.
use biodata::{Accession, AccessionBase, TranscriptId, TranscriptReference};
use serde::{Serialize, de::DeserializeOwned};
use std::{fmt::Debug, str::FromStr};

type Check = Result<(), Box<dyn std::error::Error>>;

fn round_trip<T>(value: T) -> Check
where
    T: Serialize + DeserializeOwned + PartialEq + Debug + Copy,
{
    let wire = serde_json::to_value(value)?;
    let again: T = serde_json::from_value(wire.clone())?;
    assert_eq!(again, value, "{wire} reads back as the same value");
    Ok(())
}

macro_rules! transcript_cases {
    ($name:ident, $ty:ty) => {
        #[test]
        fn $name() -> Check {
            let versioned = <$ty>::versioned("NM_000001.1".parse::<Accession>()?)?;
            assert_eq!(
                versioned.accession(),
                Some("NM_000001.1".parse()?),
                "versioned"
            );
            let base = <$ty>::base("NM_000001".parse::<AccessionBase>()?)?;
            assert_eq!(base.accession(), None, "a base has no version");
            let ensembl = <$ty>::versioned("ENST00000000001.2".parse::<Accession>()?)?;
            let lrg_base = <$ty>::base("LRG_199t1".parse::<AccessionBase>()?)?;
            let lrg = <$ty>::versioned("LRG_199t1".parse::<Accession>()?)?;
            assert_eq!(lrg, lrg_base, "an LRG transcript has one form, its base");
            assert_eq!(lrg.accession(), None, "an LRG transcript has no version");
            for value in [versioned, base, ensembl, lrg_base] {
                round_trip(value)?;
                assert_eq!(
                    <$ty>::from_str(&value.to_string()),
                    Ok(value),
                    "{value} reads"
                );
            }
            for text in [
                "NC_000007.14",
                "NP_004324.2",
                "ENSG00000000001",
                "LRG_199",
                "LRG_199p1",
            ] {
                assert_eq!(
                    <$ty>::from_str(text).map_err(|error| error.code()),
                    Err("transcript.reference.invalid"),
                    "{text} is not a transcript"
                );
                assert!(
                    serde_json::from_value::<$ty>(serde_json::json!(text)).is_err(),
                    "the reader refuses {text}"
                );
            }
            assert!(
                <$ty>::versioned("NC_000007.14".parse::<Accession>()?).is_err(),
                "a chromosome accession is refused"
            );
            assert!(
                <$ty>::base("NP_004324".parse::<AccessionBase>()?).is_err(),
                "a protein accession is refused"
            );
            Ok(())
        }
    };
}

transcript_cases!(
    transcript_reference_has_one_state_per_spelling,
    TranscriptReference
);
transcript_cases!(transcript_id_has_one_state_per_spelling, TranscriptId);
