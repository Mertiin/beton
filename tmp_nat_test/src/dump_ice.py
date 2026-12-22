# Dump host ICE candidates from a join URL (signaling only).
import asyncio, json, struct, sys, urllib.request

SIGNAL_CANDIDATE = 2
SIGNAL_OFFER = 1

async def main():
    create = urllib.request.urlopen(
        urllib.request.Request(
            "https://worms.itknegaren.com/api/rooms",
            data=b'{"name":"icedump"}',
            headers={"Content-Type": "application/json"},
            method="POST",
        ),
        timeout=20,
    ).read()
    room = json.loads(create)
    url = room["join_url"]
    print("join", url)
    import websockets
    async with websockets.connect(url) as ws:
        # wait for host offer + candidates; don't answer
        deadline = asyncio.get_event_loop().time() + 8
        while asyncio.get_event_loop().time() < deadline:
            try:
                msg = await asyncio.wait_for(ws.recv(), timeout=2)
            except asyncio.TimeoutError:
                break
            if isinstance(msg, str):
                msg = msg.encode()
            if len(msg) < 5:
                continue
            tag = msg[0]
            (n,) = struct.unpack_from("<I", msg, 1)
            payload = msg[5:5+n]
            kind = {1:"OFFER", 2:"CAND", 3:"ANSWER"}.get(tag, str(tag))
            text = payload.decode("utf-8", "replace")
            print(f"{kind}: {text[:300]}")

if __name__ == "__main__":
    asyncio.run(main())
