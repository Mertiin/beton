// Assemble the reusable workflow and both callers into one reviewable Git patch.
// Only write under this tool's ignored target directory.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const here = import.meta.dirname;
const root = resolve(here, '../../..');
const read = file => readFileSync(join(here, file), 'utf8').replaceAll('\r\n', '\n');
const path = '.github/workflows/verify.yml';
const lines = read('verify.yml.example').trimEnd().split('\n');
const patch = [
  `diff --git a/${path} b/${path}`,
  'new file mode 100644',
  '--- /dev/null',
  `+++ b/${path}`,
  `@@ -0,0 +1,${lines.length} @@`,
  ...lines.map(line => '+' + line),
  read('release-gates.patch').trimEnd(),
  '',
].join('\n');
const installed = existsSync(join(root, path));
execFileSync('git', ['apply', '--check', '--whitespace=error', ...(installed ? ['--reverse'] : []), '-'], {
  cwd: root, input: patch, stdio: ['pipe', 'inherit', 'inherit'],
});
const output = join(here, 'target', 'ci.patch');
mkdirSync(join(here, 'target'), {recursive:true});
writeFileSync(output, patch);
console.log(JSON.stringify({checked:true, applied:installed, output}));
