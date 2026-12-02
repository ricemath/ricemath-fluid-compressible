This attempt addresses the 400-line post-check budget for the Go documentation row.
I will preserve the five examples and document checks while reducing redundant document layout.
Only the assigned documentation/example files and this required work record will change.
Focused Go tests and the repository gate will verify the reduced result.
The five examples and two document tests pass; reflowed prose and shortened optional command/import presentations to meet the line budget without changing checked snippets.
Output mutation failed with the exact document line as required and was restored; gate reached Go lint but staticcheck hit a read-only cache, so retrying with a writable temporary cache.
- 2026-12-02T22:08:41Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-ceb7fe80e7a14f648c1fe3ef1835b146.md, go/docs_test.go, go/example_test.go.
Finished: all gate checks pass with the writable cache and end GATE GREEN; five examples, both document tests and the output-mutation check pass their expected outcomes; retained all required content within 400 lines.
