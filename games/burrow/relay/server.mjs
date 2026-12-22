import { WebSocketServer } from 'ws';
import { randomInt } from 'node:crypto';

const host = process.env.HOST || '127.0.0.1';
const port = Number(process.env.PORT || 8147);
const rooms = new Map();
const server = new WebSocketServer({host, port, path:'/duel', maxPayload:4096});
server.on('listening', () => console.log(`Burrow relay on ws://${host}:${port}/duel`));

// A single ordered stream drives both simulations. Latch short button taps
// until broadcast, then retain only held actions and the selected slot.
const taps = 0x23c0;
const held = 0x180;
function start(room) {
  const seed = randomInt(1, 2**32);
  const guns = room.players.map(p => p.guns);
  room.players.forEach((p,i) => p.send(JSON.stringify([i,seed,guns])));
  room.timer = setInterval(() => {
    const frame = JSON.stringify(room.players.map(p => p.input | p.pending));
    for (const p of room.players) {
      if (p.bufferedAmount > 64000 || Date.now()-p.last > 15000) return p.terminate();
      p.send(frame);
      p.pending = 0;
      p.input &= ~(taps & ~held);
    }
  }, 1000/30);
}
server.on('connection', socket => {
  let room;
  const timeout = setTimeout(()=>socket.terminate(), 10000);
  socket.on('error', ()=>socket.terminate());
  socket.on('close', () => {
    clearTimeout(timeout);
    if (!room || !rooms.delete(room.code)) return;
    clearTimeout(room.expiry);
    clearInterval(room.timer);
    for (const peer of room.players) if (peer !== socket) peer.close(4001,'Opponent left');
  });
  socket.on('message', data => {
    let msg;
    try { msg=JSON.parse(data.toString()); } catch { return socket.close(4002); }
    if (room) {
      if (!room.timer || !Number.isInteger(msg) || msg<0 || msg>=16384 || ((msg>>10)&7)>4) return socket.close(4002);
      socket.last = Date.now();
      socket.input = msg;
      socket.pending |= msg & taps;
      return;
    }
    const {code,guns} = msg || {};
    if (typeof code !== 'string' || !Array.isArray(guns) || guns.length!==5 ||
        !guns.every(g=>Array.isArray(g) && g.length===28 && g.every(v=>Number.isInteger(v) && Math.abs(v)<=2000000))) {
      return socket.close(4002);
    }
    clearTimeout(timeout);
    socket.guns=guns;
    socket.input=socket.pending=0;
    socket.last=Date.now();
    if (!code) {
      if (rooms.size>=512) return socket.close(4003);
      let id;
      do { id=String(randomInt(100000,1000000)); } while (rooms.has(id));
      room={code:id, players:[socket], expiry:setTimeout(()=>socket.close(4004), 300000)};
      rooms.set(id,room);
      socket.send(JSON.stringify(id));
    } else {
      const match=rooms.get(code);
      if (!match || match.players.length!==1) return socket.close(4005);
      room=match;
      clearTimeout(room.expiry);
      room.players[0].last=Date.now();
      room.players.push(socket);
      start(room);
    }
  });
});
