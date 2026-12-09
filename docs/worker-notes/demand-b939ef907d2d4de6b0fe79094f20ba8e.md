Task COMPRESSIBLE-NPM-PUBLISH-JOB-SAFE: plan.
Make npm.yml tag/manual split; add tools/check_npm_workflow.py with --self-test; hook into gate.sh.
Why: manual runs must dry-run only; publish only on npm-v tag, env npm.
- gate: all steps pass up to lint standard v1 (check_lints); investigating whether my new py file causes it
