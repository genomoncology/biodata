//! Any set of terms, with what is above, under and apart from each.
//!
//! The page `specs/vocabularies.md` shows every answer and every refusal.
use crate::Error;
use std::collections::BTreeMap;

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
        /// Other names, for finding the term by words alone. Two terms may share one.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "<[_]>::is_empty")
        )]
        pub other_names: Box<[Box<str>]>,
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
///
/// # Small letters
///
/// [`named`](Self::named) and [`names`](Self::names) drop the white space (Unicode `White_Space`)
/// around the words, and give each character its own small letter, whatever stands beside it. `Ö`
/// becomes `ö`, `İ` a plain `i`, the Kelvin sign `k`, and `Σ` always `σ`. `ß` and `ς` stay.
///
/// Postgres 17 and later do the same in a UTF-8 database:
///
/// ```sql
/// regexp_replace(lower(words COLLATE pg_c_utf8), '^\s+|\s+$', '', 'g')
/// ```
///
/// Every character was compared. The two differ only on capitals newer than the server's Unicode,
/// such as Garay and Beria Erfe. `pg_unicode_fast` differs on `İ` and on a `Σ` that ends a word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vocabulary {
    /// Every id, sorted. A term's number is its place here, and never leaves this type.
    ids: Box<[Box<str>]>,
    /// Each term with all that is above it, and so for `under`.
    above: Lists,
    under: Lists,
    apart: Lists,
    /// Every id and other name in small letters, sorted, and the terms each one means.
    names: Box<[Box<str>]>,
    named: Lists,
}

impl Vocabulary {
    /// Check a list of terms once. Refuse an empty or repeated id, a blank other name, an id in
    /// `parents` or `apart` that is not in the list, a term apart from itself, and a loop.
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
        let mut names = terms.iter().map(|term| term.other_names.iter());
        if let Some(position) = names.position(|mut names| names.any(|name| name.trim().is_empty()))
        {
            return Err(refusal(Error::VocabularyOtherNameBlank, position));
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
        let (names, named): (Vec<_>, Vec<_>) = meanings(&ids, terms).into_iter().unzip();
        Ok(Self {
            ids: ids.into_iter().map(|(id, _)| id.into()).collect(),
            above: Lists::new(&above),
            under: Lists::new(&under),
            apart: Lists::new(&apart),
            names: names.into(),
            named: Lists::new(&named),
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

    /// The terms these words mean, sorted by id: those whose id they are, or else those with that
    /// other name. Empty when nobody knows the words.
    ///
    /// Capitals and outer white space don't count, as [the type](Self#small-letters) says exactly.
    pub fn named(&self, words: &str) -> Vec<&str> {
        let place = self.names.binary_search(&small(words));
        place.map_or_else(|_| Vec::new(), |place| self.listed(self.named.of(place)))
    }

    /// Every id and other name in small letters, sorted, with what `named` answers for it.
    pub fn names(&self) -> impl Iterator<Item = (&str, Vec<&str>)> {
        let names = self.names.iter().zip(0..);
        names.map(|(name, place)| (&**name, self.listed(self.named.of(place))))
    }

    fn number(&self, id: &str) -> Option<usize> {
        self.ids.binary_search_by(|other| (**other).cmp(id)).ok()
    }

    fn reached(&self, lists: &Lists, ids: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<&str> {
        let known = ids.into_iter().filter_map(|id| self.number(id.as_ref()));
        self.listed(&sorted(
            known.flat_map(|number| lists.of(number)).copied().collect(),
        ))
    }

    fn listed(&self, numbers: &[usize]) -> Vec<&str> {
        let ids = numbers.iter().filter_map(|number| self.ids.get(*number));
        ids.map(|id| &**id).collect()
    }
}

/// The words without outer white space, and each character as its own small letter.
fn small(words: &str) -> Box<str> {
    let letters = words.trim().chars();
    // Only `İ` has more than one: an `i` and a dot above it, which Postgres leaves out.
    letters.filter_map(|c| c.to_lowercase().next()).collect()
}

/// Every id and other name in small letters, with the numbers of the terms it means. An id wins.
fn meanings(ids: &[(&str, usize)], terms: &[VocabularyTerm]) -> BTreeMap<Box<str>, Vec<usize>> {
    let (mut own, mut other) = (BTreeMap::new(), BTreeMap::new());
    for ((id, _), number) in ids.iter().zip(0..) {
        let numbers: &mut Vec<_> = own.entry(small(id)).or_default();
        numbers.push(number);
    }
    for ((_, position), number) in ids.iter().zip(0..) {
        let term = terms.get(*position).into_iter();
        let names = term.flat_map(|term| &term.other_names);
        for name in names.map(|name| small(name)) {
            let numbers: &mut Vec<_> = other.entry(name).or_default();
            numbers.push(number);
        }
    }
    other.retain(|name, _| !own.contains_key(name));
    // The numbers came in order, so the same name twice on one term stands side by side.
    other.values_mut().for_each(Vec::dedup);
    own.append(&mut other);
    own
}

/// One sorted list of numbers for each term, or for each name, end to end.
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
