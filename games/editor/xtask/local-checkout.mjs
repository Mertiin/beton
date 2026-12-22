// Materialize a disposable source tree. No remote, user index or branch changes.
import {execFileSync} from 'node:child_process';
import {copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, writeFileSync} from 'node:fs';
import {dirname, join, resolve} from 'node:path';
import assert from 'node:assert/strict';

const root = resolve(import.meta.dirname, '../../..');
const env = {...process.env};
for (const key of Object.keys(env)) if (/^GIT_/i.test(key)) delete env[key];
const git = (cwd, ...args) => execFileSync('git', args, {cwd, env, encoding:'utf8'}).trimEnd();
const list = (...args) => git(root, 'ls-files', '-z', ...args).split('\0').filter(Boolean);
assert(!git(root, 'ls-files', '-u'), 'Resolve conflicts before taking a snapshot');
const tracked = list('--cached', '--', '.github/workflows', '.gitignore', 'Cargo.toml',
  'Cargo.lock', 'assets', 'crates', 'games');
const extra = list('--others', '--exclude-standard', '--', '.github/workflows/verify.yml',
  'crates/beton/build.rs', 'crates/beton/src', 'games/xtask.mjs', 'games/editor/xtask',
  'games/editor/project/project.json', 'games/editor/project/scenes/main.scene.json',
  'games/editor/project/assets/*.png', 'games/editor/project/assets/*.jpg',
  ...['editor','burrow','meridian','sample_game','worms'].flatMap(game =>
    ['Cargo.toml','src','tests','index.html','Trunk.toml'].map(file => 'games/'+game+'/'+file)),
  'games/burrow/online.js', 'games/burrow/relay/server.mjs', 'games/burrow/relay/package*.json',
  'games/worms/assets/ui_panel.png', 'games/worms/assets/ui_slot.png',
  'games/worms/assets/worm-scout.png', 'games/worms/assets/wind.png');
const files = [...new Set([...tracked, ...extra])].filter(file => existsSync(join(root,file))).sort();
assert(files.includes('games/editor/project/scenes/main.scene.json'), 'Missing editor test scene');
const parent = join(root,'target');
mkdirSync(parent,{recursive:true});
const dir = mkdtempSync(join(parent,'ci-'));
const source = join(dir,'source');
const checkout = join(dir,'checkout');
for (const file of files) {
  const path = join(root,file);
  assert(lstatSync(path).isFile(), 'Expected regular file: '+file);
  mkdirSync(dirname(join(source,file)),{recursive:true});
  copyFileSync(path,join(source,file));
}
mkdirSync(checkout);
git(checkout,'init','-q');
// Match Linux checkout semantics even when the source has Windows line endings.
git(checkout,'config','core.autocrlf','input');
git(source,'--git-dir='+join(checkout,'.git'),'--work-tree='+source,'add','-f','--','.');
const tree = git(checkout,'write-tree');
const revision = git(checkout,'-c','user.name=Local QA','-c','user.email=qa@localhost',
  'commit-tree',tree,'-m','Disposable local verification');
git(checkout,'update-ref','HEAD',revision);
// The temporary source directory has different stat data from the checkout.
git(checkout,'read-tree','--empty');
git(checkout,'read-tree','HEAD');
git(checkout,'checkout-index','--all','--index');
assert.equal(git(checkout,'status','--porcelain'),'');
const manifest = join(dir,'inputs.json');
writeFileSync(manifest, JSON.stringify({base:git(root,'rev-parse','HEAD'),revision,tree,extra,files},null,2));
console.log(JSON.stringify({checkout,manifest,revision,tree,files:files.length,untracked:extra.length}));
