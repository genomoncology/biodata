# Type review

For each new public type, and each change of a public type's meaning or shape. It is half a page in the ticket, under `## Type review`, and it is answered **before** the build starts. A fix that leaves names, fields and JSON alone needs none.

## The five questions

1. **Does BioData have it already,** perhaps under another name? Would this be a second way to say the same thing? Name the closest type and say why it isn't enough.
2. **How do FHIR and mCODE say it, and then the others?** Name each standard with its version, where we differ, and why. Say where two standards truly contradict each other.
3. **Which real file or consumer needs it?** Show one example that may be public. Call private ones "a consumer's file".
4. **Which fields are optional, and what does empty mean?** Tell "not stated", "not held here" and "looked for and not found" apart. Name each plain string and say why it isn't a thing.
5. **Who has to change when it changes?** List the schemas that get a new number and the consumers that publish them.

## The answer

Somebody who didn't write it says yes or no, with the reason, in the last line:

    Type review: yes, by ROLE, DATE. REASON.

- A no comes back with what would make it a yes.
- A whole new kind of thing, such as a patient, also goes to Ian in a few plain lines.
- If the build ends up with another shape, questions 4 and 5 are answered again before it lands.

## Where it stands in the flow

ticket filed, type review, build, code review, landing. The code reviewer checks that the built type is the reviewed one. Once this page has been used a few times, a check in the gate refuses a change of `schemas/ids.json` whose ticket has no such line.

## Once a quarter

Look at the whole set: which consumer makes its own types, which types nobody uses, which standard has a new version.
