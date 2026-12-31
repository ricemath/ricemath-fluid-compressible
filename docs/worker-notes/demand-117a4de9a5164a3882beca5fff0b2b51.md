I will inspect the listed install pages and existing page validation before editing.
I will update outdated registry wording and ensure install commands precede source build steps.
I will add focused regression coverage only if the checker lacks the requested behavior.
I will run the focused page checker and associated tests, then record the evidence.
The page checker already had the NuGet regression case; I fixed its Ruff line-length and assertion findings and added checks for unreleased wording.
I updated the registry claims and install sections across the user pages; existing C# author metadata is Kevin J. Rice.
The page self-test and all 35 user-page checks pass, and Ruff plus the repository lint checker pass for the changed checker.
I am reviewing the final diff and recording that the full gate was not run because this task explicitly forbids it in-session.
