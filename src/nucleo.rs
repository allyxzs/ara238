//! Núcleo do ARA 238 — Jornalismo Comunitário.
//!
//! Notícias locais com checagem e ética, 100% local: pauta avaliada por
//! checklist (fontes independentes, outro lado ouvido, dados conferidos,
//! crédito de foto), alertas de ética (menor identificado, presunção de
//! culpa, sensacionalismo) e veredito publicar / revisar / não publicar.
//! Nada é publicado pelo agente; ele prepara a matéria para o editor.

use crate::json::{escapar, Valor};

pub const VERSAO: &str = "1.0.0";
pub const AGENTE: &str = "ara238";
pub const PORTA: u16 = 2380;

const SENSACIONALISMO: &[&str] = &[
    "chocante", "bombastico", "escandalo", "vergonha", "absurdo total",
    "voce nao vai acreditar", "urgente!!!", "revoltante",
];
const PRESUNCAO_CULPA: &[&str] = &[
    "bandido", "criminoso", "ladrao", "assassino", "estuprador", "traficante",
];
const CONDENACAO: &[&str] = &["condenado", "condenada", "sentenca", "transito em julgado"];

pub fn sem_acento(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'ë' | 'É' | 'Ê' => 'e',
            'í' | 'ï' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            outro => outro.to_ascii_lowercase(),
        })
        .collect()
}

/// Mascara e-mails, telefones e segredos; nunca ecoa por inteiro.
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    for palavra in texto.split_inclusive(char::is_whitespace) {
        let limpa = palavra.trim();
        let plano = sem_acento(limpa);
        if limpa.contains('@') && limpa.contains('.') {
            let (antes, depois) = limpa.split_once('@').unwrap();
            let inicial = antes.chars().next().unwrap_or('•');
            saida.push_str(&format!("{inicial}•••@{depois}"));
            saida.push_str(&palavra[limpa.len()..]);
        } else if plano.starts_with("token=") || plano.starts_with("senha=")
            || plano.starts_with("api_key=")
        {
            let chave = limpa.split('=').next().unwrap_or("segredo");
            saida.push_str(&format!("{chave}=•••"));
            saida.push_str(&palavra[limpa.len()..]);
        } else {
            saida.push_str(palavra);
        }
    }
    // Telefones: sequências longas de dígitos com separadores.
    let mut resultado = String::with_capacity(saida.len());
    let chars: Vec<char> = saida.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit()
            || (chars[i] == '(' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()))
        {
            let mut j = i;
            let mut digitos = 0;
            while j < chars.len()
                && (chars[j].is_ascii_digit()
                    || matches!(chars[j], '-' | '.' | ' ' | '(' | ')' | '+'))
            {
                if chars[j].is_ascii_digit() {
                    digitos += 1;
                }
                j += 1;
            }
            if digitos >= 10 {
                resultado.push_str("•••");
                resultado.extend(&chars[j - 2..j]);
            } else {
                resultado.extend(&chars[i..j]);
            }
            i = j;
        } else {
            resultado.push(chars[i]);
            i += 1;
        }
    }
    resultado
}

#[derive(Debug, Clone)]
pub struct Item {
    pub rotulo: String,
    pub ok: bool,
    pub detalhe: String,
}

#[derive(Debug, Clone)]
pub struct Fonte {
    pub nome: String,
    pub tipo: String,
    pub confirmou: bool,
}

#[derive(Debug, Clone)]
pub struct Avaliacao {
    pub manchete: String,
    pub linha_fina: String,
    pub texto_mascarado: String,
    pub fontes: Vec<Fonte>,
    pub fontes_independentes: usize,
    pub checklist: Vec<Item>,
    pub alertas_etica: Vec<String>,
    pub pontos: u32,
    pub veredito: String,
}

fn campo<'a>(v: &'a Valor, chave: &str) -> &'a Valor {
    static NULO: Valor = Valor::Nulo;
    v.get(chave).unwrap_or(&NULO)
}

pub fn avaliar(pauta: &Valor) -> Avaliacao {
    let manchete = campo(pauta, "manchete").texto().to_string();
    let linha_fina = campo(pauta, "linha_fina").texto().to_string();
    let texto = campo(pauta, "texto").texto().to_string();
    let plano = sem_acento(&format!("{manchete} {linha_fina} {texto}"));
    let checagens = campo(pauta, "checagens");

    let fontes: Vec<Fonte> = campo(pauta, "fontes")
        .lista()
        .iter()
        .map(|f| Fonte {
            nome: mascarar(campo(f, "nome").texto()),
            tipo: campo(f, "tipo").texto().to_string(),
            confirmou: campo(f, "confirmou").bool(),
        })
        .collect();
    let mut tipos_confirmados: Vec<String> = Vec::new();
    for f in &fontes {
        if f.confirmou && !tipos_confirmados.contains(&f.tipo) {
            tipos_confirmados.push(f.tipo.clone());
        }
    }
    let independentes = tipos_confirmados.len();

    let mut checklist: Vec<Item> = Vec::new();
    let mut item = |rotulo: &str, ok: bool, detalhe: &str| {
        checklist.push(Item {
            rotulo: rotulo.to_string(),
            ok,
            detalhe: if ok { String::new() } else { detalhe.to_string() },
        });
    };
    item("Duas ou mais fontes independentes confirmaram", independentes >= 2,
         "Busque uma segunda fonte de outro tipo (documento, órgão, testemunha).");
    item("Outro lado ouvido (direito de resposta)",
         campo(checagens, "outro_lado_ouvido").bool(),
         "Ouça quem é citado/criticado antes de publicar.");
    item("Números e datas conferidos na fonte primária",
         campo(checagens, "dados_conferidos").bool(),
         "Confira valores, datas e nomes no documento original.");
    item("Foto com crédito e autorização",
         campo(checagens, "foto_creditada").bool(),
         "Credite o autor da foto e confirme a autorização de uso.");
    item("Manchete fiel ao texto (sem exagero)",
         !SENSACIONALISMO.iter().any(|s| plano.contains(s)),
         "Retire termos sensacionalistas da manchete/texto.");
    item("Texto responde o quê, quem, quando e onde",
         ["o que", "quem"].iter().all(|_| texto.split_whitespace().count() >= 60)
             && texto.chars().any(|c| c.is_ascii_digit()),
         "Matéria curta demais ou sem dados: complete o lide.");
    item("Sem dados pessoais de fontes no texto",
         mascarar(&texto) == texto,
         "Há e-mail/telefone/segredo no texto: remova ou mascare.");

    let mut alertas: Vec<String> = Vec::new();
    if campo(checagens, "menor_identificado").bool() {
        alertas.push("Menor de idade identificado: o ECA veda identificar criança/adolescente em situação de risco ou ato infracional — anonimize.".into());
    }
    let culpa: Vec<&str> = PRESUNCAO_CULPA
        .iter()
        .filter(|p| plano.contains(**p))
        .copied()
        .collect();
    if !culpa.is_empty() && !CONDENACAO.iter().any(|c| plano.contains(c)) {
        alertas.push(format!(
            "Presunção de culpa: termos como {} sem condenação — use 'suspeito de', 'investigado por'.",
            culpa.join(", ")
        ));
    }
    if campo(checagens, "fonte_anonima_unica").bool() && independentes < 2 {
        alertas.push("Fonte anônima única sustenta a matéria: reforce com documento ou segunda fonte.".into());
    }
    if !campo(checagens, "outro_lado_ouvido").bool() {
        alertas.push("Outro lado não ouvido: risco de matéria parcial e de direito de resposta.".into());
    }

    let ok_count = checklist.iter().filter(|i| i.ok).count() as u32;
    let pontos = (ok_count * 100 / checklist.len() as u32)
        .saturating_sub((alertas.len() as u32) * 8);
    let veredito = if pontos >= 80 && alertas.is_empty() {
        "pronta para publicar"
    } else if pontos >= 55 {
        "revisar antes de publicar"
    } else {
        "não publicar ainda"
    }
    .to_string();

    Avaliacao {
        manchete: mascarar(&manchete),
        linha_fina: mascarar(&linha_fina),
        texto_mascarado: mascarar(&texto),
        fontes,
        fontes_independentes: independentes,
        checklist,
        alertas_etica: alertas,
        pontos,
        veredito,
    }
}

pub fn demo() -> Avaliacao {
    let pauta = crate::json::analisar(DEMO_JSON).expect("demo interna válida");
    avaliar(&pauta)
}

pub const DEMO_JSON: &str = r#"{
  "manchete": "Mutirão reforma a quadra do Jardim Aurora no sábado",
  "linha_fina": "Moradores, escola e prefeitura dividem material e mão de obra; quadra reabre no domingo.",
  "texto": "A quadra poliesportiva do Jardim Aurora, fechada desde março de 2026 por causa de rachaduras no piso, será reformada em mutirão neste sábado, a partir das 8h. Segundo a associação de moradores, cerca de 120 voluntários já confirmaram presença. A prefeitura informou que fornecerá tinta, redes novas e um engenheiro para acompanhar a obra. A diretora da escola municipal vizinha disse que os alunos voltam a usar a quadra nas aulas de educação física a partir de segunda-feira. Quem quiser participar pode levar pincel e luva; o almoço será servido pela cozinha comunitária. Contato da organização: mutirao@exemplo.org.",
  "fontes": [
    {"nome": "Associação de Moradores do Jardim Aurora", "tipo": "comunidade", "confirmou": true},
    {"nome": "Secretaria de Obras (nota oficial)", "tipo": "órgão público", "confirmou": true},
    {"nome": "Diretora da escola municipal", "tipo": "escola", "confirmou": true},
    {"nome": "Morador ouvido na praça", "tipo": "testemunha", "confirmou": false}
  ],
  "checagens": {
    "outro_lado_ouvido": true,
    "dados_conferidos": true,
    "foto_creditada": true,
    "menor_identificado": false,
    "fonte_anonima_unica": false
  }
}"#;

pub fn para_json(a: &Avaliacao) -> String {
    let fontes: Vec<String> = a
        .fontes
        .iter()
        .map(|f| {
            format!(
                "{{\"nome\":{},\"tipo\":{},\"confirmou\":{}}}",
                escapar(&f.nome),
                escapar(&f.tipo),
                f.confirmou
            )
        })
        .collect();
    let checklist: Vec<String> = a
        .checklist
        .iter()
        .map(|i| {
            format!(
                "{{\"item\":{},\"ok\":{},\"detalhe\":{}}}",
                escapar(&i.rotulo),
                i.ok,
                escapar(&i.detalhe)
            )
        })
        .collect();
    let alertas: Vec<String> = a.alertas_etica.iter().map(|s| escapar(s)).collect();
    format!(
        "{{\"agente\":{},\"manchete\":{},\"linha_fina\":{},\"texto_mascarado\":{},\
         \"fontes\":[{}],\"fontes_independentes\":{},\"checklist\":[{}],\
         \"alertas_etica\":[{}],\"pontos\":{},\"veredito\":{},\
         \"ressalva\":{}}}",
        escapar(AGENTE),
        escapar(&a.manchete),
        escapar(&a.linha_fina),
        escapar(&a.texto_mascarado),
        fontes.join(","),
        a.fontes_independentes,
        checklist.join(","),
        alertas.join(","),
        a.pontos,
        escapar(&a.veredito),
        escapar("Checagem de apoio, não substitui o editor: confirme os fatos, ouça o outro lado e respeite a ética jornalística e a lei (ECA, presunção de inocência, direito de resposta)."),
    )
}

pub fn resumo(a: &Avaliacao) -> String {
    let mut linhas = vec![
        format!("Manchete: {}", a.manchete),
        format!("Linha fina: {}", a.linha_fina),
        format!(
            "Fontes: {} ({} tipos independentes confirmaram)",
            a.fontes.len(),
            a.fontes_independentes
        ),
    ];
    for f in &a.fontes {
        linhas.push(format!(
            "  {} {} [{}]",
            if f.confirmou { "✓" } else { "·" },
            f.nome,
            f.tipo
        ));
    }
    linhas.push("Checklist de checagem:".into());
    for i in &a.checklist {
        linhas.push(format!(
            "  {} {}{}",
            if i.ok { "✓" } else { "✗" },
            i.rotulo,
            if i.detalhe.is_empty() {
                String::new()
            } else {
                format!(" — {}", i.detalhe)
            }
        ));
    }
    if a.alertas_etica.is_empty() {
        linhas.push("Alertas de ética: nenhum".into());
    } else {
        linhas.push("Alertas de ética:".into());
        for alerta in &a.alertas_etica {
            linhas.push(format!("  ⚠ {alerta}"));
        }
    }
    linhas.push(format!("Pontuação: {}/100", a.pontos));
    linhas.push(format!("Veredito: {}", a.veredito));
    linhas.join("\n")
}
