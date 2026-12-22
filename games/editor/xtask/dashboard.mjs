// Offline, redacted projection of this worktree's local evidence.
import {existsSync, readFileSync, readdirSync, statSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('state/',import.meta.url));
function rows(kind){
 const dir=join(root,kind);
 if(!existsSync(dir))return [];
 return readdirSync(dir).filter(f=>/^[\w-]+\.json$/.test(f)).map(f=>{
  const path=join(dir,f);
  return {data:JSON.parse(readFileSync(path,'utf8')),time:statSync(path).mtimeMs,ref:kind+'/'+f};
 }).sort((a,b)=>b.time-a.time);
}
const e=x=>String(x??'—').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const date=t=>new Date(t).toLocaleString('sv-SE');
const status=x=>x===true?'<b>Godkänd</b>':x===false?'<b class="bad">Fel</b>':'Okänd';
const hand=rows('handoffs')[0]?.data;
const benchmark=rows('benchmarks')[0]?.data;
const history=rows('reports'),games=rows('browser'),relay=rows('relay');
const suites = [false,true].map(snapshot=>history.find(({data:d})=>
 Boolean(d.snapshot)===snapshot && !d.gate_probe &&
 d.checks.some(c=>c.package==='tool') && d.checks.length+d.skipped>1
)).filter(Boolean);
const current=new Map();
for(const row of games){
 const key=row.data.game+' / '+row.data.kind+' / '+row.data.build;
 if(!current.has(key))current.set(key,row);
}
function table(headers,items){
 return items.length?'<div class="scroll"><table><thead><tr>'+headers.map(h=>'<th>'+e(h)+'</th>').join('')+'</tr></thead><tbody>'+items.map(cells=>'<tr>'+cells.map(c=>'<td>'+c+'</td>').join('')+'</tr>').join('')+'</tbody></table></div>':'<p>Ingen körning registrerad.</p>';
}
const html=`<!doctype html><html lang="sv"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self' file:; style-src 'unsafe-inline'">
<title>Beton · Lokal testöversikt</title>
<style>
*{box-sizing:border-box}body{margin:auto;padding:32px 5%;max-width:1260px;background:#f6f7f3;color:#19363a;font:16px/1.55 system-ui}header{background:#102f36;color:white;border-radius:16px;padding:26px 32px}small{color:#54706d}header small{color:#96e9c7;letter-spacing:2px}h1{font-size:clamp(28px,5vw,45px);line-height:1.15;margin:12px 0}h2{margin:34px 0 12px;font-size:23px}h3{margin:0 0 6px}p{overflow-wrap:anywhere}article,.scroll{background:white;border:1px solid #d5dfd9;border-radius:12px;overflow:auto}article{padding:18px}table{width:100%;border-collapse:collapse;font-size:14px;text-align:left}th,td{padding:12px;border-bottom:1px solid #e1e9e5}th{background:#e5eee9}b{color:#087356}.bad{color:#ac311a}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(280px,100%),1fr));gap:16px}img{width:100%;border-radius:8px;display:block;margin:10px 0}a{color:#056953}code{overflow-wrap:anywhere}
</style><header><small>BETON / LOKAL RAPPORT</small><h1>Testöversikt</h1>Uppdaterad ${date(Date.now())} · Tidigare körningar i den här arbetskopian</header>
<h2>Fortsätt arbetet</h2><article><h3>${e(hand?.game)}</h3><p>${e(hand?.next)}</p><small>${e(hand?.pending)}</small></article>
${suites.length?'<h2>Senaste verifiering med verktyg och paket</h2>'+table(['Källa','Tid','Utfall','Godkända steg','Godkända tester','Revision'],suites.map(({data:d,time,ref})=>[
 '<a href="'+ref+'">'+(d.snapshot?'Isolerad kopia':'Arbetskopia')+'</a>',date(time),status(d.success),
 d.checks.filter(c=>c.success).length+' / '+(d.checks.length+d.skipped),
 e(d.checks.reduce((n,c)=>n+c.passed_tests,0)),e(d.revision.slice(0,8))
])):''}
<h2>Webbläsare</h2><div class="grid">${[...current.values()].filter(r=>r.data.build==='local').map(({data:d,ref,time})=>{
 const image=ref.replace(/\.json$/,'.png');
 return '<article><h3>'+e(d.game)+' · '+e(d.kind)+'</h3>'+status(d.success)+' · '+date(time)+(existsSync(join(root,image))?'<a href="'+image+'"><img alt="Spelbild" src="'+image+'"></a>':'')+'<p>'+e(d.interaction||d.failure)+'</p><small>Matchande meddelanden '+e(d.matched_frames)+' · P95 för webbläsarens bildanrop '+e(d.raf?.p95_ms)+' ms</small></article>';
}).join('')}</div>
<p>Bildanrop visar webbläsarens schemaläggning. CPU-tiden summerar webbläsarens processer under 30 bildintervall. GPU-tid och totalt minne saknar mätvärden. Manuellt angivna webbbyggen utelämnas.</p>
${table(['Spel','Test','P50 ms','P95 ms','P99 ms','JS-heap i MiB','Huvudtråd i ms','CPU i ms','Återspelning'],[...current.values()].filter(r=>r.data.build==='local').map(({data:d})=>[e(d.game),e(d.kind),e(d.raf?.p50_ms),e(d.raf?.p95_ms),e(d.raf?.p99_ms),e(d.js_heap_bytes?(d.js_heap_bytes/1048576).toFixed(1):null),e(d.main_thread_task_ms),e(d.cpu_time_ms),d.replay?status(d.replay_verified):'–']))}
<h2>Senaste jämförelsemätning</h2>${benchmark?table(['Paket','Test','Median i ms','Utdata i byte'],benchmark.cases.map(d=>[e(d.pkg),e(d.name),e(d.median_ms),e(d.median_output_bytes)])):'Ingen mätning ännu.'}
<h2>Burrow · lokalt nätverk</h2>${table(['Tid','Utfall','Sekunder','Meddelanden','P95 intervall','Seed'],relay.slice(0,6).map(({data:d,time})=>[date(time),status(d.success),e(d.seconds),e(d.frames),e(d.p95_interval_ms)+' ms',e(d.seed)]))}
<h2>Senaste Cargo-kontroller</h2>${table(['Tid','Källa','Paket','Utfall','Godkända tester','Överhoppade steg','Tid i ms','Revision'],history.slice(0,12).map(({data:d,time})=>[date(time),d.gate_probe?"Avsiktligt fel i kopia":d.inspection?"Kopia med E1":d.snapshot?'Isolerad kopia':'Arbetskopia',e([...new Set(d.checks.map(c=>c.package))].join(', ')),status(d.success),e(d.checks.reduce((n,c)=>n+c.passed_tests,0)),e(d.skipped),e(d.checks.reduce((n,c)=>n+c.ms,0)),e(d.revision.slice(0,8))]))}
<p>En revision kan innehålla lokala ändringar. Resultaten gäller körningstillfället. Kostnad och tokenförbrukning är okända.</p>
<p>Uppdatera från games med <code>node editor/xtask/dashboard.mjs</code></p></html>`;
writeFileSync(join(root,'dashboard.html'),html);
console.log(JSON.stringify({reports:history.length,browser:games.length,relay:relay.length}));
