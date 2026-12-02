I will address the reported 416-line change exceeding the 400-line budget.
I will inspect the normal shock Go implementation and tests and reduce duplication within the four task files.
I will preserve behavior and coverage, run focused Go tests, then run the declared project gate.
Reduced the four Go files from 416 to 391 lines; preserved all fixture counts and property checks. Focused race tests are running.
Focused race tests passed, including all 1098 float64 and 1092 float32 fixture rows; the full gate is running.
