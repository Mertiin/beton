// Node 22+. Exercise the real relay with two isolated protocol clients.
import {spawn} from 'node:child_process';
import {createServer} from 'node:net';
import {once} from 'node:events';
import {mkdirSync,writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const duration=Number(process.argv[2]??5);
assert(Number.isInteger(duration)&&duration>=1&&duration<=3600);
const host='127.0.0.1',probe=createServer();
probe.listen(0,host); await once(probe,'listening');
const port=probe.address().port;
probe.close();await once(probe,'close');
const relay=spawn(process.execPath,['server.mjs'],{
 cwd:fileURLToPath(new URL('../../burrow/relay/',import.meta.url)),
 env:{...process.env,HOST:host,PORT:String(port)},windowsHide:true,stdio:['ignore','pipe','inherit']
});
const clients=[],frames=[[],[]],seeds=[],gaps=[];
let start,previous,ending=false,timeout,pulse;
const guns=Array.from({length:5},()=>Array(28).fill(0));
try {
 await new Promise((resolve,reject)=>{
  const fail=reason=>reject(new Error(reason));
  timeout=setTimeout(()=>fail('relay timeout'),duration*1000+12000);
  relay.once('error',reject);relay.once('exit',()=>fail('relay exited early'));
  function connect(i,code){
   const socket=new WebSocket('ws://'+host+':'+port+'/duel');
   clients.push(socket);
   socket.onopen=()=>socket.send(JSON.stringify({code,guns}));
   socket.onerror=()=>fail('socket error');
   socket.onclose=e=>{
    if(!ending)return fail('unexpected disconnect '+e.code);
    if(i===1) e.code===4001?resolve():fail('peer did not observe departure');
   };
   socket.onmessage=({data})=>{
    try{
     if(ending)return;
     const msg=JSON.parse(data);
     if(typeof msg==='string'){assert.equal(i,0);assert.match(msg,/^\d{6}$/);connect(1,msg);return}
     if(msg.length===3){
      assert.equal(msg[0],i);assert.deepEqual(msg[2],[guns,guns]);seeds[i]=msg[1];
      if(seeds[0]!==undefined&&seeds[1]!==undefined){
       assert.equal(seeds[0],seeds[1]);start=performance.now();
       pulse=setInterval(()=>clients.forEach((s,j)=>{if(s.readyState===1)s.send(String(1+j))}),100);
      }
      return;
     }
     assert.equal(msg.length,2);
     frames[i].push(data);
     const k=frames[i].length-1;
     if(frames[1-i][k]!==undefined)assert.equal(data,frames[1-i][k]);
     const now=performance.now();
     if(!i){if(previous)gaps.push(now-previous);previous=now}
     if(start && now-start>=duration*1000 && frames[0].length===frames[1].length){
      assert(frames[0].includes('[1,2]'));assert(frames[0].length>=duration*15);
      ending=true;clearInterval(pulse);clients[0].close();
     }
    }catch(error){reject(error)}
   };
  }
  relay.stdout.once('data',data=>{if(!data.toString().includes(':'+port+'/duel'))return fail('unexpected relay');connect(0,'')});
 });
 gaps.sort((a,b)=>a-b);
 const result={kind:'burrow-relay',success:true,seconds:duration,frames:frames[0].length,seed:seeds[0],peer_disconnect:true,p95_interval_ms:+gaps[Math.floor(gaps.length*.95)].toFixed(2)};
 const dir=new URL('state/relay/',import.meta.url);mkdirSync(dir,{recursive:true});
 writeFileSync(new URL(Date.now()+'.json',dir),JSON.stringify(result));
 console.log(JSON.stringify(result));
}catch(error){
 const dir=new URL('state/relay/',import.meta.url);mkdirSync(dir,{recursive:true});
 writeFileSync(new URL(Date.now()+'.json',dir),JSON.stringify({kind:'burrow-relay',success:false,seconds:start?Math.floor((performance.now()-start)/1000):0,frames:Math.min(...frames.map(f=>f.length)),seed:seeds[0]??null}));
 throw error;
}finally{clearInterval(pulse);clearTimeout(timeout);for(const s of clients)s.close();relay.kill()}
