I will continue the existing C number forms implementation without changing the task plan.
I will reproduce the retained release-header and header/export failures, then fix their causes.
I will run focused tests and relevant lint/generator checks; the full gate is reserved for the factory.
The release test already expects eight headers; the export-check unit test omits the number-forms header from its explicit list. Focused reproductions are running before that list is corrected.
The test runner wrapper needs --full for this Rust project; default affected selection incorrectly passes pytest options to cargo. Added a regression that checks the generated ratio/i64 declarations without needing a prebuilt library, so omission cannot silently skip again.
The new regression failed before the header-list fix. After adding the generated header, all four export-check tests pass against a freshly built release library; the generator check, formatting, and focused Ruff check also pass. Focused Rust tests and lint checks are in progress.
