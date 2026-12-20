# 0090 — A valid HGVS name is never called invalid

Status: OPEN.

## Outcome

`hgvs::parse` calls text invalid only when HGVS 21.1.5 rules it out. A valid form that the crate doesn't read yet is refused as unsupported, with a code that names the form.

Today 55 of the standard's own examples are called invalid. A public service passes that on as "Check the HGVS syntax.", which tells people that a correct name is wrong.

Depends on: 0089

## Starts from

`crates/biodata/src/hgvs/mod.rs`, `nucleotide.rs`, `protein.rs` and `loose.rs`; their code tables; the HGVS cases in `crates/biodata/tests/cases/public/`.

A consumer ran every example name in the standard on 2026-12-19: 477 names, of which 425 are correct, 38 forbidden, 12 a bare position and 2 a less preferred form. BioData reads 246 of the correct ones, refuses 124 as unsupported and calls these 55 invalid:

**`hgvs.base.invalid`**, 23 names:

```text
LRG_199t1:r.186_187ins186+1_186+4
NC_000022.10:g.42522624_42522669delins42536337_42536382
NC_000023.10(NM_004006.2):r.186_187ins186+1_186+4
NC_000023.10(NM_004006.2):r.357_358ins357+1_357+12
NC_000023.10(NM_004006.3):r.5448_5449ins5448+1_5448+66
NC_000023.10:g.(12345_23456)_(34567_45678)]
NC_000023.11(NM_004006.2):r.649_650ins650-1400_650-1268
NC_000023.11(NM_004006.2):r.649_650ins650-50_650-1
NC_000023.11(NM_004006.2):r.831_832ins831+1_831+67
NC_000023.11:g.(31060227_31100351)_(33274278_33417151)]
NC_000023.11:g.(?_31120496)_(33339477_?)]
NG_012232.1(NM_004006.2):r.186_187ins186+1_186+4
NG_012232.1(NM_004006.2):r.357_358ins357+1_357+12
NM_000797.3:c.812_829delins908_925
NM_004006.2:c.*1162_*2691{2}
NM_004006.2:c.-244_*2691{0}
NM_004006.2:c.-244_187{0}
NM_004006.2:c.849_850ins850_900inv
NM_004006.2:c.849_850ins858_895
NM_004006.2:c.900_901ins850_900inv
NM_004006.2:r.2623_2803delins2804_2949
NM_004006.3:c.299_300ins284_293
NR_002570.3:r.1513_1558]
```

**`hgvs.position.invalid`**, 16 names:

```text
LRG_199t1:r.(=/6_8del)
LRG_199t1:r.=/6_8del
NC_000002.12:g.17450009_qterdelins[NC_000011.10:g.108111987_qter]
NC_000002.12:g.pter_8247756delins[NC_000011.10:g.pter_15825266]
NC_000002.12:g.pter_8247756delins[NC_000011.10:g.pter_15825272]
NC_000003.12:g.158573187_qterdelins[NC_000008.11:g.(128534000_128546000)_qter]
NC_000003.12:g.pter_36969141delins[CATTTGTTCAAATTTAGTTCAAATGA;NC_000014.9:g.29745314_qterinv]
NC_000009.12:g.102425452_qterdelinspter_26393001inv
NC_000009.12:g.pter_26393001delins102425452_qterinv
NC_000011.10:g.108111982_qterdelins[NC_000002.12:g.17450009_qter]
NC_000011.10:g.pter_15825272delins[NC_000002.12:g.pter_8247756]
NC_000014.9:g.29745314_qterdelins[NC_000003.12:g.36969141_pterinv]
NC_000023.11(NM_004006.2):c.4072-?_5154+?del
NC_000023.11:g.pter_qter[2]
NC_000023.11:g.pter_qtersup
NC_012920.1:m.16563_13del
```

**`input.trailing.invalid`**, 10 names:

```text
LRG_199p1:p.Trp24=/Cys
NC_000003.12:g.(63912602_63912844)delN[15]
NM_000333.3:c.(4_246)delN[15]
NM_000517.4:c.424C>T^NM_000558.3:c.424C>T
NM_004004.2:c.35del];[NM_006783.1:c.689_690insT]
NP_003997.1:p.(Ser68Arg)(;)(Asn594del)
NP_003997.1:p.(Ser68Arg)(;)(Ser68Arg)
NP_003997.1:p.Val7=/del
NP_003997.1:p.Val7=/dup
NP_060250.2:p.Gln746_Lys747ins*63
```

**`hgvs.molecule.invalid`**, 5 names:

```text
LRG_199p1:p.(Trp24=/Cys)
NP_003997.1:p.(Gly56Ala^Ser^Cys)
NP_003997.1:p.(Val582_Asn583insXaa[5])
NP_003997.1:p.(Val7=/del)
NP_003997.1:p.(Val7=/dup)
```

**`hgvs.protein_edit.invalid`**, 1 names:

```text
NP_002102.4:p.(Gln18)[25]
```

A few names in that run were cut at a comma or carry a stray bracket. Check each one against its page before using it.

## Behavior

1. Each of the 55 forms that its page confirms as valid is refused as unsupported. Reuse a code that already names the form, such as the ones for repeats, alleles, inserted references and inserted lengths. Add a code only for a form that has none.
2. Recognize the form, not the example. Cover its other molecules and predicted forms, and don't list names in the parser.
3. Text that only resembles a valid form stays invalid, with its present code. An unsupported code must not become the answer for any text the parser can't follow.
4. No example that the standard forbids starts to parse. Where one is refused as unsupported today, it may stay so. The forbidden examples that parse today, about 20, keep parsing: some state the deleted or duplicated bases, which published records do, and others can only be judged with the transcript's sequence, which this crate doesn't have.
5. Nothing new is read in this ticket. Typed values for these forms stay in 0087.

## Keeps

- Every text that parses today gives the same value and JSON.
- `crates/biodata/tests/hgvs_layout.rs` is unchanged, and alteration shorthand gives the same outcomes.

## Proof

- A test runs every example name in HGVS 21.1.5, with its page and status. No correct name is refused as invalid. A forbidden name parses only if its row gives the reason, checked against its page, and the test fails if such a name stops parsing or another starts. It fails on current main. The standard is published under CC0 1.0 (the footer of its pages says so); record the version, source and license with the names.
- For each form, a malformed neighbor stays invalid.
- A test shows that `HgvsText` keeps `NR_132272.1:n.-437A>G` exactly as published. A record that carries published text must never fail because the strict reader refuses the name.
- The full `relay ticket check` gate passes on the pushed commit, and the handoff names the job and lists every input form whose code changes, with both codes.

## Lands

Update the Report in ticket 0088, so that it lists every change since `3d2e7d1`. Two consumers move from that commit to this one, and the PM sends them both.
