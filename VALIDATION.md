# Validation — 3 December 2026

- Seven Rust tests passed: exact remainder allocation, idempotent duplicates, conflicting duplicates, cutoff deferral, invalid task/cost values and zero-success behavior.
- Seven Python integration tests passed: total reconciliation, duplicates, late receipts, TSV injection rejection, fractional amounts/timezone validation and unavailable cost-per-success.
- Local HTTP API returned total recognized spend of 115,500,001 microdollars for the baseline fixture.
- Headless Chrome rendered the desktop interface, switched no-success to Unavailable, and showed one ignored duplicate receipt. At 390 px there was no horizontal page overflow. No browser page exceptions were observed.
- Desktop screenshot was visually inspected; mobile screenshot captured under local `.artifacts/`.

The executable was compiled and tested on macOS ARM64. Linux needs its own build from the included dependency-free Rust source; no Linux binary or toolchain is claimed. No live billing or financial reporting standard was validated.

Both engine and bridge additionally reject a 9,001-event fixture with one trillion microdollars per event, validating the conservative aggregate precision boundary before display.
