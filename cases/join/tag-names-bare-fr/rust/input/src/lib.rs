//! The shape is taken from ecaz/src/tests/ec_distann_basic.rs:767 — a `//`
//! comment carrying a BARE requirement id, inside the test body, on the
//! assertion it justifies. Here the id is written as the test's attribute,
//! which is where Rust makes a marker of a test.
//!
//! The tag BINDS. The marker admits `FR-\d+` and the enclosing symbol is
//! a test function, so this is a healthy binding by every measure the engine
//! has: the census counts it, and it counts it as bound. What it binds to is an
//! id the declaration never minted.
//!
//! MIXED on purpose — one bare requirement id beside one minted test-case id.

#[cfg(test)]
mod tests {
    // every finding defaults to warning.
    #[trace("FR-001")]
    #[test]
    fn defaults_every_finding_to_warning() {
        let severity = "warning";
        assert_eq!(severity, "warning");
    }

    // the row's own minted id, which the declaration can join.
    #[trace("TC-002")]
    #[test]
    fn names_the_declaration_on_every_finding() {
        let declaration = "traceability.trace_tags";
        assert!(!declaration.is_empty());
    }
}
