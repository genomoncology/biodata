//! Find a target or a sample that a panel lists twice.
use super::{PanelPartner, PanelSample, PanelSubject, PanelTarget};
use crate::{GeneRef, Stated};
use std::collections::HashMap;

/// Whether a list holds one target twice. It compares only targets that share a gene, a position
/// or a name, so a list of many thousand genes is not compared pair by pair.
pub(super) fn repeats_a_target(targets: &[PanelTarget]) -> bool {
    let mut seen: HashMap<_, Vec<&PanelTarget>> = HashMap::with_capacity(targets.len());
    for target in targets {
        for key in keys(target.subject()) {
            let alike = seen.entry((target.change(), key)).or_default();
            if alike.iter().any(|earlier| same_target(earlier, target)) {
                return true;
            }
            alike.push(target);
        }
    }
    false
}

/// Whether a list holds one sample twice.
pub(super) fn repeats_a_sample(samples: &[PanelSample]) -> bool {
    (1..samples.len()).any(|end| {
        let (earlier, rest) = samples.split_at(end);
        rest.first().is_some_and(|sample| earlier.contains(sample))
    })
}

// Two targets that are the same always share a key. One target's own keys differ, so it never
// meets itself.
fn keys(subject: &PanelSubject) -> Vec<String> {
    let mut genes: Vec<&GeneRef> = Vec::new();
    match subject {
        PanelSubject::Gene(value) => genes.push(&value.gene),
        PanelSubject::Exons(value) | PanelSubject::Introns(value) | PanelSubject::Codons(value) => {
            genes.push(value.gene())
        }
        PanelSubject::GenePart(value) => genes.push(&value.gene),
        PanelSubject::RearrangedGene(value) => {
            genes.push(&value.gene);
            if let Stated::Stated(PanelPartner::Gene(partner)) = &value.partner {
                genes.push(partner);
            }
        }
        PanelSubject::ExactChange(value) => return vec![value.change.to_string().to_lowercase()],
        PanelSubject::Positions(value) => return vec![value.span.start().to_string()],
        PanelSubject::Protein(value) => return vec![value.name.as_str().to_owned()],
        PanelSubject::Bands(_) | PanelSubject::Score(_) => return vec![String::new()],
    }
    let mut keys: Vec<String> = genes
        .iter()
        .flat_map(|gene| {
            [
                Some(gene.label().as_str().to_ascii_lowercase()),
                gene.hgnc_id().map(|id| id.to_string()),
            ]
        })
        .flatten()
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

fn same_target(left: &PanelTarget, right: &PanelTarget) -> bool {
    same_subject(left.subject(), right.subject())
        && left.method() == right.method()
        && left.detection_limit() == right.detection_limit()
}

fn same_subject(left: &PanelSubject, right: &PanelSubject) -> bool {
    use PanelSubject as On;
    match (left, right) {
        (On::Gene(left), On::Gene(right)) => {
            same_gene(&left.gene, &right.gene) && left.extent == right.extent
        }
        (On::Exons(left), On::Exons(right))
        | (On::Introns(left), On::Introns(right))
        | (On::Codons(left), On::Codons(right)) => {
            same_gene(left.gene(), right.gene())
                && left.transcript() == right.transcript()
                && (left.first(), left.last()) == (right.first(), right.last())
        }
        (On::GenePart(left), On::GenePart(right)) => {
            same_gene(&left.gene, &right.gene) && left.part == right.part
        }
        (On::RearrangedGene(left), On::RearrangedGene(right)) => {
            match (&left.partner, &right.partner) {
                // A pair of genes has no order.
                (
                    Stated::Stated(PanelPartner::Gene(left_partner)),
                    Stated::Stated(PanelPartner::Gene(right_partner)),
                ) => {
                    (same_gene(&left.gene, &right.gene) && same_gene(left_partner, right_partner))
                        || (same_gene(&left.gene, right_partner)
                            && same_gene(left_partner, &right.gene))
                }
                (left_partner, right_partner) => {
                    left_partner == right_partner && same_gene(&left.gene, &right.gene)
                }
            }
        }
        // A stretch written from its other end is the same stretch.
        (On::Bands(left), On::Bands(right)) => {
            left.chromosome() == right.chromosome()
                && ((left.first(), left.last()) == (right.first(), right.last())
                    || (left.first(), left.last()) == (right.last(), right.first()))
        }
        (left, right) => left == right,
    }
}

// Two HGNC numbers settle it, because a gene's symbol can change. Otherwise the symbols do, unless
// the two genes state different NCBI or Ensembl numbers.
fn same_gene(left: &GeneRef, right: &GeneRef) -> bool {
    fn differ<T: PartialEq>(left: Option<T>, right: Option<T>) -> bool {
        left.zip(right).is_some_and(|(left, right)| left != right)
    }
    match (left.hgnc_id(), right.hgnc_id()) {
        (Some(left), Some(right)) => left == right,
        _ => {
            left.label() == right.label()
                && !differ(left.ncbi_gene_id(), right.ncbi_gene_id())
                && !differ(left.ensembl_gene_id(), right.ensembl_gene_id())
        }
    }
}
