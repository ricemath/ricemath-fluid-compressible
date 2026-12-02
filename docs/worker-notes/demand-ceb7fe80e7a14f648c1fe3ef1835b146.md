This attempt addresses the 400-line post-check budget for the Go documentation row.
I will preserve the five examples and document checks while reducing redundant document layout.
Only the assigned documentation/example files and this required work record will change.
Focused Go tests and the repository gate will verify the reduced result.
The five examples and two document tests pass; reflowed prose and shortened optional command/import presentations to meet the line budget without changing checked snippets.
Output mutation failed with the exact document line as required and was restored; gate reached Go lint but staticcheck hit a read-only cache, so retrying with a writable temporary cache.
