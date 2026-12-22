// Replay a local browser duel without starting a browser or contacting a relay.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import assert from 'node:assert/strict';

const id = process.argv[2];
assert(/^burrow-\d+$/.test(id), 'Expected the Burrow replay ID from browser-check');
const cwd = fileURLToPath(new URL('../../../', import.meta.url));
const env = { ...process.env,
  CARGO_TARGET_DIR: join(import.meta.dirname, 'target/checks/burrow'),
  BURROW_TEST_REPLAY: join(import.meta.dirname, 'state/replays', id+'.json') };
delete env.CARGO_BUILD_TARGET;
const name = 'online::recorded_browser_duel';
const run = spawnSync('cargo', ['test','--locked','-p','burrow','--bin','burrow',name,'--','--exact'],
  {cwd, env, encoding:'utf8', stdio:['ignore','pipe','inherit']});
if (run.error) throw run.error;
const success = run.status === 0 && run.stdout.includes('test '+name+' ... ok');
if (!success) process.stderr.write(run.stdout.slice(-1200));
console.log(JSON.stringify({id,success}));
process.exitCode = success ? 0 : 1;
