import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';

const launch = (...args) => promisify(execFile)(process.execPath,
  [fileURLToPath(new URL('../../xtask.mjs', import.meta.url)), ...args],
  { cwd: import.meta.dirname, env: { ...process.env, CARGO_BUILD_TARGET: 'wasm32-unknown-unknown' } });

test('parallel callers outside games receive independent JSON results', async () => {
  const [a, b] = await Promise.all([launch('context', 'editor'), launch('plan', 'tool')]);
  assert.equal(JSON.parse(a.stdout).result.package.name, 'editor');
  assert.deepEqual(JSON.parse(b.stdout).result.selection.packages, ['tool']);
});

test('arguments with spaces stay intact and errors preserve exit code 2', async () => {
  await assert.rejects(launch('context', 'missing game'), error => {
    assert.equal(error.code, 2);
    assert.equal(JSON.parse(error.stdout).error, 'unknown package missing game');
    return true;
  });
});
