//! The published JSON Schema documents, carried in the crate.

/// Every published schema as an `(id, document)` pair, in ascending ID order.
///
/// Each document is the exact text of its file under `schemas/`, so a consumer
/// that serves a `biodata.*` ID can serve these bytes unchanged.
#[must_use]
pub fn published() -> &'static [(&'static str, &'static str)] {
    include!("../schemas/published.rs")
}
