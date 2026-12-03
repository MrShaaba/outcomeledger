# OutcomeLedger

An offline cost-per-outcome workbench. Rust standard-library accounting engine; Python 3 standard-library HTTP/JSON bridge; vanilla HTML/CSS/JavaScript visual interface. No packages, AI inference, network calls or real billing data.

```sh
./build.sh
python3 -m unittest discover -s tests
python3 server.py
```

Open http://localhost:4333. A Rust compiler and Python 3 must already exist on an offline machine. `build.sh` uses `rustc` on PATH, or the existing portfolio toolchain when available. No compiler is downloaded automatically. Binaries must be compiled for the target OS/architecture; the local macOS executable is not a Linux distribution.

Load baseline, duplicate, late-receipt and no-success examples. Edit overhead or the JSON ledger, reconcile, inspect cost bars and task outcomes, filter tasks and export a report. Import accepts the input schema, not the wrapper of an exported report: use its `input` member.

## Accounting contract

All amounts are non-negative integer USD microdollars (one dollar = 1,000,000). Event IDs are immutable: equal duplicates are ignored, conflicting duplicates reject the input. Only events both occurred and received at or before `asOf` are recognized. Later arrivals remain deferred; change the cutoff to recognize them. A receipt more than one hour after occurrence is reported as late. These are explicit synthetic accounting rules, not a formal financial reporting standard.

Shared overhead is split equally across all declared tasks. Integer remainder microdollars are allocated to sorted task IDs, so the allocation reconciles exactly. Retry cost means direct cost with attempt > 1. Task outcomes are supplied snapshots, not inferred or validated execution outcomes. Spend per success divides **all recognized spend including failed/pending work** by the count of successful tasks. Zero successful tasks produces unavailable, never zero. The displayed ratio may be fractional; underlying amounts remain exact integers. Attempts count distinct recognized attempt IDs per task.

Inputs are bounded to 1,000 tasks / 100,000 input events / 10 MB HTTP payload. Both Python and Rust reject inputs whose overhead plus all submitted event amounts exceeds 9,000,000,000,000,000 microdollars, below JavaScript’s largest exact integer. This conservative bound includes duplicate and deferred receipts, before deduplication or cutoff filtering. Each event and the overhead are individually limited to 1,000,000,000,000 microdollars. Decimal overhead entry accepts at most six places and is converted to integer microdollars before submission. A strict Python schema normalizes records to TSV and invokes the Rust binary without a shell. The process has a 10-second timeout. Unknown task references, invalid IDs, negative/fractional amounts and timestamps without a timezone reject. The Rust core independently validates its input.

This prototype uses invented fixtures only and has not been validated for production use. Future product work includes durable period closing, cost categories, currency handling, streaming import and alternate allocation methods. The current server is loopback-only, single-user, with no database or authentication. Browser state is not persisted.
