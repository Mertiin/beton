fn main() {
    let url = std::env::args().nth(1).expect("url");
    let mut net = beton::Net::new();
    net.connect(&url).expect("connect");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut ok = false;
    while std::time::Instant::now() < deadline {
        net.begin_frame();
        for e in net.events() {
            println!("event: {e:?}");
            if matches!(e, beton::NetEvent::Connected) {
                ok = true;
            }
            if matches!(e, beton::NetEvent::Disconnected) {
                println!("disconnected");
                return;
            }
        }
        net.end_frame();
        if ok {
            println!("CONNECTED OK");
            // keep alive a moment so a second client can join the same room
            if std::env::args().any(|a| a == "--hold") {
                let hold = std::time::Instant::now() + std::time::Duration::from_secs(25);
                while std::time::Instant::now() < hold {
                    net.begin_frame();
                    for e in net.events() {
                        println!("event: {e:?}");
                    }
                    net.end_frame();
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    println!("TIMEOUT no Connected");
}
