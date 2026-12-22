use std::net::TcpStream;
use tungstenite::{client::IntoClientRequest, connect, Message};

fn main() {
    let body: serde_json::Value = ureq::post("https://worms.itknegaren.com/api/rooms")
        .send_json(ureq::json!({"name":"icedump"}))
        .expect("create")
        .into_json()
        .expect("json");
    let url = body["join_url"].as_str().expect("join_url");
    println!("join={url}");
    let req = url.into_client_request().expect("req");
    let (mut ws, _) = connect(req).expect("ws");
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 6 {
        let Ok(msg) = ws.read() else { break };
        match msg {
            Message::Binary(bytes) if bytes.len() >= 5 => {
                let tag = bytes[0];
                let n = u32::from_le_bytes(bytes[1..5].try_into().unwrap()) as usize;
                let payload = &bytes[5..5 + n.min(bytes.len().saturating_sub(5))];
                let kind = match tag {
                    1 => "OFFER",
                    2 => "CAND",
                    3 => "ANSWER",
                    _ => "?",
                };
                let text = String::from_utf8_lossy(payload);
                println!("{kind}: {text}");
            }
            other => println!("other: {other:?}"),
        }
    }
}
