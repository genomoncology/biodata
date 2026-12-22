//! Any set of terms, with what is above, under and apart from each.
//!
//! The page `specs/vocabularies.md` shows every answer and every refusal.
use crate::Error;

crate::serde_object::object_record! {
    /// One term of a vocabulary, as a consumer lists it. Growable.
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize))]
    #[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
    #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
    pub struct VocabularyTerm {
        /// The term's one name or code, compared exactly. No other term of the vocabulary has it.
        pub id: Box<str>,
        /// The ids of the wider terms right above this one. There may be several.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub parents: Box<[Box<str>]>,
        /// The ids whose records do not meet a rule about this term. Empty when nobody has said.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub apart: Box<[Box<str>]>,
    }
}

/// Why a list of terms is no vocabulary, without retaining any of its text. Frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VocabularyRefusal {
    /// The stable code.
    pub code: Error,
    /// The place in the list of the term at fault, counted from zero.
    pub position: usize,
}

impl std::fmt::Display for VocabularyRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} at position {}", self.code, self.position)
    }
}

impl std::error::Error for VocabularyRefusal {}

/// A checked set of terms that answers what is above, under and apart from each. Frozen.
///
/// It holds every term above and under each term, so it suits trees that are wide and not deep.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    /// Every id, sorted. A term's number is its place here, and never leaves this type.
    ids: Box<[Box<str>]>,
    /// Each term with all that is above it, and so for `under`.
    above: Lists,
    under: Lists,
    apart: Lists,
}

impl Vocabulary {
    /// Check a list of terms once. Refuse an empty or repeated id, an id in `parents` or `apart`
    /// that is not in the list, a term apart from itself, and a loop.
    pub fn new(terms: &[VocabularyTerm]) -> Result<Self, VocabularyRefusal> {
        let refusal = |code, position| VocabularyRefusal { code, position };
        if let Some(position) = terms.iter().position(|term| term.id.is_empty()) {
            return Err(refusal(Error::VocabularyIdEmpty, position));
        }
        let places = terms.iter().zip(0..);
        let mut ids: Vec<(&str, usize)> = places.map(|(term, at)| (&*term.id, at)).collect();
        ids.sort_unstable();
        let pairs = ids.iter().zip(ids.iter().skip(1));
        let repeated = pairs.filter(|(one, next)| one.0 == next.0);
        if let Some(position) = repeated.map(|(_, next)| next.1).min() {
            return Err(refusal(Error::VocabularyIdRepeated, position));
        }

        let mut parents = vec![Vec::new(); terms.len()];
        let mut apart = parents.clone();
        for (term, position) in terms.iter().zip(0..) {
            let find = |id: &str| ids.binary_search_by(|(other, _)| (*other).cmp(id)).ok();
            let numbers = |listed: &[Box<str>], code| {
                let numbers = listed.iter().map(|id| find(id));
                let numbers: Option<Vec<_>> = numbers.collect();
                numbers.map(sorted).ok_or(refusal(code, position))
            };
            let above = numbers(&term.parents, Error::VocabularyParentUnknown)?;
            let barred = numbers(&term.apart, Error::VocabularyApartUnknown)?;
            if term.apart.contains(&term.id) {
                return Err(refusal(Error::VocabularyApartItself, position));
            }
            if let Some(number) = find(&term.id) {
                put(&mut parents, number, above);
                put(&mut apart, number, barred);
            }
        }

        let above = climb(&parents).map_err(|on_loop| {
            let places = on_loop.iter().filter_map(|number| ids.get(*number));
            let first = places.map(|(_, position)| *position).min();
            refusal(Error::VocabularyLoop, first.unwrap_or_default())
        })?;
        let mut under = vec![Vec::new(); terms.len()];
        for (wider, number) in above.iter().zip(0..) {
            for wider in wider {
                if let Some(list) = under.get_mut(*wider) {
                    list.push(number);
                }
            }
        }
        Ok(Self {
            ids: ids.into_iter().map(|(id, _)| id.into()).collect(),
            above: Lists::new(&above),
            under: Lists::new(&under),
            apart: Lists::new(&apart),
        })
    }

    /// Whether the vocabulary has this term.
    pub fn knows(&self, id: &str) -> bool {
        self.number(id).is_some()
    }

    /// Whether `id` is `wider` or a kind of it, or `None` when either is unknown.
    pub fn is_a(&self, id: &str, wider: &str) -> Option<bool> {
        let (id, wider) = (self.number(id)?, self.number(wider)?);
        Some(self.above.of(id).binary_search(&wider).is_ok())
    }

    /// These terms and every one above them, each once and sorted by id. Unknown ones are skipped.
    pub fn above(&self, ids: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<&str> {
        self.reached(&self.above, ids)
    }

    /// These terms and every one under them, each once and sorted by id. Unknown ones are skipped.
    pub fn under(&self, ids: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<&str> {
        self.reached(&self.under, ids)
    }

    /// Whether a record of `has` fails a rule about `asked`, by the list of `asked` alone.
    /// `None` when nobody has given `asked` a list, or when either is unknown.
    pub fn apart(&self, asked: &str, has: &str) -> Option<bool> {
        let (asked, has) = (self.number(asked)?, self.number(has)?);
        let list = self.apart.of(asked);
        (!list.is_empty()).then(|| list.binary_search(&has).is_ok())
    }

    fn number(&self, id: &str) -> Option<usize> {
        self.ids.binary_search_by(|other| (**other).cmp(id)).ok()
    }

    fn reached(&self, lists: &Lists, ids: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<&str> {
        let known = ids.into_iter().filter_map(|id| self.number(id.as_ref()));
        let numbers = sorted(known.flat_map(|number| lists.of(number)).copied().collect());
        let ids = numbers.iter().filter_map(|number| self.ids.get(*number));
        ids.map(|id| &**id).collect()
    }
}

/// One sorted list of numbers for each term, end to end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Lists {
    ends: Box<[usize]>,
    numbers: Box<[usize]>,
}

impl Lists {
    fn new(lists: &[Vec<usize>]) -> Self {
        let ends = lists.iter().scan(0, |end, list| {
            *end += list.len();
            Some(*end)
        });
        Self {
            ends: ends.collect(),
            numbers: lists.concat().into(),
        }
    }

    fn of(&self, number: usize) -> &[usize] {
        let end = |number| self.ends.get(number).copied();
        let start = number.checked_sub(1).and_then(end).unwrap_or(0);
        let list = end(number).and_then(|end| self.numbers.get(start..end));
        list.unwrap_or_default()
    }
}

/// Each term with all that is above it, or the terms on one loop.
fn climb(parents: &[Vec<usize>]) -> Result<Vec<Vec<usize>>, Vec<usize>> {
    // A list stays empty until all of the term's parents have theirs. Then it holds the term too.
    let mut above = vec![Vec::new(); parents.len()];
    let mut open: Vec<usize> = (0..parents.len()).collect();
    while !open.is_empty() {
        let before = open.len();
        open.retain(|&number| {
            let parents = parents.get(number).into_iter().flatten();
            let lists = parents.map(|parent| above.get(*parent).filter(|list| !list.is_empty()));
            let Some(lists) = lists.collect::<Option<Vec<_>>>() else {
                return true;
            };
            let wider = lists.into_iter().flatten().copied();
            let list = sorted(wider.chain([number]).collect());
            put(&mut above, number, list);
            false
        });
        if open.len() == before {
            return Err(one_loop(parents, &open));
        }
    }
    Ok(above)
}

/// The terms on one loop. Each open term has an open parent, so going up from any never ends.
fn one_loop(parents: &[Vec<usize>], open: &[usize]) -> Vec<usize> {
    let up = |from: usize| {
        let mut parents = parents.get(from).into_iter().flatten();
        let next = parents.find(|parent| open.binary_search(parent).is_ok());
        next.copied().unwrap_or(from)
    };
    let first = open.first().copied().unwrap_or_default();
    // After as many steps as there are open terms, the walk is on the loop.
    let on_loop = open.iter().fold(first, |at, _| up(at));
    let next = |at: &usize| (*at != on_loop).then(|| up(*at));
    std::iter::successors(Some(up(on_loop)), next).collect()
}

fn put(lists: &mut [Vec<usize>], number: usize, list: Vec<usize>) {
    if let Some(slot) = lists.get_mut(number) {
        *slot = list;
    }
}

fn sorted(mut numbers: Vec<usize>) -> Vec<usize> {
    numbers.sort();
    numbers.dedup();
    numbers
}
