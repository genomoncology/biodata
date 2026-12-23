# Kinds of change

A laboratory test looks for some kinds of change and not for others. A person who reads "not found" has to know which kinds that covers. This page answers two questions about any two kinds:

1. If a test looked for this kind, did it look for all of that one?
2. Can one and the same change rightly be reported as either kind?

Every row below is checked against the code whenever the code changes. If they disagree, the check fails.

When neither the meaning of a kind nor a source settles a pair, the answer is the careful one: **no** to the first question and **yes** to the second. Either way, nobody is told "not detected" too soon.

## What these answers leave out

- **Only the kinds are compared.** A target also says which gene or stretch was looked at, how, and how little of a change could be found. Whoever uses the answers has to compare those too.
- **A cause isn't the same change.** Deleting the end of the *EPCAM* gene leads to methylation of its neighbor *MSH2* ([PMID 19098912](https://pubmed.ncbi.nlm.nih.gov/19098912/)). Those are two changes, so the two kinds don't touch.
- **A test's mistake isn't the same change.** One test read a single changed letter in the *DMD* gene as a missing exon ([PMID 29373175](https://pubmed.ncbi.nlm.nih.gov/29373175/)). What a test can mix up is a limit of that test, not something these answers know.
- **They don't say what to do about it.** Whether a finding or a failure takes back a "not found" is for whoever reads the results to decide.

## The kinds

The numbers are used as column headings in the two big tables.

| No. | Kind | What it means |
|---|---|---|
| 1 | `small_change` | Every small change to the sequence: one letter swapped for another, and short insertions, duplications and deletions |
| 2 | `internal_tandem_duplication` | A stretch of the gene repeated right after itself, short or long, and no other change |
| 3 | `small_insertion` | A short insertion, which includes a short duplication |
| 4 | `small_deletion` | A short deletion, which includes one that also inserts |
| 5 | `copy_gain` | More copies than normal, from one extra copy to very many |
| 6 | `amplification` | Many more copies than normal of a gene or a longer stretch. The laboratory sets how many |
| 7 | `copy_loss` | Fewer copies than normal |
| 8 | `copy_number_direction_not_stated` | A change in the number of copies, where the source doesn't say more, fewer or both |
| 9 | `exon_skipping` | Exons left out of the RNA |
| 10 | `rearrangement` | A gene joined to another place, as in a fusion |
| 11 | `expression` | How much of a gene's RNA, or of a protein, is made |
| 12 | `methylation` | Methylation of the DNA |
| 13 | `chromosome_change` | A change to a chromosome that is seen by its bands, an arm or the whole |
| 14 | `genotype` | An inherited genotype, such as a drug-metabolism or HLA type |
| 15 | `whole_sample_score` | A score for the whole sample, such as tumor mutational burden |
| 16 | `other` | A kind this list doesn't name, in the source's own words |

## 1. If a test looked for this kind, did it look for all of that one?

Yes, only when everything that counts as the second kind also counts as the first. Read a row from the left: a test that looked for the kind on the left did, or didn't, look for all of the kind in that column.

| Looked for | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 `small_change` | **yes** | no | **yes** | **yes** | no | no | no | no | no | no | no | no | no | no | no | no |
| 2 `internal_tandem_duplication` | no | **yes** | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| 3 `small_insertion` | no | no | **yes** | no | no | no | no | no | no | no | no | no | no | no | no | no |
| 4 `small_deletion` | no | no | no | **yes** | no | no | no | no | no | no | no | no | no | no | no | no |
| 5 `copy_gain` | no | no | no | no | **yes** | **yes** | no | no | no | no | no | no | no | no | no | no |
| 6 `amplification` | no | no | no | no | no | **yes** | no | no | no | no | no | no | no | no | no | no |
| 7 `copy_loss` | no | no | no | no | no | no | **yes** | no | no | no | no | no | no | no | no | no |
| 8 `copy_number_direction_not_stated` | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| 9 `exon_skipping` | no | no | no | no | no | no | no | no | **yes** | no | no | no | no | no | no | no |
| 10 `rearrangement` | no | no | no | no | no | no | no | no | no | **yes** | no | no | no | no | no | no |
| 11 `expression` | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |
| 12 `methylation` | no | no | no | no | no | no | no | no | no | no | no | **yes** | no | no | no | no |
| 13 `chromosome_change` | no | no | no | no | no | no | no | no | no | no | no | no | **yes** | no | no | no |
| 14 `genotype` | no | no | no | no | no | no | no | no | no | no | no | no | no | **yes** | no | no |
| 15 `whole_sample_score` | no | no | no | no | no | no | no | no | no | no | no | no | no | no | **yes** | no |
| 16 `other` | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no | no |

Each pair is in one row here, with the reason. "Ours" means the answer follows from what BioData says the kinds mean.

| Looked for | All of this too? | Answer | Why | Source |
|---|---|---|---|---|
| `small_change` | `small_change`, `small_insertion`, `small_deletion` | yes | It means every small change | Ours |
| `small_change`, `small_insertion` | `internal_tandem_duplication` | no | A repeat can be longer than a small change: in the *FLT3* gene, from 3 to 300 letters | [PMC7479488](https://pmc.ncbi.nlm.nih.gov/articles/PMC7479488/) |
| `internal_tandem_duplication` | `small_change`, `small_insertion` | no | An insertion that doesn't repeat its neighbor isn't a duplication | [HGVS, insertion](https://hgvs-nomenclature.org/stable/recommendations/DNA/insertion/) |
| `small_insertion`, `small_deletion` | `small_change` | no | Each is only a part of the small changes | Ours |
| `small_insertion` | `small_deletion` | no | A plain deletion inserts nothing | Ours |
| `small_deletion` | `small_insertion` | no | A plain insertion deletes nothing | Ours |
| `copy_gain` | `copy_gain`, `amplification` | yes | An amplification is more copies than normal too | [SO:0001742](http://purl.obolibrary.org/obo/SO_0001742), copy number gain |
| `amplification` | `copy_gain` | no | "Not amplified" can still leave a small gain. A gain is anything above two copies, and an amplification can be hundreds | [PMID 22187031](https://pubmed.ncbi.nlm.nih.gov/22187031/) |
| `copy_gain`, `amplification` | `copy_loss` | no | More isn't fewer | [SO:0001743](http://purl.obolibrary.org/obo/SO_0001743), copy number loss |
| `copy_loss` | `copy_gain`, `amplification` | no | Fewer isn't more | [SO:0001742](http://purl.obolibrary.org/obo/SO_0001742), copy number gain |
| `copy_number_direction_not_stated` | `copy_number_direction_not_stated`, `copy_gain`, `amplification`, `copy_loss` | no | One test may have looked only for gains and another only for losses. The words are the same, and what was looked for isn't | Ours |
| `copy_gain`, `amplification`, `copy_loss` | `copy_number_direction_not_stated` | no | It may mean the other direction | Ours |
| `exon_skipping` | `small_change`, `small_insertion`, `small_deletion` | no | RNA shows that the exon is missing. Most small changes don't remove an exon | Ours |
| `small_change`, `small_insertion`, `small_deletion` | `exon_skipping` | no | A skipped exon can come from a large deletion or a fusion too | [PMID 33172896](https://pubmed.ncbi.nlm.nih.gov/33172896/) |
| `chromosome_change` | `rearrangement`, `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated` | no | Many are too small to see in the bands | [PMID 20466091](https://pubmed.ncbi.nlm.nih.gov/20466091/) |
| `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated` | `chromosome_change` | no | Two chromosomes can swap parts with no change in the number of copies | [PMID 18253961](https://pubmed.ncbi.nlm.nih.gov/18253961/) |
| `expression` | `expression` | no | It can mean RNA or protein, and a test for one doesn't look for the other | Ours |
| `internal_tandem_duplication`, `small_insertion`, `small_deletion`, `amplification`, `copy_loss`, `exon_skipping`, `rearrangement`, `methylation`, `chromosome_change`, `genotype`, `whole_sample_score` | the same kind | yes | It is the same kind | Ours |
| `other` | every kind | no | Nothing may be concluded beyond the source's own words, even when two sources use the same ones | Ours |
| any other pair | any other pair | no | Neither kind is part of the other, or nothing settles it | Ours |

## 2. Can one and the same change rightly be reported as either kind?

If so, the two kinds **touch**. Then a failure to read one kind, or a finding of it, can matter to the other. The answer is the same in both directions. Every kind touches itself.

| Kind | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 `small_change` | **yes** | **yes** | **yes** | **yes** | **yes** | no | **yes** | **yes** | **yes** | no | no | no | no | **yes** | no | **yes** |
| 2 `internal_tandem_duplication` | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | **yes** | no | no | no | **yes** | no | **yes** |
| 3 `small_insertion` | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | no | no | no | no | **yes** | no | **yes** |
| 4 `small_deletion` | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | **yes** | no | no | no | no | **yes** | no | **yes** |
| 5 `copy_gain` | **yes** | **yes** | **yes** | no | **yes** | **yes** | no | **yes** | no | **yes** | no | no | **yes** | **yes** | no | **yes** |
| 6 `amplification` | no | no | no | no | **yes** | **yes** | no | **yes** | no | **yes** | no | no | **yes** | **yes** | no | **yes** |
| 7 `copy_loss` | **yes** | no | no | **yes** | no | no | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | no | **yes** |
| 8 `copy_number_direction_not_stated` | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | no | **yes** |
| 9 `exon_skipping` | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | no | **yes** |
| 10 `rearrangement` | no | **yes** | no | no | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | **yes** | **yes** | no | **yes** |
| 11 `expression` | no | no | no | no | no | no | no | no | **yes** | no | **yes** | no | no | no | no | **yes** |
| 12 `methylation` | no | no | no | no | no | no | no | no | no | no | no | **yes** | no | no | no | **yes** |
| 13 `chromosome_change` | no | no | no | no | **yes** | **yes** | **yes** | **yes** | no | **yes** | no | no | **yes** | no | no | **yes** |
| 14 `genotype` | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | no | no | no | **yes** | no | **yes** |
| 15 `whole_sample_score` | no | no | no | no | no | no | no | no | no | no | no | no | no | no | **yes** | **yes** |
| 16 `other` | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** |

Each pair is in one row here, with the reason. First the pairs that touch:

| One kind | The other | Touch? | Why | Source |
|---|---|---|---|---|
| `small_change` | `small_insertion`, `small_deletion` | yes | Both are small changes | Ours |
| `small_insertion` | `small_deletion` | yes | A change can delete and insert at once. *HER2* G776delinsVC does, and is counted as an insertion. BioData puts such a change under deletions | [PMID 36240473](https://pubmed.ncbi.nlm.nih.gov/36240473/) |
| `internal_tandem_duplication` | `small_change`, `small_insertion` | yes | A short repeat is a short duplication, "a special type of insertion" | [HGVS, duplication](https://hgvs-nomenclature.org/stable/recommendations/DNA/duplication/) |
| `internal_tandem_duplication` | `small_deletion` | yes | A repeat that replaces a few letters can be written as a deletion that also inserts. Nothing says it can't be called a repeat as well | Ours |
| `copy_gain` | `small_change`, `small_insertion`, `internal_tandem_duplication` | yes | A duplication has no upper size, and its stretch has one more copy than normal | [HGVS, duplication](https://hgvs-nomenclature.org/stable/recommendations/DNA/duplication/); [SO:0001742](http://purl.obolibrary.org/obo/SO_0001742) |
| `copy_loss` | `small_change`, `small_deletion` | yes | A deletion has no upper size, so one missing exon is reported both ways | [HGVS, deletion](https://hgvs-nomenclature.org/stable/recommendations/DNA/deletion/); [SO:0001743](http://purl.obolibrary.org/obo/SO_0001743) |
| `copy_gain` | `amplification` | yes | An amplification is a gain | [SO:0001742](http://purl.obolibrary.org/obo/SO_0001742) |
| `copy_number_direction_not_stated` | `copy_gain`, `amplification`, `copy_loss` | yes | It may mean any of them | Ours |
| `copy_number_direction_not_stated` | `small_change`, `small_insertion`, `small_deletion`, `internal_tandem_duplication` | yes | It may mean a gain or a loss, and each of these touches one of the two | Ours |
| `exon_skipping` | `small_change`, `small_insertion`, `small_deletion` | yes | *MET* exon 14 skipping is reported for a swapped letter, or a short insertion or deletion, where the exon is cut out | [PMID 33172896](https://pubmed.ncbi.nlm.nih.gov/33172896/) |
| `exon_skipping` | `internal_tandem_duplication` | yes | A repeat at the edge of an exon could be reported the same way. No source rules it out | Ours |
| `exon_skipping` | `copy_loss`, `copy_number_direction_not_stated` | yes | *MET* exon 14 skipping is reported for a large deletion too | [PMID 33172896](https://pubmed.ncbi.nlm.nih.gov/33172896/) |
| `exon_skipping` | `rearrangement` | yes | The same study lists fusions among the DNA changes behind *MET* exon 14 skipping | [PMID 33172896](https://pubmed.ncbi.nlm.nih.gov/33172896/) |
| `exon_skipping` | `expression` | yes | A transcript that lacks exons is often reported as "expressed". BioData lets a named splice variant be looked for as either | Ours |
| `rearrangement` | `internal_tandem_duplication` | yes | Repeated exons inside *KMT2A* are called both a partial tandem duplication and a gene rearrangement | [PMID 38730645](https://pubmed.ncbi.nlm.nih.gov/38730645/) |
| `rearrangement` | `copy_gain` | yes | Doubling a stretch of chromosome 7 makes the *KIAA1549-BRAF* fusion | [PMID 33626378](https://pubmed.ncbi.nlm.nih.gov/33626378/) |
| `rearrangement` | `copy_loss` | yes | Losing the stretch between them makes the *TMPRSS2-ERG* fusion | [PMID 26880803](https://pubmed.ncbi.nlm.nih.gov/26880803/) |
| `rearrangement` | `amplification` | yes | Amplified *MYCN* can be joined to pieces from far away | [PMID 33199677](https://pubmed.ncbi.nlm.nih.gov/33199677/) |
| `rearrangement` | `copy_number_direction_not_stated` | yes | It may mean a gain or a loss, and both touch a rearrangement | Ours |
| `chromosome_change` | `rearrangement` | yes | The Philadelphia chromosome, t(9;22), is the *BCR-ABL1* fusion | [PMID 39093014](https://pubmed.ncbi.nlm.nih.gov/39093014/) |
| `chromosome_change` | `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated` | yes | A chromosome or an arm gained or lost is a change in copies. A test that counts copies found most changes seen in the bands | [PMID 18253961](https://pubmed.ncbi.nlm.nih.gov/18253961/) |
| `genotype` | `small_change`, `small_insertion`, `small_deletion` | yes | Types of the *CYP2D6* gene are defined by such changes: \*4 by one letter, \*30 by an insertion, \*9 by a deletion | [PMID 31544239](https://pubmed.ncbi.nlm.nih.gov/31544239/) |
| `genotype` | `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated` | yes | \*5 is the whole *CYP2D6* gene missing, and other types have two or more copies of it. No source sets how many copies are too few to be called amplified | [PMID 31544239](https://pubmed.ncbi.nlm.nih.gov/31544239/) |
| `genotype` | `rearrangement` | yes | \*13 joins *CYP2D6* to its neighbor *CYP2D7* | [PMID 31544239](https://pubmed.ncbi.nlm.nih.gov/31544239/) |
| `genotype` | `internal_tandem_duplication`, `exon_skipping` | yes | An inherited type could be defined by either. No source rules it out | Ours |
| `other` | every kind | yes | The source's own words may mean any of them | Ours |
| every kind | the same kind | yes | It is the same kind | Ours |

Then the pairs that don't:

| One kind | The other | Touch? | Why | Source |
|---|---|---|---|---|
| `copy_loss` | `copy_gain`, `amplification` | no | Fewer copies of a stretch aren't more copies of it | [SO:0001742](http://purl.obolibrary.org/obo/SO_0001742); [SO:0001743](http://purl.obolibrary.org/obo/SO_0001743) |
| `copy_loss` | `small_insertion`, `internal_tandem_duplication` | no | These add to the sequence, and a loss takes away | [SO:0000667](http://purl.obolibrary.org/obo/SO_0000667), insertion |
| `small_deletion` | `copy_gain`, `amplification` | no | A deletion takes away, and these add | [SO:0000159](http://purl.obolibrary.org/obo/SO_0000159), deletion |
| `amplification` | `small_change`, `small_insertion`, `internal_tandem_duplication` | no | A short insertion or one repeat isn't many more copies of a gene | Ours |
| `exon_skipping` | `copy_gain`, `amplification` | no | An exon with more copies isn't left out | Ours |
| `rearrangement` | `small_change`, `small_insertion`, `small_deletion` | no | A short change where the gene stands doesn't join it to another place | Ours |
| `chromosome_change` | `small_change`, `small_insertion`, `small_deletion`, `internal_tandem_duplication`, `exon_skipping`, `genotype` | no | These lie inside one gene or are about the size of one, too small to see in the bands | [PMID 20466091](https://pubmed.ncbi.nlm.nih.gov/20466091/) |
| `expression` | `small_change`, `internal_tandem_duplication`, `small_insertion`, `small_deletion`, `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated`, `rearrangement`, `methylation`, `chromosome_change`, `genotype`, `whole_sample_score` | no | How much RNA or protein there is isn't a change to the DNA. A change to the DNA can cause it, which is not the same | Ours |
| `methylation` | `small_change`, `internal_tandem_duplication`, `small_insertion`, `small_deletion`, `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated`, `exon_skipping`, `rearrangement`, `chromosome_change`, `genotype`, `whole_sample_score` | no | Methylation marks the DNA and leaves its sequence as it was | Ours |
| `whole_sample_score` | `small_change`, `internal_tandem_duplication`, `small_insertion`, `small_deletion`, `copy_gain`, `amplification`, `copy_loss`, `copy_number_direction_not_stated`, `exon_skipping`, `rearrangement`, `chromosome_change`, `genotype` | no | A score adds up many changes across the sample. Tumor mutational burden is a count of them, not one of them | [PMID 33139244](https://pubmed.ncbi.nlm.nih.gov/33139244/) |
