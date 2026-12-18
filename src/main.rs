use ara1591::{analyze, demo_items, demo_text, grafico_svg, parse_items, summary_json, PAGE, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1591 1.0.0"),
        "demo" => println!("{}", demo_text()),
        "plan" => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1591 plan <file.json>"); std::process::exit(2); });
            let data = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1); });
            println!("{}", summary_json(&analyze(parse_items(&data))));
        }
        "grafico" => {
            if let Some(path) = args.get(1) { std::fs::write(path, grafico_svg()).unwrap(); }
            else { print!("{}", grafico_svg()); }
        }
        "serve" => serve(),
        other => { eprintln!("unknown command {}", other); std::process::exit(2); }
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1591 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 65536];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let (body, ctype) = if req.starts_with("GET /api/health") {
        (format!("{{\"ok\":true,\"agente\":\"ara1591\",\"porta\":{}}}", PORT), "application/json")
    } else if req.starts_with("GET /api/demo") {
        (summary_json(&analyze(demo_items())), "application/json")
    } else if req.starts_with("POST /api/plan") {
        let payload = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
        (summary_json(&analyze(parse_items(payload))), "application/json")
    } else {
        (PAGE.to_string(), "text/html; charset=utf-8")
    };
    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", ctype, body.len(), body);
    let _ = s.write_all(resp.as_bytes());
}
