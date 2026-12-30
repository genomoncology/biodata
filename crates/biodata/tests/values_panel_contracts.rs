//! What one version of a test panel looks for, read and written through the public API.
//! Every laboratory, panel, gene and list here is made up and covered by this repository's MIT license.
use biodata::{
    CoordinateError, PanelAlteration, PanelChange, PanelSample, PanelSubject, PanelTarget,
    PanelTargets, PanelVersion, Stated,
};

type Check = Result<(), Box<dyn std::error::Error>>;

const TUMOR: &str = r#"{"stated":["tumor_tissue"]}"#;
const IN_USE: &str = r#"{"from":{"stated":"2031-03"},"until":{"stated":"ongoing"}}"#;

/// One panel document, spelled exactly as the crate writes it.
fn document(in_use: &str, samples: &str, targets: &str) -> String {
    format!(
        concat!(
            r#"{{"laboratory":"Example Laboratory","name":"Example Panel","version":{{"stated":"2"}},"#,
            r#""in_use":{},"samples":{},"#,
            r#""source":{{"document":"Example Panel gene list, revision 2","checked":{{"stated":"2031-04-02"}}}},"#,
            r#""targets":{}}}"#
        ),
        in_use, samples, targets
    )
}
fn listing(targets: &[&str]) -> String {
    document(
        IN_USE,
        TUMOR,
        &format!(r#"{{"listed":[{}]}}"#, targets.join(",")),
    )
}
/// A target that states neither its method nor its detection limit.
fn target(change: &str, subject: &str) -> String {
    by(change, subject, r#""not_stated""#)
}
/// A kind of change is a name, or an object that holds the source's words.
fn by(change: &str, subject: &str, method: &str) -> String {
    let change = if change.starts_with('{') {
        change.to_owned()
    } else {
        format!(r#""{change}""#)
    };
    format!(
        r#"{{"change":{change},"subject":{subject},"method":{method},"detection_limit":"not_stated"}}"#
    )
}
fn gene(extent: &str) -> String {
    format!(r#"{{"gene":{{"gene":{{"label":"SYNA1"}},"extent":{extent}}}}}"#)
}
fn stretch(part: &str, transcript: &str, first: u32, last: u32) -> String {
    format!(
        r#"{{"{part}":{{"gene":{{"label":"SYNA1"}},"transcript":{transcript},"first":{first},"last":{last}}}}}"#
    )
}
fn positions(build: &str, start: u32, end: u32) -> String {
    format!(r#"{{"positions":{{{build}"chromosome":"7","span":{{"start":{start},"end":{end}}}}}}}"#)
}
fn pair(gene: &str, partner: &str) -> String {
    format!(
        r#"{{"rearranged_gene":{{"gene":{{"label":"{gene}"}},"partner":{{"stated":{{"gene":{{"label":"{partner}"}}}}}}}}}}"#
    )
}
fn exact(change: &str, transcript: &str) -> String {
    format!(r#"{{"exact_change":{{"change":"{change}","transcript":{transcript}}}}}"#)
}
fn bands(chromosome: &str, first: &str, last: &str) -> String {
    format!(r#"{{"bands":{{"chromosome":{chromosome},"first":{first},"last":{last}}}}}"#)
}

const BUILD: &str = r#""build":"GRCh38","#;
const NOT_STATED: &str = r#""not_stated""#;
const TRANSCRIPT: &str = r#"{"stated":"NM_000001.1"}"#;
const PROTEIN: &str = r#"{"protein":{"name":"Synthetin A","accession":{"stated":"P12345"}}}"#;
const STAIN: &str = r#"{"stated":{"stain":{"clone":{"stated":"EX-1"}}}}"#;
const LONG_ARM: &str = r#"{"arm":"q"}"#;

/// The document reads, writes back the same bytes, and follows its published schema.
fn keeps(text: &str) -> Result<PanelVersion, Box<dyn std::error::Error>> {
    let panel: PanelVersion =
        serde_json::from_str(text).map_err(|error| format!("{error}: {text}"))?;
    assert_eq!(serde_json::to_string(&panel)?, text, "the same bytes");
    assert!(published(text)?, "the published schema takes {text}");
    Ok(panel)
}
#[cfg(feature = "schema")]
fn published(text: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let (_, schema) = biodata::schema::published()
        .iter()
        .find(|(id, _)| *id == "biodata.panel-version/1")
        .ok_or("the panel schema is published")?;
    Ok(jsonschema::validator_for(&serde_json::from_str(schema)?)?
        .is_valid(&serde_json::from_str(text)?))
}
#[cfg(not(feature = "schema"))]
fn published(_: &str) -> Result<bool, Box<dyn std::error::Error>> {
    Ok(true)
}
fn refuses(text: &str, code: &str) {
    let error = serde_json::from_str::<PanelVersion>(text)
        .map_or_else(|error| error.to_string(), |_| "no refusal".into());
    assert!(
        error.contains(code),
        "expected {code}, got {error:?}: {text}"
    );
}
fn targets(panel: &PanelVersion) -> &[PanelTarget] {
    match panel.targets() {
        PanelTargets::Listed(targets) => targets,
        PanelTargets::NoFixedList | PanelTargets::ListNotStated => &[],
    }
}

#[test]
fn a_long_gene_list_never_says_how_much_of_a_gene_is_read_unless_its_source_does() -> Check {
    let genes: Vec<String> = (1..=600)
        .map(|number| {
            target(
                "small_change",
                &gene(NOT_STATED).replace("SYNA1", &format!("SYNA{number}")),
            )
        })
        .collect();
    let panel = keeps(&listing(
        &genes.iter().map(String::as_str).collect::<Vec<_>>(),
    ))?;
    assert_eq!(targets(&panel).len(), 600, "every gene is kept");
    for target in targets(&panel) {
        let PanelSubject::Gene(gene) = target.subject() else {
            return Err("a gene".into());
        };
        assert_eq!(gene.extent, Stated::NotStated, "never the whole gene");
    }
    // Each statement about how much of the gene is read stays apart from the others.
    let mut read = Vec::new();
    for extent in [
        NOT_STATED,
        r#"{"stated":"whole_gene"}"#,
        r#"{"stated":"coding_exons"}"#,
        r#"{"stated":"coding_exons_and_splice_sites"}"#,
        r#"{"stated":"part_not_named"}"#,
    ] {
        let panel = keeps(&listing(&[&target("small_change", &gene(extent))]))?;
        assert!(!read.contains(&panel), "{extent} is its own statement");
        read.push(panel);
    }
    Ok(())
}

#[test]
fn every_kind_of_subject_reads_and_writes_back_the_same_bytes() -> Check {
    let rows = [
        target("small_change", &stretch("exons", TRANSCRIPT, 2, 4)),
        target("small_change", &stretch("exons", NOT_STATED, 2, 4)),
        target("small_change", &stretch("codons", TRANSCRIPT, 60, 61)),
        target("small_change", &stretch("codons", NOT_STATED, 60, 60)),
        target("small_change", &positions(BUILD, 99, 150)),
        target("small_change", &exact("SYNA1 V60E", NOT_STATED)),
        // One change to the DNA names other bases on another transcript.
        target("small_change", &exact("SYNA1 c.179T>A", TRANSCRIPT)),
        target("small_change", &exact("SYNA1 c.179T>A", NOT_STATED)),
        target(
            "small_change",
            r#"{"gene_part":{"gene":{"label":"SYNA1"},"part":"promoter"}}"#,
        ),
        target(
            "methylation",
            r#"{"gene_part":{"gene":{"label":"SYNA1"},"part":{"other":"first enhancer"}}}"#,
        ),
        target("exon_skipping", &stretch("exons", NOT_STATED, 14, 14)),
        target("rearrangement", &stretch("introns", NOT_STATED, 9, 11)),
        target(
            "rearrangement",
            r#"{"rearranged_gene":{"gene":{"label":"SYNA1"},"partner":{"stated":"any_gene"}}}"#,
        ),
        target(
            "rearrangement",
            r#"{"rearranged_gene":{"gene":{"label":"SYNA1"},"partner":"not_stated"}}"#,
        ),
        target("rearrangement", &pair("SYNA1", "SYNB2")),
        target(
            "chromosome_change",
            &bands(r#"{"autosome":5}"#, LONG_ARM, LONG_ARM),
        ),
        target(
            "copy_loss",
            &bands(
                r#""x""#,
                r#"{"band":["p",{"region":2,"band":1}]}"#,
                r#"{"band":["p",{"region":1,"band":1,"sub":4}]}"#,
            ),
        ),
        target("genotype", &exact("SYNA1 *2 allele", NOT_STATED)),
        target("genotype", &exact("HLA-B*57:01", NOT_STATED)),
        target(
            "whole_sample_score",
            r#"{"score":"tumor_mutational_burden"}"#,
        ),
        target(
            "whole_sample_score",
            r#"{"score":{"other":"example instability score"}}"#,
        ),
        by("expression", PROTEIN, STAIN),
        by("small_change", &exact("SYNA1 V60E", NOT_STATED), STAIN),
        by(
            "expression",
            r#"{"protein":{"name":"Synthetin A","accession":"not_stated"}}"#,
            r#"{"stated":{"stain":{"clone":"not_stated"}}}"#,
        ),
        by(
            "small_change",
            &gene(NOT_STATED),
            r#"{"stated":{"other":"example assay"}}"#,
        ),
        by(
            "small_change",
            &gene(NOT_STATED),
            r#"{"stated":"sequencing"}"#,
        )
        .replace(
            r#""detection_limit":"not_stated""#,
            r#""detection_limit":{"stated":0.05}"#,
        ),
    ];
    for row in &rows {
        keeps(&listing(&[row]))?;
    }
    // Together they are one panel, so no two of them are the same target.
    let panel = keeps(&listing(
        &rows.iter().map(String::as_str).collect::<Vec<_>>(),
    ))?;
    assert_eq!(targets(&panel).len(), rows.len(), "no target is lost");
    Ok(())
}

#[test]
fn copy_gains_alone_differ_from_losses_and_from_an_unstated_direction() -> Check {
    let read = |change| keeps(&listing(&[&target(change, &gene(NOT_STATED))]));
    let gains = read("copy_gain")?;
    assert_ne!(gains, read("copy_loss")?, "gains say nothing about losses");
    assert_ne!(
        gains,
        read("copy_number_direction_not_stated")?,
        "nor is the direction guessed"
    );
    refuses(
        &listing(&[&target("copy_number", &gene(NOT_STATED))]),
        "unknown variant",
    );
    Ok(())
}

#[test]
fn a_test_for_one_class_of_small_change_says_so() -> Check {
    let exon = |number| stretch("exons", NOT_STATED, number, number);
    for (kind, subject) in [
        (
            "internal_tandem_duplication",
            gene(NOT_STATED).replace("SYNA1", "FLT3"),
        ),
        ("small_deletion", exon(19)),
        ("small_insertion", exon(20)),
        (
            r#"{"other":"duplication of the whole domain"}"#,
            gene(NOT_STATED),
        ),
    ] {
        let narrow = target(kind, &subject);
        // Beside a test for all small changes it is a second target, not the same one again.
        let panel = keeps(&listing(&[&narrow, &target("small_change", &subject)]))?;
        assert_eq!(targets(&panel).len(), 2, "{kind} is its own statement");
        refuses(&listing(&[&narrow, &narrow]), "panel.target.duplicate");
    }
    // Two other kinds are told apart by their words.
    let other = |words: &str| target(&format!(r#"{{"other":"{words}"}}"#), &gene(NOT_STATED));
    keeps(&listing(&[
        &other("repeat length"),
        &other("mobile element"),
    ]))?;
    refuses(&on("other", &gene(NOT_STATED)), "invalid type");
    Ok(())
}

#[test]
fn a_fusion_read_in_dna_and_in_rna_is_two_targets() -> Check {
    let read = |method: &str| {
        by(
            "rearrangement",
            &pair("SYNA1", "SYNB2"),
            &format!(r#"{{"stated":"{method}"}}"#),
        )
    };
    let (dna, rna) = (read("dna_sequencing"), read("rna_sequencing"));
    // A source that does not say which is read is a third statement.
    let panel = keeps(&listing(&[&dna, &rna, &read("sequencing")]))?;
    assert_eq!(targets(&panel).len(), 3, "each reading is kept");
    refuses(&listing(&[&dna, &rna, &dna]), "panel.target.duplicate");
    Ok(())
}

#[test]
fn an_exact_change_is_biodatas_alteration_and_never_a_group_of_changes() -> Check {
    for text in [
        "SYNA1 V60E",
        "SYNA1 c.179T>A",
        "SYNA1 E20_A24del",
        "SYNA1 V60*",
        "SYNA1 V60Gfs*12",
        "SYNA1 M1ext-5",
        "SYNA1 c.100+1G>A",
        "SYNA1 c.100_101insACG",
        "SYNA1 c.52CAG[20]",
        "SYNA1 V60E c.179T>A",
        "SYNA1 V7 Splice Variant",
        "SYNA1 *2 allele",
        "HLA-B*57:01",
        "HLA-B*57", // a named group of alleles, which a test may look for as one
    ] {
        assert_eq!(
            text.parse::<PanelAlteration>()?.to_string(),
            text,
            "canonical text"
        );
    }
    for text in [
        "SYNA1 p.V60E",               // another spelling of a change
        "SYNA1 V60",                  // a codon
        "SYNA1.2 V60E",               // a protein form, which the schema has no place for
        "SYNA1 Amplification",        // a kind of change on a whole gene
        "SYNA1 Exon 14 Skipping",     // a kind of change on an exon
        "SYNA1 V60E (somatic)",       // the sample, not the target, speaks for origin
        "SYNA1 V60=",                 // no change
        "SYNA1 c.(10_12)_(20_22)del", // uncertain ends
        "MSI-High",                   // a result for the whole sample
        "SYNA1 V60X",                 // an unknown residue
        "SYNA1 X60E",
        "SYNA1 V60B", // one of two residues
        "SYNA1 E20_A24delinsX",
        "SYNA1 E20_X24del",
        "SYNA1 E20_A21insGX",
        "SYNA1 V60Xfs*12",
        "SYNA1 c.179T>N", // an unknown base, or one of several
        "SYNA1 c.179R>A",
        "SYNA1 c.100_101insN",
        "SYNA1 c.52CAN[20]",
        "SYNA1 c.52_54[20]",
        "SYNA1 c.100_102delinsACY",
        "SYNA1 c.100delN",
        "SYNA1 V60E c.179T>N",
        "SYNA1 V60fs", // any shift of the frame at a codon
        "SYNA1 V60Gfs",
        "SYNA1 V60fs*12",
        "SYNA1 V60Gfs*?",
        "SYNA1 *110Qext*?",
        "SYNA1 V60V", // no change to the protein
        "SYNA1 c.179T>T",
        "SYNA1 *1/*2", // a person's result, where a test looks for each allele
    ] {
        assert!(
            text.parse::<PanelAlteration>().is_err(),
            "{text} is not one exact change"
        );
    }
    Ok(())
}

#[test]
fn panels_alike_in_all_but_the_sample_stay_apart() -> Check {
    let read = |samples| {
        keeps(&document(
            IN_USE,
            samples,
            &format!(
                r#"{{"listed":[{}]}}"#,
                target("small_change", &gene(NOT_STATED))
            ),
        ))
    };
    let tumor = read(TUMOR)?;
    let inherited = read(r#"{"stated":["inherited"]}"#)?;
    assert_ne!(
        tumor, inherited,
        "a panel run on one sample does not speak for another"
    );
    assert_eq!(
        targets(&tumor),
        targets(&inherited),
        "their targets are alike"
    );
    assert_eq!(
        inherited.samples().stated().map(|samples| &**samples),
        Some([PanelSample::Inherited].as_slice()),
        "the sample is stated"
    );
    read(r#"{"stated":["tumor_dna_in_blood","blood_cancer"]}"#)?;
    // A sample the list does not name is held under its own name, and speaks for nothing else.
    let fluid = read(r#"{"stated":[{"other":"spinal fluid"}]}"#)?;
    assert_ne!(fluid, read(r#"{"stated":[{"other":"urine"}]}"#)?);
    assert_ne!(fluid, tumor);
    read(r#"{"stated":["tumor_tissue",{"other":"lymphoma tissue"}]}"#)?;
    refuses(
        &document(IN_USE, r#"{"stated":["blood"]}"#, r#""no_fixed_list""#),
        "unknown variant",
    );
    Ok(())
}

#[test]
fn a_panel_with_no_fixed_list_or_no_published_list_says_which() -> Check {
    let panel = keeps(&document(IN_USE, TUMOR, r#""no_fixed_list""#))?;
    assert_eq!(
        panel.targets(),
        &PanelTargets::NoFixedList,
        "a statement, not an empty list"
    );
    let unpublished = keeps(&document(IN_USE, TUMOR, r#""list_not_stated""#))?;
    assert_ne!(
        unpublished, panel,
        "a list the source does not give is not a panel without one"
    );
    refuses(
        &document(IN_USE, TUMOR, r#"{"listed":[]}"#),
        "panel.targets.empty",
    );
    Ok(())
}

#[test]
fn a_part_the_source_leaves_out_says_so_and_a_missing_part_is_refused() -> Check {
    let all = document(
        r#"{"from":"not_stated","until":"not_stated"}"#,
        NOT_STATED,
        &format!(
            r#"{{"listed":[{}]}}"#,
            target("small_change", &stretch("exons", NOT_STATED, 2, 4))
        ),
    )
    .replace(r#""version":{"stated":"2"}"#, r#""version":"not_stated""#)
    .replace(
        r#""checked":{"stated":"2031-04-02"}"#,
        r#""checked":"not_stated""#,
    );
    let panel = keeps(&all)?;
    assert_eq!(
        panel.version(),
        &Stated::NotStated,
        "no version is filled in"
    );
    for part in [
        r#""version":"not_stated","#,
        r#""samples":"not_stated","#,
        r#""from":"not_stated","#,
        r#","until":"not_stated""#,
        r#","checked":"not_stated""#,
        r#""transcript":"not_stated","#,
        r#""method":"not_stated","#,
        r#","detection_limit":"not_stated""#,
    ] {
        let without = all.replace(part, "");
        assert_ne!(without, all, "{part} was there");
        refuses(&without, "missing field");
    }
    for (text, part) in [
        (
            target("small_change", &exact("SYNA1 c.179T>A", NOT_STATED)),
            r#","transcript":"not_stated""#,
        ),
        (
            target("small_change", &gene(NOT_STATED)),
            r#","extent":"not_stated""#,
        ),
        (
            by(
                "expression",
                PROTEIN,
                r#"{"stated":{"stain":{"clone":"not_stated"}}}"#,
            ),
            r#""clone":"not_stated""#,
        ),
        (
            target(
                "expression",
                r#"{"protein":{"name":"Synthetin A","accession":"not_stated"}}"#,
            ),
            r#","accession":"not_stated""#,
        ),
        (
            target(
                "rearrangement",
                r#"{"rearranged_gene":{"gene":{"label":"SYNA1"},"partner":"not_stated"}}"#,
            ),
            r#","partner":"not_stated""#,
        ),
    ] {
        keeps(&listing(&[&text]))?;
        refuses(&listing(&[&text.replace(part, "")]), "missing field");
    }
    Ok(())
}

/// Every document that is kept, beside its nearest refused neighbor and the code of the refusal.
fn neighbors(rows: Vec<(String, String, &str)>) -> Check {
    for (valid, refused, code) in rows {
        keeps(&valid)?;
        refuses(&refused, code);
    }
    Ok(())
}
fn on(change: &str, subject: &str) -> String {
    listing(&[&target(change, subject)])
}

#[test]
fn a_kind_of_change_a_subject_and_a_method_must_fit_together() -> Check {
    let place = positions(BUILD, 99, 150);
    let protein_change = &exact("SYNA1 V60E", NOT_STATED);
    let coding_change = &exact("SYNA1 c.179T>A", TRANSCRIPT);
    let score = r#"{"score":"microsatellite_instability"}"#;
    let stained = |change, subject| listing(&[&by(change, subject, STAIN)]);
    let rows = vec![
        // A stain reads a protein, or one exact change to it.
        (
            stained("expression", PROTEIN),
            stained("small_change", &place),
        ),
        (
            stained("small_change", protein_change),
            stained("small_change", coding_change),
        ),
        (on("small_change", &place), on("expression", &place)),
        (
            on("rearrangement", &pair("SYNA1", "SYNB2")),
            on("rearrangement", &gene(NOT_STATED)),
        ),
        (
            on("whole_sample_score", score),
            on("whole_sample_score", &gene(NOT_STATED)),
        ),
        (
            on("small_change", protein_change),
            on("copy_gain", protein_change),
        ),
    ];
    neighbors(
        rows.into_iter()
            .map(|(valid, refused)| (valid, refused, "panel.target.mismatch"))
            .collect(),
    )
}

/// Which kind of change may be looked for on which subject.
const FITS: &str = "
    .                                gene coding_exons coding_exons_and_splice_sites exons introns codons protein_change dna_change splice_variant star_allele hla_allele gene_part positions rearranged_gene bands protein score
    small_change                     yes  yes          yes                           yes   yes     yes    yes            yes        -              -           -          yes       yes       -               -     -       -
    internal_tandem_duplication      yes  yes          yes                           yes   yes     yes    -              -          -              -           -          -         yes       -               -     -       -
    small_insertion                  yes  yes          yes                           yes   -       yes    -              -          -              -           -          -         yes       -               -     -       -
    small_deletion                   yes  yes          yes                           yes   -       yes    -              -          -              -           -          -         yes       -               -     -       -
    copy_gain                        yes  yes          yes                           yes   yes     -      -              -          -              -           -          yes       yes       -               yes   -       -
    amplification                    yes  yes          yes                           yes   yes     -      -              -          -              -           -          yes       yes       -               yes   -       -
    copy_loss                        yes  yes          yes                           yes   yes     -      -              -          -              -           -          yes       yes       -               yes   -       -
    copy_number_direction_not_stated yes  yes          yes                           yes   yes     -      -              -          -              -           -          yes       yes       -               yes   -       -
    exon_skipping                    yes  yes          yes                           yes   -       -      -              -          yes            -           -          -         -         -               -     -       -
    rearrangement                    -    -            -                             yes   yes     -      -              -          -              -           -          -         yes       yes             -     -       -
    expression                       yes  yes          yes                           -     -       -      -              -          yes            -           -          -         -         -               -     yes     -
    methylation                      yes  yes          yes                           yes   -       -      -              -          -              -           -          yes       yes       -               yes   -       -
    chromosome_change                -    -            -                             -     -       -      -              -          -              -           -          -         yes       -               yes   -       -
    genotype                         yes  yes          yes                           -     -       -      yes            yes        -              yes         yes        -         yes       -               -     -       -
    whole_sample_score               -    -            -                             -     -       -      -              -          -              -           -          -         -         -               -     -       yes
    other                            yes  yes          yes                           yes   yes     yes    yes            yes        yes            yes         yes        yes       yes       yes             yes   yes     -
";

#[test]
fn every_kind_of_change_fits_the_subjects_the_table_says_and_no_other() -> Check {
    let subject = |name: &str| match name {
        "gene" => Some(gene(NOT_STATED)),
        "coding_exons" | "coding_exons_and_splice_sites" => {
            Some(gene(&format!(r#"{{"stated":"{name}"}}"#)))
        }
        "exons" | "introns" | "codons" => Some(stretch(name, NOT_STATED, 2, 4)),
        "protein_change" => Some(exact("SYNA1 V60E", NOT_STATED)),
        "dna_change" => Some(exact("SYNA1 c.179T>A", TRANSCRIPT)),
        "splice_variant" => Some(exact("SYNA1 V7 Splice Variant", NOT_STATED)),
        "star_allele" => Some(exact("SYNA1 *2 allele", NOT_STATED)),
        "hla_allele" => Some(exact("HLA-B*57:01", NOT_STATED)),
        "gene_part" => Some(r#"{"gene_part":{"gene":{"label":"SYNA1"},"part":"promoter"}}"#.into()),
        "positions" => Some(positions(BUILD, 99, 150)),
        "rearranged_gene" => Some(pair("SYNA1", "SYNB2")),
        "bands" => Some(bands(r#""x""#, LONG_ARM, LONG_ARM)),
        "protein" => Some(PROTEIN.into()),
        "score" => Some(r#"{"score":"tumor_mutational_burden"}"#.into()),
        _ => None,
    };
    let mut rows = FITS.lines().filter(|line| !line.trim().is_empty());
    let subjects = rows
        .next()
        .ok_or("the names of the subjects")?
        .split_whitespace()
        .skip(1)
        .map(|name| subject(name).ok_or(format!("no example of {name}")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut kinds = Vec::new();
    for row in rows {
        let mut cells = row.split_whitespace();
        let kind = cells.next().ok_or("a kind of change")?;
        let answers: Vec<_> = cells.collect();
        assert_eq!(answers.len(), subjects.len(), "{kind} answers for each");
        let written = match kind {
            "other" => r#"{"other":"example change"}"#,
            named => named,
        };
        for (subject, answer) in subjects.iter().zip(answers) {
            match answer {
                "yes" => drop(keeps(&on(written, subject))?),
                "-" => refuses(&on(written, subject), "panel.target.mismatch"),
                _ => return Err(format!("{kind}: {answer}").into()),
            }
        }
        kinds.push(kind);
    }
    every_choice_is_in_the_table(&kinds, &subjects)
}
/// A kind or a subject added later must be added to the table.
#[cfg(feature = "schema")]
fn every_choice_is_in_the_table(kinds: &[&str], subjects: &[String]) -> Check {
    let schema = |wanted: &str| -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let (_, text) = biodata::schema::published()
            .iter()
            .find(|(id, _)| *id == wanted)
            .ok_or("a published schema")?;
        Ok(serde_json::from_str(text)?)
    };
    let changes = schema("biodata.panel-change/1")?;
    let named: Vec<_> = changes
        .get("oneOf")
        .and_then(|value| value.as_array())
        .ok_or("the kinds of change")?
        .iter()
        .filter_map(|kind| kind.get("const").or(kind.pointer("/required/0")))
        .filter_map(|name| name.as_str())
        .collect();
    assert_eq!(named, kinds, "every kind has its row");
    let choices = schema("biodata.panel-subject/1")?;
    for choice in choices
        .get("oneOf")
        .and_then(|value| value.as_array())
        .ok_or("the subjects")?
    {
        let name = choice
            .pointer("/required/0")
            .and_then(|value| value.as_str())
            .ok_or("a subject's name")?;
        assert!(
            subjects
                .iter()
                .any(|subject| subject.starts_with(&format!(r#"{{"{name}":"#))),
            "{name} has its column"
        );
    }
    Ok(())
}
#[cfg(not(feature = "schema"))]
fn every_choice_is_in_the_table(_: &[&str], _: &[String]) -> Check {
    Ok(())
}

/// Every kind in the table above, with two that this list doesn't name.
fn kinds() -> Result<Vec<PanelChange>, Box<dyn std::error::Error>> {
    let names = FITS
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| ![".", "other"].contains(name))
        .map(|name| format!(r#""{name}""#));
    let others =
        ["example change", "another change"].map(|text| format!(r#"{{"other":"{text}"}}"#));
    Ok(names
        .chain(others)
        .map(|kind| serde_json::from_str(&kind))
        .collect::<Result<_, _>>()?)
}

/// `specs/kinds-of-change.md` holds each answer. These hold whatever the answers are.
#[test]
fn what_one_kind_includes_and_touches_fits_together_for_every_pair() -> Check {
    let kinds = kinds()?;
    let either = |kind: &PanelChange| {
        matches!(
            kind,
            PanelChange::CopyGain | PanelChange::Amplification | PanelChange::CopyLoss
        )
    };
    for one in &kinds {
        assert!(one.touches(one), "{one:?} touches itself");
        for two in &kinds {
            assert_eq!(one.touches(two), two.touches(one), "{one:?} and {two:?}");
            assert!(!one.includes(two) || one.touches(two), "{one:?}, {two:?}");
            for three in &kinds {
                let all = format!("{one:?}, {two:?}, {three:?}");
                if one.includes(two) {
                    assert!(!two.includes(three) || one.includes(three), "{all}");
                    // A change that is both the second and the third is the first as well.
                    assert!(!two.touches(three) || one.touches(three), "{all}");
                }
                // An unstated direction may be any of the three.
                if *one == PanelChange::CopyNumberDirectionNotStated && either(two) {
                    assert!(!two.touches(three) || one.touches(three), "{all}");
                }
            }
        }
    }
    Ok(())
}

/// The reader refuses the document, and so does its published schema.
fn refused_by_both(text: &str, code: &str) -> Check {
    refuses(text, code);
    assert!(
        cfg!(not(feature = "schema")) || !published(text)?,
        "the published schema refuses {text}"
    );
    Ok(())
}

#[test]
fn nothing_said_about_a_position_is_dropped() -> Check {
    let place = positions(BUILD, 99, 150);
    let read = |place: &str| on("small_change", place);
    keeps(&read(&place))?;
    keeps(&read(&place.replace("}}}", r#"},"strand":"-"}}"#)))?;
    for (more, code) in [
        (r#"},"only_partly_read":true}}"#, "unknown field"),
        (r#","only_partly_read":true}}}"#, "unknown field"),
        (r#"},"strand":null}}"#, "expected value"),
    ] {
        refused_by_both(&read(&place.replace("}}}", more)), code)?;
    }
    refused_by_both(
        &read(&place.replace(BUILD, r#""build":null,"#)),
        "expected value",
    )?;
    refused_by_both(
        &read(&place.replace(BUILD, "")),
        CoordinateError::BuildAbsent.code(),
    )
}

#[test]
fn a_choice_that_holds_more_or_less_than_its_name_allows_is_refused() -> Check {
    let samples = |sample: &str| {
        document(
            IN_USE,
            &format!(r#"{{"stated":[{sample}]}}"#),
            r#""no_fixed_list""#,
        )
    };
    keeps(&samples(r#"{"other":"urine"}"#))?;
    for sample in [
        r#"{"tumor_tissue":true}"#,
        r#"{"other":"urine","tumor_tissue":null}"#,
        r#"{"other":null}"#,
        r#""other""#,
        "{}",
        "null",
        "0",
    ] {
        let text = samples(sample);
        assert!(
            serde_json::from_str::<PanelVersion>(&text).is_err()
                && serde_json::from_value::<PanelVersion>(serde_json::from_str(&text)?).is_err(),
            "{sample} is refused"
        );
    }
    Ok(())
}

#[cfg(feature = "schema")]
#[test]
fn the_published_schema_says_a_named_hla_group_covers_several_alleles() -> Check {
    for id in ["biodata.panel-alteration/1", "biodata.panel-exact-change/1"] {
        let (_, schema) = biodata::schema::published()
            .iter()
            .find(|(published, _)| *published == id)
            .ok_or("a published schema")?;
        assert!(
            schema.contains("`HLA-B*57`, covers several alleles"),
            "{id} says so"
        );
    }
    Ok(())
}

#[test]
fn a_stretch_with_no_build_no_extent_no_known_end_or_backward_numbers_is_refused() -> Check {
    let exons = |first, last| on("small_change", &stretch("exons", NOT_STATED, first, last));
    let codons = |first, last| on("small_change", &stretch("codons", TRANSCRIPT, first, last));
    let place = |build, end| on("small_change", &positions(build, 99, end));
    let arm = |chromosome, last| on("copy_gain", &bands(chromosome, LONG_ARM, last));
    neighbors(vec![
        (exons(4, 4), exons(4, 3), "panel.stretch.order"),
        (codons(60, 61), codons(61, 60), "panel.stretch.order"),
        (
            place(BUILD, 150),
            place("", 150),
            CoordinateError::BuildAbsent.code(),
        ),
        (place(BUILD, 100), place(BUILD, 99), "panel.positions.empty"),
        (
            arm(r#"{"autosome":22}"#, LONG_ARM),
            arm(r#"{"autosome":23}"#, LONG_ARM),
            "iscn.chromosome.invalid",
        ),
        (
            arm(r#""y""#, LONG_ARM),
            arm(r#""unknown""#, LONG_ARM),
            "panel.bands.invalid",
        ),
        (
            arm(r#""y""#, r#""centromere""#),
            arm(r#""y""#, r#""unknown""#),
            "panel.bands.invalid",
        ),
        (
            arm(r#""y""#, r#"{"band":["q",{"region":1}]}"#),
            arm(r#""y""#, r#"{"band":["q",{"region":0}]}"#),
            "iscn.breakpoint.invalid",
        ),
    ])
}

#[test]
fn one_gene_read_to_two_extents_is_kept_as_two_targets() -> Check {
    // Some of the gene is read deeply, over a shallower reading of all of it.
    let read = |extent: &str, limit: &str| {
        by("small_change", &gene(extent), r#"{"stated":"sequencing"}"#).replace(
            r#""detection_limit":"not_stated""#,
            &format!(r#""detection_limit":{limit}"#),
        )
    };
    let backbone = read(r#"{"stated":"whole_gene"}"#, r#"{"stated":0.05}"#);
    for region in [
        read(r#"{"stated":"part_not_named"}"#, r#"{"stated":0.01}"#),
        read(r#"{"stated":"part_not_named"}"#, r#"{"stated":0.05}"#),
        read(NOT_STATED, NOT_STATED),
    ] {
        let panel = keeps(&listing(&[&backbone, &region]))?;
        assert_eq!(targets(&panel).len(), 2, "both extents are kept: {region}");
    }
    Ok(())
}

/// Every pair of targets that differ, beside a pair that says one thing twice.
fn repeats(rows: Vec<([&str; 2], [&str; 2])>) -> Check {
    neighbors(
        rows.into_iter()
            .map(|(apart, alike)| (listing(&apart), listing(&alike), "panel.target.duplicate"))
            .collect(),
    )
}

#[test]
fn a_gene_or_a_stretch_repeated_in_other_words_is_refused() -> Check {
    let gene = |gene: &str| {
        target(
            "small_change",
            &format!(r#"{{"gene":{{"gene":{gene},"extent":"not_stated"}}}}"#),
        )
    };
    let joined = |one: &str, two: &str| {
        target(
            "rearrangement",
            &format!(
                r#"{{"rearranged_gene":{{"gene":{one},"partner":{{"stated":{{"gene":{two}}}}}}}}}"#
            ),
        )
    };
    let run = |first: &str, last: &str| {
        target(
            "copy_loss",
            &bands(
                r#""x""#,
                &format!(r#"{{"band":["p",{{"region":{first}}}]}}"#),
                &format!(r#"{{"band":["p",{{"region":{last}}}]}}"#),
            ),
        )
    };
    let (bare, renamed) = (r#"{"label":"SYNA1"}"#, r#"{"label":"SYNB2"}"#);
    let (first, first_renamed) = (
        r#"{"hgnc_id":"HGNC:1","label":"SYNA1"}"#,
        r#"{"hgnc_id":"HGNC:1","label":"OLDA1"}"#,
    );
    let second = r#"{"hgnc_id":"HGNC:2","label":"SYNA1"}"#;
    let ncbi = |number: u32| gene(&format!(r#"{{"ncbi_gene_id":"{number}","label":"SYNA1"}}"#));
    let ensembl = |number: u32| {
        gene(&format!(
            r#"{{"ensembl_gene_id":"ENSG{number:011}","label":"SYNA1"}}"#
        ))
    };
    repeats(vec![
        // One symbol with two NCBI or two Ensembl numbers is two genes.
        ([&ncbi(1), &ncbi(2)], [&ncbi(1), &ncbi(1)]),
        ([&ensembl(1), &ensembl(2)], [&ensembl(1), &ensembl(1)]),
        ([&ncbi(1), &ncbi(2)], [&ncbi(1), &ensembl(1)]),
        // Two HGNC numbers settle whether it is one gene. A symbol does when either has none.
        (
            [&gene(first), &gene(second)],
            [&gene(first), &gene(first_renamed)],
        ),
        ([&gene(first), &gene(renamed)], [&gene(first), &gene(bare)]),
        (
            [&joined(first, renamed), &joined(renamed, second)],
            [&joined(first, renamed), &joined(renamed, first_renamed)],
        ),
        (
            [&gene(bare), &gene(renamed)],
            [&gene(bare), &gene(r#"{"label":"syna1"}"#)],
        ),
        // A range of bands written backwards is the same range.
        (
            [&run("1", "2"), &run("1", "3")],
            [&run("1", "2"), &run("2", "1")],
        ),
    ])
}

#[test]
fn capitals_tell_names_apart_except_in_a_genes_symbol() -> Check {
    let protein = |name: &str, clone: &str| {
        by(
            "expression",
            &format!(r#"{{"protein":{{"name":"{name}","accession":"not_stated"}}}}"#),
            &format!(r#"{{"stated":{{"stain":{{"clone":{{"stated":"{clone}"}}}}}}}}"#),
        )
    };
    let assay = |name: &str| {
        by(
            "small_change",
            r#"{"gene":{"gene":{"label":"SYNA1"},"extent":"not_stated"}}"#,
            &format!(r#"{{"stated":{{"other":"{name}"}}}}"#),
        )
    };
    let part = |name: &str| {
        target(
            "methylation",
            &format!(
                r#"{{"gene_part":{{"gene":{{"label":"SYNA1"}},"part":{{"other":"{name}"}}}}}}"#
            ),
        )
    };
    let score = |name: &str| {
        target(
            "whole_sample_score",
            &format!(r#"{{"score":{{"other":"{name}"}}}}"#),
        )
    };
    let change = |text: &str| target("small_change", &exact(text, NOT_STATED));
    // A source's own words are compared as written, so no two names are guessed to be one.
    for (one, other) in [
        (
            protein("Synthetin A", "EX-1"),
            protein("Synthetin A", "ex-1"),
        ),
        (
            protein("Synthetin A", "EX-1"),
            protein("synthetin a", "EX-1"),
        ),
        (assay("assay one"), assay("Assay One")),
        (part("first enhancer"), part("First Enhancer")),
        (score("example score"), score("Example Score")),
    ] {
        keeps(&listing(&[&one, &other]))?;
        refuses(&listing(&[&one, &one]), "panel.target.duplicate");
    }
    repeats(vec![(
        [&change("SYNA1 V60E"), &change("SYNB2 V60E")],
        [&change("SYNA1 V60E"), &change("syna1 V60E")],
    )])
}

#[test]
fn a_detection_limit_of_zero_is_refused() -> Check {
    let limited = |limit: &str| {
        listing(&[&target("small_change", &gene(NOT_STATED)).replace(
            r#""detection_limit":"not_stated""#,
            &format!(r#""detection_limit":{{"stated":{limit}}}"#),
        )])
    };
    neighbors(vec![
        (
            limited("0.001"),
            limited("0.0"),
            "panel.detection_limit.zero",
        ),
        (
            limited("1.0"),
            limited("-0.0"),
            "panel.detection_limit.zero",
        ),
    ])
}

#[test]
fn a_repeated_target_or_sample_and_dates_in_the_wrong_order_are_refused() -> Check {
    let pairs = |one: [&str; 2], two: [&str; 2]| {
        let [one, two] =
            [one, two].map(|[gene, partner]| target("rearrangement", &pair(gene, partner)));
        listing(&[&one, &two])
    };
    let used = |from: &str, until: &str| {
        let in_use =
            format!(r#"{{"from":{{"stated":"{from}"}},"until":{{"stated":{{"on":"{until}"}}}}}}"#);
        document(&in_use, TUMOR, r#""no_fixed_list""#)
    };
    let samples = |samples: &str| document(IN_USE, samples, r#""no_fixed_list""#);
    neighbors(vec![
        (
            pairs(["SYNA1", "SYNB2"], ["SYNA1", "SYNC3"]),
            pairs(["SYNA1", "SYNB2"], ["syna1", "SYNB2"]),
            "panel.target.duplicate",
        ),
        // A pair of genes has no order.
        (
            pairs(["SYNA1", "SYNB2"], ["SYNC3", "SYNA1"]),
            pairs(["SYNA1", "SYNB2"], ["SYNB2", "SYNA1"]),
            "panel.target.duplicate",
        ),
        (
            used("2031-03", "2031-03-01"),
            used("2031-03", "2031-02-28"),
            "panel.dates.order",
        ),
        (
            used("2031-03-02", "2031"),
            used("2031-03-02", "2030"),
            "panel.dates.order",
        ),
        (
            samples(TUMOR),
            samples(r#"{"stated":["tumor_tissue","tumor_tissue"]}"#),
            "panel.samples.invalid",
        ),
        (
            samples(r#"{"stated":[{"other":"urine"},{"other":"spinal fluid"}]}"#),
            samples(r#"{"stated":[{"other":"urine"},{"other":"urine"}]}"#),
            "panel.samples.invalid",
        ),
        (
            samples(NOT_STATED),
            samples(r#"{"stated":[]}"#),
            "panel.samples.invalid",
        ),
    ])
}
