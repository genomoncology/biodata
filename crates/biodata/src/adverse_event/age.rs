//! Publisher age codes for a FAERS patient onset interval.
crate::wire_enum! {
/// Units of age at onset from openFDA's `patientonsetageunit` code.
FaersAgeUnit {
    /// Decade.
    Decade => "800",
    /// Year.
    Year => "801",
    /// Month.
    Month => "802",
    /// Week.
    Week => "803",
    /// Day.
    Day => "804",
    /// Hour.
    Hour => "805",
}
}
