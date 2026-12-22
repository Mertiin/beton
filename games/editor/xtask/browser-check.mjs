// Runs only against a local, prebuilt Trunk site. No external HTTP or WS.
import {createRequire} from 'node:module';
import {spawn,spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {existsSync,mkdirSync,writeFileSync,realpathSync} from 'node:fs';
import {join,resolve,sep} from 'node:path';
import assert from 'node:assert/strict';
const require=createRequire(import.meta.url);
function playwright(){
 try{return require('playwright')}catch(e){
  if(e.code!=='MODULE_NOT_FOUND'||!process.env.APPDATA)throw e;
  return require(join(process.env.APPDATA,'npm/node_modules/@playwright/cli/node_modules/playwright'));
 }
}
const {chromium}=playwright();
const game=process.argv[2]??'meridian';
assert(/^[a-z0-9_-]+$/.test(game));
const dir=fileURLToPath(new URL('.',import.meta.url));
const duel=process.argv[3]==='--duel';
if(duel)assert.equal(game,'burrow');
const supplied=!duel&&process.argv[3];
const site=realpathSync(supplied||join(dir,'target/web',game));
const state=join(dir,'state/browser');mkdirSync(state,{recursive:true});
const id=game+'-'+Date.now();
const result={game,kind:duel?'browser-duel':'browser',build:supplied?'supplied':'local',success:false,errors:[],gpu_time_ms:null,memory_bytes:null};
let relay;
const browser=await chromium.launch({channel:process.env.BETON_BROWSER||'chrome',headless:true,timeout:15000});
try {
 const origin='http://127.0.0.1:8139';
 const streams=[[],[]];
 async function client(index){
 const context=await browser.newContext({viewport:{width:1280,height:768},serviceWorkers:'block'});
 await context.route('**/*',async r=>{
  const u=new URL(r.request().url());
  if(u.origin!==origin)return r.abort();
  if(u.pathname==='/favicon.ico')return r.fulfill({status:204});
  const file=resolve(site,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));
  if(!file.startsWith(site+sep)||!existsSync(file)||!realpathSync(file).startsWith(site+sep))return r.abort();
  await r.fulfill({path:file});
 });
 await context.routeWebSocket(/.*/,socket=>{
  if(duel&&socket.url()==='ws://127.0.0.1:8147/duel'){
   // The page is fulfilled in memory. Forward its test socket only to our local relay.
   const peer=new WebSocket('ws://127.0.0.1:8147/duel');
   const pending=[];
   socket.onMessage(data=>{if(peer.readyState===1)peer.send(data);else pending.push(data)});
   socket.onClose(()=>peer.close());
   peer.onopen=()=>{for(const msg of pending)peer.send(msg);pending.length=0};
   peer.onerror=()=>socket.close();
   peer.onclose=()=>socket.close();
   peer.onmessage=({data})=>{
    if(streams[index].length<40)streams[index].push(JSON.parse(data));
    socket.send(data);
   };
  }else socket.close();
 });
 const page=await context.newPage();
 page.setDefaultTimeout(25000);
 const error=message=>{if(result.errors.length<5)result.errors.push(message.slice(0,200))};
 page.on('pageerror',e=>error(e.message));
 page.on('console',m=>{if(m.type()==='error')error(m.text())});
 page.on('requestfailed',r=>error('request failed: '+new URL(r.url()).pathname));
 await page.goto(origin);
 const canvas=page.locator('canvas').first();
 await canvas.waitFor({state:'visible'});
 await page.waitForFunction(()=>document.querySelector('canvas')?.width>100);
 await page.waitForTimeout(1200);
 return page;
 }
 if(duel){
  relay=spawn(process.execPath,['server.mjs'],{windowsHide:true,cwd:join(dir,'../../burrow/relay'),env:{...process.env,HOST:'127.0.0.1',PORT:'8147'},stdio:['ignore','pipe','inherit']});
  await new Promise((ok,fail)=>{
   const timer=setTimeout(()=>fail(Error('Local relay startup timeout')),5000);
   relay.once('error',fail);
   relay.once('exit',()=>fail(Error('Could not start dedicated test relay on 8147')));
   relay.stdout.once('data',data=>{clearTimeout(timer);if(data.toString().includes('127.0.0.1:8147/duel'))ok();else fail(Error('Unexpected endpoint'))});
  });
 }
 const page=await client(0);
 const canvas=page.locator('canvas').first();
 const frame=await canvas.screenshot();
 result.canvas=await canvas.boundingBox();
 result.webgpu=await page.evaluate(()=>!!navigator.gpu);
 result.colors=await page.evaluate(async base64=>{
  const image=await createImageBitmap(await (await fetch('data:image/png;base64,'+base64)).blob());
  const c=new OffscreenCanvas(160,96).getContext('2d');c.drawImage(image,0,0,160,96);
  return new Set(new Uint32Array(c.getImageData(0,0,160,96).data.buffer)).size;
 },frame.toString('base64'));
 assert(result.colors>16,'Blank or low-detail rendering');
 await canvas.focus();
 if(duel){
  const guest=await client(1);
  for(const p of [page,guest]){
   await p.locator('canvas').first().focus();await p.keyboard.press('u');
   await p.getByRole('dialog').waitFor({state:'visible'});
  }
  await page.locator('#host').click();
  await page.waitForFunction(()=>/ROOM\s+\d{6}/.test(document.querySelector('output').textContent));
  const code=(await page.locator('output').innerText()).match(/\d{6}/)[0];
  await guest.getByLabel('Room code').fill(code);
  await guest.getByRole('button',{name:'JOIN',exact:true}).click();
  for(const p of [page,guest])await p.getByRole('dialog').waitFor({state:'hidden'});
  await page.keyboard.down('d');
  await guest.keyboard.down('a');
  await page.waitForTimeout(1400);
  await page.keyboard.up('d');await guest.keyboard.up('a');
  const [hostFrames,guestFrames]=streams;
  assert.equal(hostFrames.shift(),code);
  const [a,b]=[hostFrames.shift(),guestFrames.shift()];
  assert.equal(a[0],0);assert.equal(b[0],1);assert.deepEqual(a.slice(1),b.slice(1));
  const n=Math.min(hostFrames.length,guestFrames.length);
  assert(n>=15,'Too few frames');assert.deepEqual(hostFrames.slice(0,n),guestFrames.slice(0,n));
  assert(hostFrames.slice(0,n).some(f=>f[0]===2&&f[1]===1),'No simultaneous D and A input');
  // Persist only the shared prefix. Never store the lobby code or socket metadata.
  const replayDir=join(dir,'state/replays');
  mkdirSync(replayDir,{recursive:true});
  const replay={seed:a[1],bank:a[2],host:hostFrames.slice(0,n),guest:guestFrames.slice(0,n)};
  writeFileSync(join(replayDir,id+'.json'),JSON.stringify(replay)+'\n',{flag:'wx'});
  result.replay=id;
  result.interaction='host, join and simultaneous input';result.matched_frames=n;result.seed=a[1];
 }else if(game==='burrow'){
  await page.keyboard.press('u');
  const dialog=page.getByRole('dialog');
  await dialog.waitFor({state:'visible'});
  await dialog.getByRole('button',{name:'MAIN MENU'}).click();
  await dialog.waitFor({state:'hidden'});
  result.interaction='opened and dismissed online lobby';
 }else if(game==='meridian'){
  // Compare just the affected controls in Meridian's 1280 x 768 logical canvas.
  // A moving clock or animation elsewhere cannot satisfy these assertions.
  const {x,y,width,height}=result.canvas;
  const button=top=>page.screenshot({clip:{
   x:x+13*width/1280,y:y+top*height/768,width:246*width/1280,height:27*height/768
  }});
  async function press(key,top,expected){
   const before=await button(top);
   await page.keyboard.press(key);
   for(let i=0;i<12;i++){
    const after=await button(top);
    if(!before.equals(after)&&(!expected||expected.equals(after)))return before;
    await page.waitForTimeout(80);
   }
   throw Error('Unexpected Meridian control state after '+key);
  }
  await press('s',529);
  const off=await press('r',498);
  await press('r',498,off);
  await press('r',498);
  await press('f',466);
  assert(!frame.equals(await canvas.screenshot()),'Screen did not update');
  result.interaction='Survey and dispatch controls changed, repeat toggled on, off and on';
 }
 const cdp=await page.context().newCDPSession(page);
 await cdp.send('Performance.enable');
 const metrics=async()=>Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m=>[m.name,m.value]));
 const system=await browser.newBrowserCDPSession();
 const cpu=async()=>{
  const info=await system.send('SystemInfo.getProcessInfo').catch(()=>null);
  return new Map((info?.processInfo??[]).map(p=>[p.id,p.cpuTime]));
 };
 const initialCpu=await cpu();
 const before=await metrics();
 result.raf=await page.evaluate(async()=>{
  const delta=[];let last=performance.now();
  for(let i=0;i<30;i++){
   await new Promise(resolve=>requestAnimationFrame(resolve));
   const now=performance.now();delta.push(now-last);last=now;
  }
  delta.sort((a,b)=>a-b);
  return {samples:delta.length,p50_ms:+delta[14].toFixed(2),p95_ms:+delta[28].toFixed(2),p99_ms:+delta[29].toFixed(2),mean_ms:+(delta.reduce((a,b)=>a+b)/delta.length).toFixed(2)};
 });
 const after=await metrics();
 result.js_heap_bytes=after.JSHeapUsedSize??null;
 result.main_thread_task_ms=Number.isFinite(after.TaskDuration-before.TaskDuration)
   ? Math.round((after.TaskDuration-before.TaskDuration)*1000) : null;
 const finalCpu=await cpu();
 const times=[...initialCpu].map(([pid,t])=>finalCpu.get(pid)-t);
 result.cpu_time_ms=times.length && finalCpu.size===times.length && times.every(t=>Number.isFinite(t)&&t>=0)
   ? Math.round(times.reduce((sum,t)=>sum+t,0)*1000) : null;
 assert.equal(result.errors.length,0,'Browser errors');
 result.success=true;
}catch(e){result.failure=e.message.slice(0,240);process.exitCode=1}
finally{
 const page=browser.contexts()[0]?.pages()[0];
 if(page)await page.screenshot({path:join(state,id+'.png'),timeout:5000}).catch(()=>{});
 relay?.kill();
 await browser.close();
 if(result.success && result.replay){
  const check=spawnSync(process.execPath,[join(dir,'replay.mjs'),result.replay],
    {encoding:'utf8',stdio:['ignore','pipe','inherit']});
  result.replay_verified=check.status===0;
  if(!result.replay_verified){
   result.success=false;result.failure='Native replay failed';process.exitCode=1;
  }
 }
 writeFileSync(join(state,id+'.json'),JSON.stringify(result));console.log(JSON.stringify({id,...result}));
}
