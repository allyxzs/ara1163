
use crate::json::numero;
use crate::nucleo::{analisar, demo, resultado_json, Entrada};
use crate::pagina::PAGINA;
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORTA: u16 = 11630;
fn responder(stream: &mut std::net::TcpStream, tipo: &str, corpo: &str) {
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        tipo, corpo.len(), corpo);
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1163 at http://127.0.0.1:{}/", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut dados: Vec<u8> = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = s.read(&mut buf).unwrap_or(0);
                if n == 0 { break; }
                dados.extend_from_slice(&buf[..n]);
                let texto = String::from_utf8_lossy(&dados).to_string();
                if let Some(pos) = texto.find("\r\n\r\n") {
                    let mut esperado = 0usize;
                    for linha in texto[..pos].lines() {
                        if linha.to_lowercase().starts_with("content-length:") {
                            esperado = linha.split(':').nth(1).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                        }
                    }
                    if dados.len() >= pos + 4 + esperado { break; }
                }
            }
            let req = String::from_utf8_lossy(&dados).to_string();
            let linha = req.lines().next().unwrap_or("").to_string();
            if linha.starts_with("GET /api/health") {
                responder(&mut s, "application/json", "{\"ok\":true,\"agente\":\"ara1163\",\"porta\":11630}");
            } else if linha.starts_with("GET /api/demo") {
                responder(&mut s, "application/json", &resultado_json(&demo(), 24.0));
            } else if linha.starts_with("POST /api/support") {
                let e = Entrada { week: numero(&req, "week").unwrap_or(0.0),
                    sleep: numero(&req, "sleep").unwrap_or(0.0), tasks: numero(&req, "tasks").unwrap_or(0.0) };
                match analisar(&e) {
                    Ok(r) => responder(&mut s, "application/json", &resultado_json(&r, e.week)),
                    Err(m) => responder(&mut s, "application/json", &format!("{{\"error\":\"{}\"}}", m)),
                }
            } else {
                responder(&mut s, "text/html; charset=utf-8", PAGINA);
            }
        }
    }
    Ok(())
}
