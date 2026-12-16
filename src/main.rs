//! CLI do ARA 238: demo, checar, grafico, serve, --version.

use std::process::ExitCode;

use ara238::grafico::grafico_svg;
use ara238::json;
use ara238::nucleo::{avaliar, demo, resumo, PORTA, VERSAO};
use ara238::servidor::servir;

const AJUDA: &str = "\
ARA 238 · Jornalismo Comunitário — notícias locais com checagem e ética, local e privado.

Uso:
  ara238 demo                   pauta fictícia checada (offline)
  ara238 checar <arquivo.json>  checa manchete, fontes e ética da pauta
  ara238 grafico [saida.svg]    gráfico SVG determinístico da demo
  ara238 serve                  página em http://127.0.0.1:2380
  ara238 --version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("");
    match comando {
        "" | "-h" | "--help" | "ajuda" => {
            print!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "--version" => {
            println!("ara238 {VERSAO}");
            ExitCode::SUCCESS
        }
        "demo" => {
            println!("{}", resumo(&demo()));
            ExitCode::SUCCESS
        }
        "checar" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara238 checar <arquivo.json>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|texto| json::analisar(&texto))
            {
                Ok(pauta) => {
                    println!("{}", resumo(&avaliar(&pauta)));
                    ExitCode::SUCCESS
                }
                Err(erro) => {
                    eprintln!("erro ao ler a pauta: {erro}");
                    ExitCode::from(1)
                }
            }
        }
        "grafico" => {
            let svg = grafico_svg(None);
            match args.get(1) {
                Some(caminho) => match std::fs::write(caminho, &svg) {
                    Ok(()) => {
                        println!("gráfico escrito em {caminho}");
                        ExitCode::SUCCESS
                    }
                    Err(erro) => {
                        eprintln!("erro ao escrever o gráfico: {erro}");
                        ExitCode::from(1)
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        "serve" => match servir(PORTA) {
            Ok(()) => ExitCode::SUCCESS,
            Err(erro) => {
                eprintln!("erro no servidor: {erro}");
                ExitCode::from(1)
            }
        },
        outro => {
            eprintln!("comando desconhecido: {outro}\n{AJUDA}");
            ExitCode::from(2)
        }
    }
}
