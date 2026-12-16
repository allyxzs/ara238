# ARA 238 · Jornalismo Comunitário

![Demo do ARA 238](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="right" alt="Logo do ARA 238">

**Notícias locais com checagem e ética: pauta, fontes e alertas antes
de publicar — tudo na sua máquina.**

O ARA 238 é a mesa de checagem do jornal do bairro. Você entrega a
pauta em JSON (manchete, linha fina, texto, fontes e o que já foi
checado) e ele devolve: checklist de checagem item a item, contagem de
fontes independentes que confirmaram, alertas de ética e um veredito
(*pronta para publicar*, *revisar* ou *não publicar ainda*). Ele
**não publica nada** e não manda nada para fora.

Os alertas de ética cobrem os tropeços clássicos do jornalismo local:

- **Menor identificado** — o ECA veda identificar criança/adolescente
  em situação de risco ou ato infracional; o agente manda anonimizar.
- **Presunção de culpa** — "bandido", "ladrão" e afins sem condenação
  viram alerta para usar "suspeito de", "investigado por".
- **Sensacionalismo** — manchete com "chocante", "você não vai
  acreditar" reprova no item de fidelidade.
- **Fonte anônima única** e **outro lado não ouvido** — risco de
  matéria parcial e de direito de resposta.

> **Ressalva honesta:** é checagem de apoio, não substitui o editor.
> Confirme os fatos nas fontes primárias, ouça o outro lado e respeite
> a ética jornalística e a lei. E-mails, telefones e segredos que
> aparecerem no texto são mascarados na exibição.

## Exemplo (demo fictícia, saída real)

```console
$ ./bin/ara238 demo
Manchete: Mutirão reforma a quadra do Jardim Aurora no sábado
Linha fina: Moradores, escola e prefeitura dividem material e mão de obra; quadra reabre no domingo.
Fontes: 4 (3 tipos independentes confirmaram)
  ✓ Associação de Moradores do Jardim Aurora [comunidade]
  ✓ Secretaria de Obras (nota oficial) [órgão público]
  ✓ Diretora da escola municipal [escola]
  · Morador ouvido na praça [testemunha]
Checklist de checagem:
  ✓ Duas ou mais fontes independentes confirmaram
  ✓ Outro lado ouvido (direito de resposta)
  ✓ Números e datas conferidos na fonte primária
  ✓ Foto com crédito e autorização
  ✓ Manchete fiel ao texto (sem exagero)
  ✓ Texto responde o quê, quem, quando e onde
  ✗ Sem dados pessoais de fontes no texto — Há e-mail/telefone/segredo no texto: remova ou mascare.
Alertas de ética: nenhum
Pontuação: 85/100
Veredito: pronta para publicar
```

![Print da interface](assets/print.png)

![Gráfico do checklist](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — zero crates externas, só a biblioteca padrão.

```console
./bin/ara238 demo                            # pauta fictícia checada
./bin/ara238 checar exemplo/pauta-exemplo.json
./bin/ara238 grafico assets/grafico.svg      # gráfico SVG determinístico
./bin/ara238 serve                           # http://127.0.0.1:2380
make check                                   # testes + gráfico byte a byte
```

O JSON de entrada tem `manchete`, `linha_fina`, `texto`, `fontes`
(lista de `{nome, tipo, confirmou}`) e `checagens` (booleanos) — veja
`exemplo/pauta-exemplo.json`.

## Interface

Papel-jornal invertido: preto com creme, manchete serifada gigante,
matéria em duas colunas com capitular, checklist de checagem e lista
de fontes ao lado, selo de veredito. Dá para colar o JSON de outra
pauta e checar na hora, sem sair da máquina.

## API local

| Rota | O que faz |
| --- | --- |
| `GET /api/health` | `{"ok": true, "agente": "ara238", "porta": 2380}` |
| `GET /api/demo` | checagem completa da pauta fictícia |
| `POST /api/checar` | checa o JSON enviado e devolve o resultado |

## Testes

```console
cargo test
```

Cobrem fontes independentes, presunção de culpa (e o caso condenado,
que não alerta), menor identificado, sensacionalismo, fonte anônima
única, mascaramento, parser JSON, demo/gráfico determinísticos e o
servidor (health/demo/POST/página).

## Privacidade

Local e privado: servidor só em `127.0.0.1:2380`, sem rede externa,
sem CDN, sem telemetria. Pauta e fontes da demo são fictícias.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
