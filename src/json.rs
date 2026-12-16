//! JSON mínimo (parser + escape) só com a biblioteca padrão.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Valor::Texto(s) => s,
            _ => "",
        }
    }
    pub fn bool(&self) -> bool {
        matches!(self, Valor::Bool(true))
    }
    pub fn lista(&self) -> &[Valor] {
        match self {
            Valor::Lista(l) => l,
            _ => &[],
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    saida.push('"');
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espera(&mut self, b: u8) -> Result<(), String> {
        self.espacos();
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.bytes.get(self.pos) {
            Some(b'{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.espacos();
                if self.bytes.get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto deve ser texto".into()),
                    };
                    self.espera(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperado ',' ou '}}' em {}", self.pos)),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.bytes.get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperado ',' ou ']' em {}", self.pos)),
                    }
                }
            }
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Valor::Bool(true)),
            Some(b'f') => self.literal("false", Valor::Bool(false)),
            Some(b'n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("fim inesperado do JSON".into()),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido em {}", self.pos))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido em {inicio}"))
    }
    fn texto(&mut self) -> Result<String, String> {
        self.pos += 1; // aspas iniciais
        let mut saida = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(saida);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match esc {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000C}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("\\u curto")?,
                            )
                            .map_err(|_| "\\u inválido")?;
                            let codigo =
                                u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            // Pares substitutos: aceita o básico (BMP).
                            saida.push(char::from_u32(codigo).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err("escape desconhecido".into()),
                    }
                }
                _ => {
                    // Copia um caractere UTF-8 inteiro.
                    let resto = &self.bytes[self.pos..];
                    let s = std::str::from_utf8(resto).map_err(|_| "UTF-8 inválido")?;
                    let c = s.chars().next().ok_or("fim inesperado")?;
                    saida.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut parser = Parser {
        bytes: entrada.as_bytes(),
        pos: 0,
    };
    let valor = parser.valor()?;
    parser.espacos();
    if parser.pos != parser.bytes.len() {
        return Err(format!("conteúdo extra após o JSON em {}", parser.pos));
    }
    Ok(valor)
}
