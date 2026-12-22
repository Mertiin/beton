(() => {
  const lobby = document.querySelector('#lobby');
  const code = lobby.querySelector('input');
  const status = lobby.querySelector('output');
  const form = lobby.querySelector('form');
  let socket, guns, queue=[], last, sent, timeout;
  function reset(message) {
    clearTimeout(timeout);
    socket?.close();
    socket=null;
    queue=[];
    last=null;
    form.hidden=false;
    code.value='';
    status.textContent=message;
    if (!lobby.open) lobby.showModal();
  }
  window.duelOpen = loadout => {
    guns=JSON.parse(loadout);
    reset('Host a match or enter a six-digit room code.');
  };
  window.duelLeave = () => {
    clearTimeout(timeout);
    socket?.close();
    socket=null;
    queue=[];
    lobby.close();
    document.querySelector('canvas')?.focus();
  };
  lobby.oncancel = window.duelLeave;
  lobby.querySelector('#leave').onclick=window.duelLeave;
  form.onsubmit = e => {
    e.preventDefault();
    const id=e.submitter?.id==='host'?'':code.value;
    if (id==='' && e.submitter?.id!=='host') {
      status.textContent='Enter the room code first.';
      return;
    }
    form.hidden=true;
    status.textContent='Connecting…';
    const url = new URL('/duel',location.href);
    url.protocol=location.protocol==='https:'?'wss:':'ws:';
    if(url.protocol==='ws:') url.port='8147';
    const ws=socket=new WebSocket(url);
    const heartbeat=()=> {
      clearTimeout(timeout);
      timeout=setTimeout(()=>reset('Connection timed out.'),10000);
    };
    heartbeat();
    ws.onopen=()=>{if(socket===ws)ws.send(JSON.stringify({code:id,guns}));};
    ws.onclose=e=>{
      if(socket!==ws)return;
      reset(({4001:'Opponent left.',4004:'Room expired.',4005:'Room not found or full.'})[e.code] || 'Relay unavailable. Check your connection.');
    };
    ws.onmessage=e=>{
      if(socket!==ws)return;
      const msg=JSON.parse(e.data);
      if(typeof msg==='string'){
        clearTimeout(timeout);
        status.textContent='ROOM  '+msg+'\nWaiting for your opponent…';
        return;
      }
      heartbeat();
      if(msg.length===3){
        lobby.close();
        document.querySelector('canvas')?.focus();
      }
      if(queue.length>=180) return reset('Fell behind. Please start a new match.');
      queue.push(e.data);
    };
  };
  // Empty string means no new frame. A closed lobby with no socket returns to local play.
  window.duelPoll = () => lobby.open ? 'waiting' : !socket ? 'left' : queue.shift() || '';
  window.duelSend = input => {
    const now=performance.now();
    if(socket?.readyState===WebSocket.OPEN && (input!==last || now-sent>500)){
      socket.send(String(input));
      last=input;
      sent=now;
    }
  };
})();
