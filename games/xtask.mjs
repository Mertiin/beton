// Keep the game workspace free of extra Cargo packages. No npm install needed.
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, rmdirSync, unlinkSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const cwd = fileURLToPath(new URL('.', import.meta.url));
const target = join(cwd, 'editor', 'xtask', 'target');
const windows = process.platform === 'win32';
// A user's web build target must never select the launcher or native checks.
delete process.env.CARGO_BUILD_TARGET;

function run(command, args) {
  const child = spawnSync(command, args, { cwd, stdio: 'inherit' });
  if (child.error) throw child.error;
  return child.status ?? 1;
}

function main(args) {
  const build = spawnSync('cargo', ['build', '--quiet', '--locked',
    '--message-format=json-render-diagnostics', '--target', 'host-tuple',
    '--manifest-path', 'editor/xtask/Cargo.toml', '--target-dir', target],
    { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  if (build.error) throw build.error;
  if (build.status !== 0) return build.status ?? 1;
  const binary = build.stdout.trim().split('\n').map(line => JSON.parse(line))
    .find(m => m.reason === 'compiler-artifact' && m.target.name === 'beton-xtask' && m.executable)?.executable;
  if (!binary) throw new Error('Cargo did not produce beton-xtask');
  if (!windows) return run(binary, args);

  // Windows locks running executables. Leave Cargo free to rebuild during verify.
  const dir = mkdtempSync(join(target, 'run-'));
  const runner = join(dir, 'xtask.exe');
  try {
    copyFileSync(binary, runner);
    try {
      return run(runner, args);
    } finally {
      unlinkSync(runner);
    }
  } finally {
    rmdirSync(dir);
  }
}

process.exitCode = main(process.argv.slice(2));
