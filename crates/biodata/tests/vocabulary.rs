//! Vocabularies made at random answer as a plain walk does, and broken ones are refused.
//! `specs/vocabularies.md` holds the examples that people read.
#![allow(
    clippy::indexing_slicing,
    reason = "each number is a place in its list"
)]
use biodata::{Vocabulary, VocabularyTerm};
use proptest::{prelude::*, sample::Index};
use std::collections::BTreeSet;

/// For each term, whether each other one is above it, and whether it is apart.
type Links = Vec<Vec<(bool, bool)>>;

/// Sound terms, in any order. Before the shuffle, a term's parents all stand before it.
fn sound(least: usize) -> impl Strategy<Value = Vec<VocabularyTerm>> {
    let link = (proptest::bool::weighted(0.2), proptest::bool::weighted(0.1));
    let links = (least..14).prop_flat_map(move |count| {
        proptest::collection::vec(proptest::collection::vec(link, count), count)
    });
    links
        .prop_map(|links: Links| {
            let ids = |found: Vec<usize>| found.into_iter().map(id).collect();
            let term = |(one, links): (usize, &Vec<(bool, bool)>)| {
                let mut term = VocabularyTerm::new(id(one));
                term.parents = ids((0..one).filter(|other| links[*other].0).collect());
                let others = (0..links.len()).filter(|other| *other != one);
                term.apart = ids(others.filter(|other| links[*other].1).collect());
                term
            };
            links.iter().enumerate().map(term).collect::<Vec<_>>()
        })
        .prop_shuffle()
}

/// An id whose sorted place differs from its place in the tree.
fn id(number: usize) -> Box<str> {
    format!("{}-{number}", number * 7 % 10).into()
}

/// The term and all that a plain walk up finds.
fn walk<'a>(terms: &'a [VocabularyTerm], from: &'a str) -> BTreeSet<&'a str> {
    let mut found = BTreeSet::from([from]);
    let mut next = vec![from];
    while let Some(id) = next.pop() {
        let term = terms.iter().find(|term| &*term.id == id);
        for parent in term.into_iter().flat_map(|term| &term.parents) {
            if found.insert(parent) {
                next.push(parent);
            }
        }
    }
    found
}

proptest! {
    #[test]
    fn the_answers_agree_with_a_plain_walk(
        terms in sound(0),
        picked in proptest::collection::vec(any::<Index>(), 0..4),
    ) {
        let vocabulary = Vocabulary::new(&terms).map_err(|refusal| TestCaseError::fail(refusal.to_string()))?;
        let ids: Vec<&str> = terms.iter().map(|term| &*term.id).collect();
        for one in &ids {
            let wider = walk(&terms, one);
            for other in &ids {
                prop_assert_eq!(vocabulary.is_a(one, other), Some(wider.contains(other)));
                let list = &terms.iter().find(|term| &&*term.id == one).unwrap().apart;
                let apart = (!list.is_empty()).then(|| list.iter().any(|id| &&**id == other));
                prop_assert_eq!(vocabulary.apart(one, other), apart);
            }
        }
        let picked: Vec<&str> = picked.iter().filter(|_| !ids.is_empty()).map(|at| *at.get(&ids)).collect();
        let above: BTreeSet<_> = picked.iter().flat_map(|id| walk(&terms, id)).collect();
        let under: BTreeSet<_> = ids.iter().copied().filter(|id| !walk(&terms, id).is_disjoint(&picked.iter().copied().collect())).collect();
        prop_assert_eq!(vocabulary.above(&picked), above.into_iter().collect::<Vec<_>>());
        prop_assert_eq!(vocabulary.under(&picked), under.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn a_broken_vocabulary_is_refused_at_the_term_at_fault(
        mut terms in sound(1),
        at in any::<Index>(),
        other in any::<Index>(),
        fault in 0..6,
    ) {
        let (at, other) = (at.index(terms.len()), other.index(terms.len()));
        let own = terms[at].id.clone();
        let add = |list: &mut Box<[Box<str>]>, id: &str| {
            *list = list.iter().cloned().chain([id.into()]).collect();
        };
        let mut places = vec![at];
        let code = match fault {
            0 => {
                terms[at].id = "".into();
                "vocabulary.id.empty"
            }
            1 => {
                terms.push(VocabularyTerm::new(own));
                places = vec![terms.len() - 1];
                "vocabulary.id.repeated"
            }
            2 => {
                add(&mut terms[at].parents, "unknown");
                "vocabulary.parent.unknown"
            }
            3 => {
                add(&mut terms[at].apart, "unknown");
                "vocabulary.apart.unknown"
            }
            4 => {
                add(&mut terms[at].apart, &own);
                "vocabulary.apart.itself"
            }
            // Put the term above one that is above it, or above itself.
            _ => {
                let top = if walk(&terms, &own).contains(&*terms[other].id) { other } else { at };
                add(&mut terms[top].parents, &own);
                let top = terms[top].id.clone();
                let on_loop = |term: &VocabularyTerm| {
                    walk(&terms, &term.id).contains(&*top) && walk(&terms, &top).contains(&*term.id)
                };
                places = (0..terms.len()).filter(|place| on_loop(&terms[*place])).collect();
                "vocabulary.loop"
            }
        };
        let refusal = Vocabulary::new(&terms).expect_err("a broken vocabulary is refused");
        prop_assert_eq!(refusal.code.code(), code);
        prop_assert!(places.contains(&refusal.position), "{refusal}, and the fault is at {places:?}");
    }
}

/// A walk that takes every way up, and not every term once, would never end here.
#[test]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the test alone times a build"
)]
fn a_large_vocabulary_is_built_at_once() {
    let mut terms = Vec::new();
    for number in 0..10_000_usize {
        let mut term = VocabularyTerm::new(number.to_string().into());
        // 14 levels, each term under three of the level above.
        if let Some(above) = (number % 14).checked_sub(1) {
            let group = number / 14;
            let parents = [group, group / 2, group / 3];
            let parents = parents.map(|group| (group * 14 + above).to_string().into());
            term.parents = parents.into();
        }
        terms.push(term);
    }
    let start = std::time::Instant::now();
    let vocabulary = Vocabulary::new(&terms).unwrap();
    let took = start.elapsed();
    assert_eq!(
        vocabulary.is_a("13", "0"),
        Some(true),
        "the lowest level is a kind of the highest"
    );
    assert!(took.as_secs() < 15, "built in {took:?}");
}
