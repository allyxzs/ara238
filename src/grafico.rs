//! Gráfico SVG determinístico: checklist de checagem da demo.

use crate::nucleo::{demo, Avaliacao};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg(avaliacao: Option<&Avaliacao>) -> String {
    let demo_av;
    let a = match avaliacao {
        Some(a) => a,
        None => {
            demo_av = demo();
            &demo_av
        }
    };
    let mut linhas = String::new();
    for (i, item) in a.checklist.iter().enumerate() {
        let y = 196 + i * 34;
        let (sinal, cor) = if item.ok {
            ("✓", "#e8dcc3")
        } else {
            ("✗", "#ff5a5a")
        };
        linhas.push_str(&format!(
            "<text x=\"60\" y=\"{}\" fill=\"{}\" font-size=\"17\" font-family=\"monospace\">{}</text>\
             <text x=\"92\" y=\"{}\" fill=\"#e8dcc3\" font-size=\"16\" font-family=\"sans-serif\">{}</text>\n",
            y + 5,
            cor,
            sinal,
            y + 5,
            escapar_xml(&item.rotulo)
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"480\" viewBox=\"0 0 800 480\">\n\
         <rect width=\"800\" height=\"480\" fill=\"#0c0c0c\"/>\n\
         <rect x=\"40\" y=\"36\" width=\"720\" height=\"2\" fill=\"#e8dcc3\"/>\n\
         <text x=\"60\" y=\"78\" fill=\"#f5eedd\" font-size=\"27\" font-family=\"serif\" font-weight=\"bold\">ARA 238 · Jornalismo Comunitário</text>\n\
         <text x=\"60\" y=\"108\" fill=\"#b8a888\" font-size=\"15\" font-family=\"sans-serif\">{}</text>\n\
         <rect x=\"40\" y=\"124\" width=\"720\" height=\"1\" fill=\"#574f3d\"/>\n\
         <text x=\"60\" y=\"166\" fill=\"#f5eedd\" font-size=\"34\" font-family=\"serif\" font-weight=\"bold\">{}/100</text>\n\
         <text x=\"190\" y=\"166\" fill=\"#b8a888\" font-size=\"16\" font-family=\"sans-serif\">{} · {} fontes independentes · {} alertas de ética</text>\n\
         {}\
         <text x=\"60\" y=\"452\" fill=\"#8a7d63\" font-size=\"13\" font-family=\"sans-serif\">demo fictícia local · checagem de apoio, o editor decide</text>\n\
         </svg>\n",
        escapar_xml(&a.manchete),
        a.pontos,
        escapar_xml(&a.veredito),
        a.fontes_independentes,
        a.alertas_etica.len(),
        linhas
    )
}
