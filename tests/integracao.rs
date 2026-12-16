use std::io::{Read, Write};
use std::net::TcpStream;

use ara238::grafico::grafico_svg;
use ara238::json;
use ara238::nucleo::{avaliar, demo, mascarar, para_json, DEMO_JSON};
use ara238::servidor::criar_listener;
use ara238::web::PAGINA;

#[test]
fn demo_fontes_independentes_e_veredito() {
    let a = demo();
    assert_eq!(a.fontes.len(), 4);
    assert_eq!(a.fontes_independentes, 3);
    assert!(a.alertas_etica.is_empty(), "{:?}", a.alertas_etica);
}

#[test]
fn demo_mascara_email_da_organizacao() {
    let a = demo();
    assert!(!a.texto_mascarado.contains("mutirao@exemplo.org"));
    assert!(a.texto_mascarado.contains("m•••@exemplo.org"));
}

#[test]
fn presuncao_de_culpa_gera_alerta() {
    let pauta = json::analisar(
        r#"{"manchete":"Bandido é preso no centro","texto":"O bandido foi levado à delegacia ontem à noite depois de uma perseguição pelas ruas do bairro central da cidade inteira.","fontes":[],"checagens":{}}"#,
    )
    .unwrap();
    let a = avaliar(&pauta);
    assert!(a.alertas_etica.iter().any(|s| s.contains("Presunção de culpa")));
}

#[test]
fn condenado_nao_gera_alerta_de_culpa() {
    let pauta = json::analisar(
        r#"{"manchete":"Homem condenado por furto cumpre pena","texto":"O condenado por furto, sentenciado em 2025, cumpre pena em regime aberto e presta serviços à comunidade do bairro todas as semanas.","fontes":[],"checagens":{"outro_lado_ouvido":true}}"#,
    )
    .unwrap();
    let a = avaliar(&pauta);
    assert!(!a.alertas_etica.iter().any(|s| s.contains("Presunção")));
}

#[test]
fn menor_identificado_gera_alerta() {
    let pauta = json::analisar(
        r#"{"manchete":"Aluno é ouvido","texto":"Texto qualquer com mais de sessenta palavras para passar no lide da matéria comunitária do bairro fictício inventado para este teste de integração do agente.","fontes":[],"checagens":{"menor_identificado":true,"outro_lado_ouvido":true}}"#,
    )
    .unwrap();
    let a = avaliar(&pauta);
    assert!(a.alertas_etica.iter().any(|s| s.contains("ECA")));
}

#[test]
fn sensacionalismo_reprova_item_da_manchete() {
    let pauta = json::analisar(
        r#"{"manchete":"CHOCANTE: você não vai acreditar","texto":"x","fontes":[],"checagens":{}}"#,
    )
    .unwrap();
    let a = avaliar(&pauta);
    let item = a
        .checklist
        .iter()
        .find(|i| i.rotulo.contains("Manchete fiel"))
        .unwrap();
    assert!(!item.ok);
}

#[test]
fn fonte_unica_nao_passa_no_checklist() {
    let pauta = json::analisar(
        r#"{"manchete":"Algo aconteceu","texto":"x","fontes":[{"nome":"Anônimo","tipo":"testemunha","confirmou":true}],"checagens":{"fonte_anonima_unica":true}}"#,
    )
    .unwrap();
    let a = avaliar(&pauta);
    assert_eq!(a.fontes_independentes, 1);
    assert!(!a.checklist[0].ok);
    assert!(a.alertas_etica.iter().any(|s| s.contains("anônima")));
}

#[test]
fn mascarar_telefone_e_token() {
    let s = mascarar("ligue (11) 98765-4321 token=abc123secreto fim");
    assert!(!s.contains("98765"), "{s}");
    assert!(!s.contains("abc123secreto"), "{s}");
}

#[test]
fn json_parser_e_erros() {
    assert!(json::analisar(DEMO_JSON).is_ok());
    assert!(json::analisar("{quebrado").is_err());
    assert!(json::analisar("{} lixo").is_err());
    let v = json::analisar(r#"{"a":[1,true,"ç"]}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().len(), 3);
}

#[test]
fn grafico_e_demo_deterministicos() {
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("Jornalismo Comunitário"));
    assert_eq!(para_json(&demo()), para_json(&demo()));
}

#[test]
fn pagina_e_jornal_invertido() {
    assert!(PAGINA.contains("2380"));
    assert!(PAGINA.contains("Checklist de checagem"));
    assert!(PAGINA.contains("Georgia"));
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    // Porta efêmera livre para o servidor de verdade.
    let listener = criar_listener(0).unwrap();
    let porta2 = listener.local_addr().unwrap().port();
    drop(listener);
    std::thread::spawn(move || {
        let _ = ara238::servidor::servir(porta2);
    });
    std::thread::sleep(std::time::Duration::from_millis(150));
    let health = requisicao(porta2, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara238\""), "{health}");
    assert!(health.contains("\"porta\":2380"), "{health}");
    let demo_resp = requisicao(porta2, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("Mutirão reforma a quadra"), "{demo_resp}");
    let pagina = requisicao(porta2, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("O Jornal do Bairro"), "{pagina}");
    let corpo = r#"{"manchete":"Feira muda de rua","texto":"x","fontes":[],"checagens":{}}"#;
    let post = requisicao(
        porta2,
        &format!(
            "POST /api/checar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("Feira muda de rua"), "{post}");
}
