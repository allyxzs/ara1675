use ara1675::{analyze, demo_json, grafico, parse_items, summary_json, Item, PAGINA, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
    println!("ara1675 Compost Science Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let got = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..got]).to_string();
            let (ctype, body) = if req.starts_with("GET /api/health") {
                ("application/json", format!("{{\"ok\":true,\"agente\":\"ara1675\",\"porta\":{}}}", PORT))
            } else if req.starts_with("GET /api/demo") {
                ("application/json", demo_json())
            } else if req.starts_with("POST /api/analyze") {
                let items: Vec<Item> = parse_items(&req).into_iter()
                    .map(|(name, value, secondary)| Item { name: Box::leak(name.into_boxed_str()), value, secondary }).collect();
                ("application/json", summary_json(&analyze(&items)))
            } else {
                ("text/html; charset=utf-8", PAGINA.to_string())
            };
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", ctype, body.len(), body);
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" { i += 2; continue; }
        args.push(raw[i].clone()); i += 1;
    }
    match args.first().map(|s| s.as_str()).unwrap_or("demo") {
        "--version" | "version" => println!("ara1675 1.0.0"),
        "demo" => println!("{}", demo_json()),
        "analyze" => {
            let path = args.get(1).expect("usage: analyze <items.json>");
            let text = std::fs::read_to_string(path).expect("read items file");
            let items: Vec<Item> = parse_items(&text).into_iter()
                .map(|(name, value, secondary)| Item { name: Box::leak(name.into_boxed_str()), value, secondary }).collect();
            println!("{}", summary_json(&analyze(&items)));
        }
        "grafico" => {
            if let Some(path) = args.get(1) { std::fs::write(path, grafico()).expect("write grafico"); }
            else { print!("{}", grafico()); }
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | analyze <file> | grafico [path] | serve | --version"); std::process::exit(2); }
    }
}
