Task COMPRESSIBLE-NPM-PUBLISH-JOB-SAFE: plan.
Make npm.yml tag/manual split; add tools/check_npm_workflow.py with --self-test; hook into gate.sh.
Why: manual runs must dry-run only; publish only on npm-v tag, env npm.
