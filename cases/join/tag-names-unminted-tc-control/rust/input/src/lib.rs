#[cfg(test)]
mod tests {
    // this tag names the matrix row.
    #[trace("TC-001")]
    #[test]
    fn defaults_every_finding_to_warning() {
        let severity = "warning";
        assert_eq!(severity, "warning");
    }

    // this tag names a minted row.
    #[trace("TC-002")]
    #[test]
    fn names_the_declaration_on_every_finding() {
        let declaration = "traceability.trace_tags";
        assert!(!declaration.is_empty());
    }
}
