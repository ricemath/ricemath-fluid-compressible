Implement the Go user document, checked examples, and README link within the assigned paths.
Read the plan and existing APIs first, then write document checks before the document to establish failure.
Verify example outputs against generated fixtures, exercise drift detection, and run the project gate.
Keep implementation and fixture files unchanged; record validation and any blockers here.
Read the plan, provenance, Go implementation, and first generated fixture rows; documentation will reuse the existing 50-function replay map.
Added document checks first and started their expected missing-document failure; generated example arguments and numeric Output lines directly from values.tsv.
The initial document test failed on the missing document as required. Added all requested document sections, 50 API mappings, five examples, and exactly the README paragraph; focused race tests and lint are running.
Root-level goimports could not infer the package name from the module path ending in /go; added its explicit fluidcompressible import name. Linter cache writes need a temporary cache directory in this sandbox.
