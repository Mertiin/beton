// Type-check a downstream caller against the actual release-profile metadata.
import {spawnSync} from 'node:child_process';
import {mkdirSync, mkdtempSync, rmSync} from 'node:fs';
import {dirname, join, resolve} from 'node:path';
import assert from 'node:assert/strict';

const cwd = resolve(import.meta.dirname, '../../..');
const target = join(import.meta.dirname,'target/checks/workspace');
const env = {...process.env, CARGO_TARGET_DIR:target};
delete env.CARGO_BUILD_TARGET;
mkdirSync(target,{recursive:true});
const out = mkdtempSync(join(target,'probe-'));
const probes = [
  ['inspection','inspect_json',`pub fn inspect(session: &beton::Session, registry: &beton::ComponentRegistry) -> String {
    session.inspect_json(registry)
}`],
  ['automation','step_fixed',`pub fn step<G: beton::Game>(session: &mut beton::Session, game: &mut G) {
    session.step_fixed(game, 0.01, &[]).unwrap()
}`],
  ['automation','FrameInput','pub fn event() { let _ = beton::FrameInput::Primary(true); }','E0433'],
];
function run(bin,args,input) {
  const child = spawnSync(bin,args,{cwd,env,input,encoding:'utf8',maxBuffer:32*1024*1024,
    stdio:['pipe','pipe',bin==='cargo'?'inherit':'pipe']});
  if(child.error)throw child.error;
  assert.notEqual(child.status,null,bin+' interrupted');
  return child;
}
try {
  for(const platform of [[],['--target','wasm32-unknown-unknown']]){
    for(const feature of [null,'inspection','automation']){
      const build = run('cargo',['check','--release','--locked','-p','beton','--lib',
        '--message-format=json-render-diagnostics',...platform,...(feature?['--features',feature]:[])]);
      assert.equal(build.status,0,'Cargo check failed');
      const lib = build.stdout.trim().split('\n').map(line=>JSON.parse(line))
        .find(m=>m.reason==='compiler-artifact' && m.target.name==='beton' && m.target.kind.includes('lib'));
      const meta = lib.filenames.find(f=>f.endsWith('.rmeta'));
      for(const [name,method,source,missing='E0599'] of probes){
        const enabled = feature===name;
        assert.equal(lib.features.includes(name),enabled);
        const probe = run('rustc',['--edition=2021','--crate-type=lib','--emit=metadata',
          '--out-dir',out,'--extern','beton='+meta,'-L','dependency='+dirname(meta),
          ...(platform.length?['-L','dependency='+join(target,'release/deps')]:[]),
          '--error-format=json',...platform,'-'],source);
        if(enabled)assert.equal(probe.status,0,probe.stderr);
        else {
          assert.equal(probe.status,1,'Unexpected API availability: '+method);
          const diagnostics = probe.stderr.trim().split('\n').map(line=>JSON.parse(line))
            .filter(d=>d.level==='error' && d.code);
          assert.equal(diagnostics.length,1,probe.stderr);
          assert.equal(diagnostics[0].code.code,missing,probe.stderr);
          assert.ok(diagnostics[0].message.includes(method),probe.stderr);
        }
      }
      console.log(JSON.stringify({target:platform[1]??'native',feature,success:true}));
    }
  }
} finally {
  rmSync(out,{recursive:true});
}
