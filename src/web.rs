//! Página do ARA 238 — preto papel-jornal invertido, serifada, colunas.

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 238 · Jornalismo Comunitário</title>
<style>
:root{--papel:#0c0c0c;--creme:#f5eedd;--suave:#b8a888;--linha:#574f3d;--vermelho:#ff5a5a}
*{box-sizing:border-box}body{margin:0;background:var(--papel);color:var(--creme);
font-family:Georgia,'Times New Roman',serif;padding:30px 22px}
.wrap{max-width:1060px;margin:auto}
.topo{display:flex;justify-content:space-between;align-items:baseline;
border-bottom:3px double var(--creme);padding-bottom:10px;flex-wrap:wrap;gap:8px}
.topo .nome{font-size:30px;font-weight:bold;letter-spacing:.5px}
.topo .edicao{font-family:system-ui,sans-serif;color:var(--suave);font-size:13px}
nav{display:flex;gap:8px;margin:16px 0;font-family:system-ui,sans-serif}
nav span{padding:6px 15px;border:1px solid var(--linha);border-radius:999px;
font-size:13px;color:var(--suave)}
nav span.ativo{background:var(--creme);color:#0c0c0c;font-weight:700}
h1{font-size:44px;line-height:1.12;margin:14px 0 8px}
.linha-fina{font-size:20px;color:var(--suave);font-style:italic;margin:0 0 22px}
.grade{display:grid;grid-template-columns:1.6fr 1fr;gap:30px}
@media(max-width:820px){.grade{grid-template-columns:1fr}h1{font-size:32px}}
.materia{columns:2;column-gap:28px;line-height:1.75;font-size:16.5px;text-align:justify}
@media(max-width:640px){.materia{columns:1}}
.materia::first-letter{font-size:52px;float:left;line-height:.9;padding:4px 8px 0 0;font-weight:bold}
h2{font-size:15px;letter-spacing:2px;text-transform:uppercase;
border-bottom:1px solid var(--linha);padding-bottom:8px;font-family:system-ui,sans-serif}
.item{display:flex;gap:10px;padding:8px 0;border-bottom:1px dotted var(--linha);
font-family:system-ui,sans-serif;font-size:14.5px}
.item .ok{color:#9fd66e}.item .falta{color:var(--vermelho)}
.item small{display:block;color:var(--suave)}
.fonte{display:flex;justify-content:space-between;padding:7px 0;
border-bottom:1px dotted var(--linha);font-family:system-ui,sans-serif;font-size:14.5px}
.fonte span{color:var(--suave)}
.selo{display:inline-block;border:2px solid var(--creme);padding:10px 18px;margin:18px 0;
font-family:system-ui,sans-serif;font-weight:800;letter-spacing:1px;text-transform:uppercase}
.alerta{color:var(--vermelho);font-family:system-ui,sans-serif;font-size:14.5px;line-height:1.6}
textarea{width:100%;min-height:110px;background:#161410;color:var(--creme);
border:1px solid var(--linha);border-radius:10px;padding:12px;font-family:monospace}
button{background:var(--creme);color:#0c0c0c;border:0;border-radius:999px;
padding:11px 22px;font-weight:700;cursor:pointer;margin-top:10px;font-family:system-ui,sans-serif}
.nota{color:var(--suave);font-family:system-ui,sans-serif;font-size:13px;line-height:1.6;margin-top:16px}
</style></head><body><div class="wrap">
<div class="topo"><span class="nome">O Jornal do Bairro</span>
<span class="edicao">ARA 238 · Jornalismo Comunitário · edição local · 127.0.0.1:2380</span></div>
<nav><span class="ativo">Pauta do dia</span><span>Checagem</span><span>Fontes</span><span>Ética</span></nav>
<h1 id="manchete">…</h1><p class="linha-fina" id="linha-fina"></p>
<div class="grade">
<article><div class="materia" id="texto"></div>
<div class="selo" id="veredito"></div><div id="alertas"></div></article>
<aside><h2>Checklist de checagem</h2><div id="checklist"></div>
<h2 style="margin-top:26px">Fontes</h2><div id="fontes"></div></aside>
</div>
<h2 style="margin-top:30px">Avaliar outra pauta (JSON)</h2>
<textarea id="entrada" aria-label="JSON da pauta"></textarea>
<button id="avaliar">Checar localmente</button>
<p class="nota" id="ressalva"></p>
</div>
<script>
const $=id=>document.getElementById(id);
function mostrar(r){
  $("manchete").textContent=r.manchete;
  $("linha-fina").textContent=r.linha_fina;
  $("texto").textContent=r.texto_mascarado;
  $("veredito").textContent=r.pontos+"/100 · "+r.veredito;
  $("alertas").innerHTML=r.alertas_etica.map(a=>'<p class="alerta">⚠ '+a+"</p>").join("");
  $("checklist").innerHTML=r.checklist.map(i=>
    '<div class="item"><span class="'+(i.ok?"ok":"falta")+'">'+(i.ok?"✓":"✗")+
    "</span><div>"+i.item+(i.detalhe?"<small>"+i.detalhe+"</small>":"")+"</div></div>").join("");
  $("fontes").innerHTML=r.fontes.map(f=>
    '<div class="fonte"><div>'+(f.confirmou?"✓ ":"· ")+f.nome+"</div><span>"+f.tipo+"</span></div>").join("");
  $("ressalva").textContent=r.ressalva;
}
fetch("/api/demo").then(r=>r.json()).then(mostrar);
$("avaliar").onclick=async()=>{
  try{const r=await fetch("/api/checar",{method:"POST",
    headers:{"Content-Type":"application/json"},body:$("entrada").value});
    mostrar(await r.json());}catch(e){$("ressalva").textContent="JSON inválido: "+e;}
};
</script></body></html>
"#;
