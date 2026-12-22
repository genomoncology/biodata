# Vocabularies

A vocabulary is a set of terms, and how they relate: which term is wider than which, and which can't stand in for which. This page shows what BioData answers about any vocabulary, and which ones it refuses. The examples are train tickets, made up for this page. BioData itself knows nothing about tickets. It only knows what the table says.

Every row below is checked against the code whenever the code changes. If they disagree, the check fails.

## The example

One small vocabulary is used for all the questions, 1 to 5.

- **Term** is the name. No two terms share one.
- **Above it** lists the wider terms right above. There can be several, or `nothing`. Leave out the ones further up, because BioData finds those itself.
- **Apart from** lists the terms that won't do when a rule asks for this one. An empty list means `nobody has said`, never "we checked, and nothing is apart". A vocabulary has no way to record that.

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| `Return ticket` | `Ticket` | nobody has said |
| `Off-peak ticket` | `Ticket` | `Platform ticket` |
| `Off-peak group ticket` | `Off-peak ticket` | nobody has said |
| `Peak ticket` | `Ticket` | `Off-peak ticket`, `Platform ticket` |
| `Early peak ticket` | `Peak ticket` | `Platform ticket` |
| `Peak return` | `Peak ticket`, `Return ticket` | nobody has said |
| `Platform ticket` | nothing | nobody has said |

A platform ticket lets you onto the platform, but not onto a train.

## 1. Is this term known?

Yes, when the vocabulary has exactly that name. A capital letter makes a difference. BioData doesn't guess what a near miss meant.

| Question | Answer |
|---|---|
| Is `Peak ticket` known? | yes |
| Is `peak ticket` known? | no |
| Is `Bus pass` known? | no |

## 2. Is this a kind of that?

Yes, when the second term is somewhere above the first, however far up. So a grandchild is a kind of its grandparent, but the grandparent isn't a kind of the grandchild. A term with two parents is a kind of both. Every term is a kind of itself.

If the vocabulary doesn't have one of the terms, the answer is `unknown term`. That isn't a no: BioData can't tell.

| Question | Answer |
|---|---|
| Is `Peak ticket` a kind of `Ticket`? | yes |
| Is `Ticket` a kind of `Peak ticket`? | no |
| Is `Peak return` a kind of `Ticket`? | yes |
| Is `Ticket` a kind of `Peak return`? | no |
| Is `Peak return` a kind of `Peak ticket`? | yes |
| Is `Peak return` a kind of `Return ticket`? | yes |
| Is `Early peak ticket` a kind of `Return ticket`? | no |
| Is `Ticket` a kind of `Ticket`? | yes |
| Is `Bus pass` a kind of `Ticket`? | unknown term |
| Is `Ticket` a kind of `Bus pass`? | unknown term |
| Is `Bus pass` a kind of `Bus pass`? | unknown term |

## 3. What is above a term?

The term itself, and every wider term, all the way up. You can ask about several terms at once. Each answer is listed once, even when there are two ways up to it. The order is always the same: A to Z, with capitals before small letters.

A term the vocabulary doesn't have is skipped, without a warning. The words "is unknown" below are this page's own note. To find out whether a term is known, ask question 1.

| Question | Answer |
|---|---|
| What is above `Peak return`? | `Peak return`, `Peak ticket`, `Return ticket`, `Ticket` |
| What is above `Ticket`? | `Ticket` |
| What is above `Early peak ticket` and `Return ticket`? | `Early peak ticket`, `Peak ticket`, `Return ticket`, `Ticket` |
| What is above `Bus pass` and `Return ticket`? | `Return ticket`, `Ticket`; `Bus pass` is unknown |
| What is above `Bus pass`? | nothing; `Bus pass` is unknown |

## 4. What is under a term?

The same, going down: the term itself, and every narrower term.

| Question | Answer |
|---|---|
| What is under `Peak ticket`? | `Early peak ticket`, `Peak return`, `Peak ticket` |
| What is under `Peak return`? | `Peak return` |
| What is under `Return ticket` and `Peak ticket`? | `Early peak ticket`, `Peak return`, `Peak ticket`, `Return ticket` |
| What is under `Bus pass`? | nothing; `Bus pass` is unknown |

## 5. A rule asks for one term, and the record has another. Are they apart?

Look at the list of the term the rule asks for, and only that list. There are four answers:

- `yes`: the list has the other term. The record doesn't meet the rule.
- `no`: there is a list, and the other term isn't on it. This record can go together with this rule.
- `nobody has said`: the list is empty. BioData doesn't know whether they can go together, and won't guess.
- `unknown term`: the vocabulary doesn't have one of the terms. This comes first, even when the list is empty.

To a program, the last two are one answer: neither yes nor no. Question 1 tells them apart.

**The order matters.** A peak train doesn't take an off-peak ticket, but an off-peak train takes a peak ticket. Being apart one way says nothing about the other way. So `Peak ticket` lists `Platform ticket`, and a rule that asks for `Platform ticket` still has no list to look at.

**Nothing is passed down.** `Peak ticket` is apart from `Off-peak ticket`. That says nothing about the kinds of either one:

- `Early peak ticket` is a kind of `Peak ticket`, with a list of its own. Early trains are half empty, so they take off-peak tickets, and the list leaves `Off-peak ticket` out.
- `Peak return` is a kind of `Peak ticket` too, but nobody has given it a list. So the answer there is `nobody has said`.
- `Off-peak group ticket` is a kind of `Off-peak ticket`. Groups may travel at any time, so the list of `Peak ticket` leaves it out. If peak trains didn't take it, the list would have to name it.

**It looks at nothing but the list.** Even a term asked about itself gets its answer from there. Whether the record is a kind of what the rule asks for is question 2.

| Question | Answer |
|---|---|
| The rule asks for `Peak ticket`. Is `Off-peak ticket` apart? | yes |
| The rule asks for `Off-peak ticket`. Is `Peak ticket` apart? | no |
| The rule asks for `Early peak ticket`. Is `Off-peak ticket` apart? | no |
| The rule asks for `Early peak ticket`. Is `Platform ticket` apart? | yes |
| The rule asks for `Peak return`. Is `Off-peak ticket` apart? | nobody has said |
| The rule asks for `Peak ticket`. Is `Off-peak group ticket` apart? | no |
| The rule asks for `Peak ticket`. Is `Peak ticket` apart? | no |
| The rule asks for `Peak return`. Is `Peak return` apart? | nobody has said |
| The rule asks for `Platform ticket`. Is `Peak ticket` apart? | nobody has said |
| The rule asks for `Peak ticket`. Is `Bus pass` apart? | unknown term |
| The rule asks for `Bus pass`. Is `Peak ticket` apart? | unknown term |
| The rule asks for `Peak return`. Is `Bus pass` apart? | unknown term |

## 6. Which vocabularies are refused?

BioData checks the whole vocabulary once, before it answers anything. If one term is wrong, it refuses all of it, so no question is ever answered from a broken vocabulary.

Each example below is a broken vocabulary, then what BioData says about it:

- **Refused with** is the reason, as a fixed label that programs use.
- **Row at fault** counts the rows of the example from 1.

BioData names one fault at a time. It looks first for a missing or repeated name, then for a wrong term in **Above it** or **Apart from**, then for a loop.

### A term has no name

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| no name | `Ticket` | nobody has said |

| Refused with | Row at fault |
|---|---|
| `vocabulary.id.empty` | 2, no name |

### Two terms share a name

The second one is at fault.

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| `Day ticket` | `Ticket` | nobody has said |
| `Day ticket` | nothing | nobody has said |

| Refused with | Row at fault |
|---|---|
| `vocabulary.id.repeated` | 3, `Day ticket` |

### The term above isn't in the vocabulary

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| `Day ticket` | `Tiket` | nobody has said |

| Refused with | Row at fault |
|---|---|
| `vocabulary.parent.unknown` | 2, `Day ticket` |

### A term is apart from one that isn't in the vocabulary

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| `Day ticket` | `Ticket` | `Night tiket` |

| Refused with | Row at fault |
|---|---|
| `vocabulary.apart.unknown` | 2, `Day ticket` |

### A term is apart from itself

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | nothing | nobody has said |
| `Day ticket` | `Ticket` | `Day ticket` |

| Refused with | Row at fault |
|---|---|
| `vocabulary.apart.itself` | 2, `Day ticket` |

### The terms go round in a loop

Going up from a term must never lead back to it. Here `Travel card` is above `Weekly card`, and `Weekly card` is above `Travel card`. The row at fault is the first one on the loop. `Day ticket` only leads to the loop, so it isn't at fault.

| Term | Above it | Apart from |
|---|---|---|
| `Day ticket` | `Travel card` | nobody has said |
| `Travel card` | `Weekly card` | nobody has said |
| `Weekly card` | `Travel card` | nobody has said |

| Refused with | Row at fault |
|---|---|
| `vocabulary.loop` | 2, `Travel card` |

A term right above itself is the shortest loop.

| Term | Above it | Apart from |
|---|---|---|
| `Ticket` | `Ticket` | nobody has said |

| Refused with | Row at fault |
|---|---|
| `vocabulary.loop` | 1, `Ticket` |
