I will inspect the listed install pages and existing page validation before editing.
I will update outdated registry wording and ensure install commands precede source build steps.
I will add focused regression coverage only if the checker lacks the requested behavior.
I will run the focused page checker and associated tests, then record the evidence.
The page checker already had the NuGet regression case; I fixed its Ruff line-length and assertion findings and added checks for unreleased wording.
I updated the registry claims and install sections across the user pages; existing C# author metadata is Kevin J. Rice.
The page self-test and all 35 user-page checks pass, and Ruff plus the repository lint checker pass for the changed checker.
I am reviewing the final diff and recording that the full gate was not run because this task explicitly forbids it in-session.
- 2026-12-31T10:30:02Z launcher: no commit for 60 s; 309 s elapsed. Files changed so far: README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-117a4de9a5164a3882beca5fff0b2b51.md, java/README.md, kotlin/README.md, perl/README.md.
