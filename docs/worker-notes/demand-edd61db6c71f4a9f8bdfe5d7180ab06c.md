# Worker notes: COMPRESSIBLE-GITHUB-GATE-RUNS-IN-THE-SHARED-IMAGE
- Plan: ci.yml gate job -> image digest, checkout fetch-depth 0, safe.directory, drop tool installs.
- gate-setup.sh -> keep only Cargo.lock fetch (proven text from task).
- gate-prerequisites.mjs: drop tool-install cases, add image/checkout/safe.directory/no-install cases.
- Other gate jobs: grep for tools/gate.sh in workflows; edit only those run steps.
- Not touching tools/gate.sh. Run node --test on the .mjs file only (no full gate).
- Edited ci.yml, gate-setup.sh, gate-prerequisites.mjs. Running node --test now.
- node --test: 98 pass 0 fail. gate.sh untouched. Committing.
- Last: ci.yml/gate-setup.sh were already in wip commit a585ad53; HEAD a04914c1 adds prerequisites tests. Done.
