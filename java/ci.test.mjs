import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { main } from './ci.mjs';

const version = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1];

async function publishWith(status, action) {
  const previousEnv = process.env;
  const previousFetch = globalThis.fetch;
  process.env = { GITHUB_EVENT_NAME: 'push', GITHUB_REF: `refs/tags/v${version}` };
  let requests = 0;
  globalThis.fetch = async (url, options) => {
    requests++;
    assert.equal(options.method, 'HEAD');
    assert.ok(url.endsWith(`/${version}/ricemath-fluid-compressible-${version}.pom`));
    return new Response(null, { status });
  };
  try { await action(() => requests); }
  finally { process.env = previousEnv; globalThis.fetch = previousFetch; }
}

test('existing Central version skips signing and uploading without secrets', async () => {
  await publishWith(200, async requests => {
    await main('publish');
    assert.equal(requests(), 1);
  });
});

test('missing secret names the required secret without publishing', async () => {
  await publishWith(404, async requests => {
    await assert.rejects(main('publish'), /missing secret MAVEN_CENTRAL_USERNAME/);
    assert.equal(requests(), 1);
  });
});

test('Central outage fails closed rather than attempting a duplicate publication', async () => {
  await publishWith(503, async () => {
    await assert.rejects(main('publish'), /version check failed: HTTP 503/);
  });
});

test('manual runs, branches and mismatched versions cannot publish', async () => {
  await publishWith(200, async requests => {
    for (const [event, ref] of [['workflow_dispatch', `refs/tags/v${version}`],
      ['push', 'refs/heads/main'], ['push', 'refs/tags/v0.0.0']]) {
      process.env.GITHUB_EVENT_NAME = event;
      process.env.GITHUB_REF = ref;
      await assert.rejects(main('publish'), /requires a push/);
    }
    assert.equal(requests(), 0);
  });
});
