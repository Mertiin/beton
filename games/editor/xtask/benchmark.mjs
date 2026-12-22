// Warm local checks. Record only sizes, timings and tool versions.
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const state = join(root, 'games/editor/xtask/state/benchmarks');
const [mode, id, ...rest] = process.argv.slice(2);
assert([undefined, '--snapshot', '--checkout'].includes(mode) && !rest.length);
if (mode === '--checkout') assert(/^ci-[a-zA-Z0-9]{6}$/.test(id), 'Expected local checkout ID');
else assert.equal(id, undefined);
const cwd = mode === '--checkout' ? join(root, 'target', id, 'checkout')
  : mode === '--snapshot' ? join(import.meta.dirname, 'target/regression') : root;
function run(bin, args, env = process.env) {
  const start = performance.now();
  const p = spawnSync(bin, args, { cwd, env, timeout: 600_000 });
  if (p.error) throw p.error;
  if (p.status !== 0) throw Error(p.stderr.toString().slice(-800));
  return { text: p.stdout.toString().trim(), ms: Math.round(performance.now()-start),
    bytes: p.stdout.length + p.stderr.length };
}
if (mode === '--checkout') {
  assert.equal(run('git', ['status', '--porcelain']).text, '', 'Dirty verification checkout');
  assert.equal(run('git', ['rev-parse', '--show-prefix']).text, '', 'Expected a separate repository');
}
const result = {
  revision: run('git', ['rev-parse', 'HEAD']).text, snapshot: cwd !== root,
  rust: run('rustc', ['--version']).text, cargo: run('cargo', ['--version']).text,
  node: process.version, os: process.platform, cache: 'warm', samples: 3,
  dev_debug: process.env.CARGO_PROFILE_DEV_DEBUG ?? 'default',
  test_debug: process.env.CARGO_PROFILE_TEST_DEBUG ?? 'default',
  tokens: null, cost: null, provider_cache: null, cases: [],
};
const median = values => values.sort((a,b) => a-b)[1];
for (const [pkg, name] of [
  ['meridian', 'continuous_and_replayed'],
  ['burrow', 'same_inputs_reproduce_cave_and_weapons'],
  ['editor', 'plugin_dll_registers_and_reload_keeps_spin_json'],
]) {
  const args = ['test', '--locked', '-p', pkg, name];
  const env = { ...process.env, CARGO_TARGET_DIR: join(cwd, 'games/editor/xtask/target/checks', result.snapshot ? 'workspace' : pkg) };
  delete env.MINES_AUTO_JOIN;
  delete env.CARGO_BUILD_TARGET;
  const sample = () => {
    const r = run('cargo', args, env);
    assert(r.text.split('\n').some(line => line.startsWith('test ') && line.trim().endsWith(name+' ... ok')), name);
    return r;
  };
  sample();
  const runs = [sample(), sample(), sample()];
  result.cases.push({pkg, name, success:true, input_bytes:Buffer.byteLength(JSON.stringify(args)),
    median_ms:median(runs.map(r=>r.ms)), median_output_bytes:median(runs.map(r=>r.bytes))});
}
mkdirSync(state, {recursive:true});
writeFileSync(join(state, Date.now()+'.json'), JSON.stringify(result), {flag:'wx'});
console.log(JSON.stringify(result));
