I will inspect the worked examples test and page handling first.
I will trace the missing path from test to the page location.
I will make the smallest in-scope fix and run focused checks.
I will record any failed command and next action here.
The package archive omits docs/pages by Cargo include rules; the test unwrapped a missing path.
I changed the test to skip only when package archive lacks repository docs; checkout still validates exact results.
Next I will run focused test and formatting checks, then inspect diff.
Focused test passes, and cargo fmt check passes. Diff check is clean.
The source checkout still checks all three printed lines; packaged archive skips because docs are absent by manifest design.
