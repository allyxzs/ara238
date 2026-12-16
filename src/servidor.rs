//! Servidor local do ARA 238 — só 127.0.0.1:2380, std::net puro.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json;
use crate::nucleo::{avaliar, demo, para_json, AGENTE, PORTA};
use crate::web::PAGINA;

pub fn criar_listener(porta: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", porta))
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = criar_listener(porta)?;
    println!("ARA 238 Jornalismo Comunitário em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in listener.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || {
                let _ = atender(fluxo);
            });
        }
    }
    Ok(())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) -> std::io::Result<()> {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    fluxo.write_all(resposta.as_bytes())
}

fn atender(mut fluxo: TcpStream) -> std::io::Result<()> {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    // Lê cabeçalhos e, se houver Content-Length, o corpo inteiro.
    let (cabecalho, mut corpo) = loop {
        let lidos = fluxo.read(&mut pedaco)?;
        if lidos == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&pedaco[..lidos]);
        if let Some(pos) = buffer.windows(4).position(|j| j == b"\r\n\r\n") {
            let cab = String::from_utf8_lossy(&buffer[..pos]).to_string();
            let resto = buffer[pos + 4..].to_vec();
            break (cab, resto);
        }
        if buffer.len() > 1_000_000 {
            return responder(&mut fluxo, "413 Payload Too Large", "text/plain", "grande demais");
        }
    };
    let tamanho: usize = cabecalho
        .lines()
        .find_map(|l| {
            let (nome, valor) = l.split_once(':')?;
            if nome.trim().eq_ignore_ascii_case("content-length") {
                valor.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    while corpo.len() < tamanho {
        let lidos = fluxo.read(&mut pedaco)?;
        if lidos == 0 {
            break;
        }
        corpo.extend_from_slice(&pedaco[..lidos]);
    }
    let mut partes = cabecalho.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"{AGENTE}\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &para_json(&demo()),
        ),
        ("GET", "/") | ("GET", "/index.html") => {
            responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", PAGINA)
        }
        ("POST", "/api/checar") => {
            let texto = String::from_utf8_lossy(&corpo);
            match json::analisar(&texto) {
                Ok(pauta) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &para_json(&avaliar(&pauta)),
                ),
                Err(erro) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", json::escapar(&erro)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}
