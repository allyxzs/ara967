//! Página e servidor local do ARA 967 (só 127.0.0.1, só stdlib).
//! Objeto único: diorama de bacia hidrográfica dentro de caixa de vidro
//! de museu — morros, rio que sobe e desce, árvores, sol e nuvens;
//! etiquetas de espécime ao lado com os indicadores.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::core::{painel, Params};
use crate::{PORTA_PADRAO, VERSAO};

pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 967 — Ecossistemas em Dados · diorama de bacia</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,serif;color:#26332a;background:#dfe6d2;
background-image:repeating-linear-gradient(0deg,#dfe6d2 0 34px,#d6dfc6 34px 68px)}
header{padding:20px 28px 2px}h1{margin:0;font-size:30px;color:#274434}
.sub{font-style:italic;color:#5c6b4e}
.aviso{margin:12px 28px;padding:9px 14px;background:#fdf8ea;border-left:6px solid #b3542e;
border-radius:3px;font-size:14px;max-width:1180px}
main{display:grid;grid-template-columns:1.25fr .75fr;gap:22px;padding:6px 28px 28px;max-width:1240px}
@media(max-width:900px){main{grid-template-columns:1fr}}
/* ---- a caixa de vidro do diorama ---- */
.vitrine{background:#8a6b42;padding:14px;border-radius:8px;box-shadow:0 16px 34px rgba(60,50,30,.35)}
.vidro{position:relative;background:linear-gradient(#cfe4e2,#e9f0dc 55%,#b9cfa4);
border:3px solid #5d4630;border-radius:4px;overflow:hidden}
.vidro::after{content:"";position:absolute;inset:0;pointer-events:none;
background:linear-gradient(115deg,rgba(255,255,255,.34) 0 12%,transparent 13% 55%,rgba(255,255,255,.18) 56% 63%,transparent 64%)}
.placa{background:#f3ecd9;color:#43301f;text-align:center;padding:7px;margin-top:12px;
border:1px solid #a98f5f;font-variant:small-caps;letter-spacing:2px;border-radius:3px}
.controles{background:#fdf8ea;border:1px solid #c9b586;border-radius:6px;padding:16px 18px}
.controles h2{margin:0 0 6px;color:#274434;font-size:20px}
label{display:block;font-size:13px;margin:12px 0 3px;color:#5d4630}
input[type=range]{width:100%;accent-color:#52704a}
button{margin-top:14px;width:100%;padding:12px;font-family:inherit;font-size:16px;cursor:pointer;
background:#52704a;color:#fdf8ea;border:2px solid #3c5636;border-radius:8px}
button:hover{background:#5f7f55}
.etiquetas{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-top:16px}
.etiqueta{background:#fffaf0;border:1px solid #c9b586;border-top:5px solid #3d7ea6;border-radius:3px;
padding:8px 12px;transform:rotate(-.5deg)}
.etiqueta b{display:block;font-size:20px;color:#274434}.etiqueta span{font-size:12px;color:#6b5a3e}
.alertas{margin:14px 0 0;padding-left:18px;font-size:14px;color:#7c3519}
canvas{width:100%;height:auto;display:block;margin-top:14px;background:#f6f8ee;border:1px solid #c9b586}
footer{color:#5c6b4e;font-size:13px;padding:0 28px 24px}
</style></head><body>
<header><h1>ARA 967 · Ecossistemas em Dados</h1>
<div class="sub">florestas, rios e espécies em tempo real — dentro da caixa de vidro</div></header>
<p class="aviso"><strong>Simulação rotulada:</strong> a bacia é fictícia e os indicadores
(chuva, rio, espécies, cobertura, temperatura) são gerados por fórmulas de brinquedo
com incerteza explícita. Não é monitoramento real de nenhum lugar.</p>
<main>
<section class="vitrine" aria-label="Diorama de bacia hidrográfica">
<div class="vidro">
<svg id="diorama" viewBox="0 0 640 400" width="100%" role="img"
aria-label="Diorama: morros verdes, rio serpenteando, árvores, sol e nuvens">
<circle id="sol" cx="545" cy="62" r="30" fill="#e8b64c" stroke="#c9973a" stroke-width="3"/>
<g id="nuvens" fill="#ffffff" opacity="0.92">
<ellipse cx="130" cy="58" rx="52" ry="20"/><ellipse cx="168" cy="46" rx="36" ry="17"/>
<ellipse cx="390" cy="42" rx="44" ry="16"/></g>
<path d="M0 250 Q140 130 300 205 T640 180 L640 400 L0 400 Z" fill="#7a9a63"/>
<path d="M0 300 Q180 215 360 275 T640 255 L640 400 L0 400 Z" fill="#52704a"/>
<path id="rio" d="M300 205 Q335 265 305 320 Q285 360 320 400 L380 400 Q345 345 370 300 Q395 250 355 200 Z"
fill="#3d7ea6" opacity="0.9"/>
<g id="arvores"></g>
<text x="18" y="382" font-size="13" fill="#fdf8ea" font-style="italic">bacia fictícia — modelo de brinquedo</text>
</svg>
</div>
<div class="placa">Bacia hidrográfica · espécime nº 967 · não toque no vidro</div>
</section>
<section class="controles" aria-label="Indicadores">
<h2>Etiquetas do espécime</h2>
<label>Chuva base <b id="vchuva">140 mm</b>
<input id="chuva" type="range" min="40" max="300" step="5" value="140"></label>
<label>Perda de cobertura <b id="vperda">1,2 %/ano</b>
<input id="perda" type="range" min="0" max="6" step="0.2" value="1.2"></label>
<label>Aquecimento <b id="vaquec">0,25 °C/ano</b>
<input id="aquec" type="range" min="0" max="1.5" step="0.05" value="0.25"></label>
<button id="atualizar">Atualizar o diorama</button>
<div class="etiquetas" id="etiquetas"></div>
<canvas id="serie" width="520" height="190"></canvas>
<ul class="alertas" id="alertas"></ul>
</section>
</main>
<footer>Local e privado: só 127.0.0.1:9670, sem rede externa, sem telemetria.
API: <code>GET /api/health</code> · <code>GET /api/demo</code> · <code>POST /api/painel</code></footer>
<script>
const $=id=>document.getElementById(id);
const fmt=(v,c=1)=>v.toFixed(c).replace(".",",");
$("chuva").addEventListener("input",()=>$("vchuva").textContent=$("chuva").value+" mm");
$("perda").addEventListener("input",()=>$("vperda").textContent=fmt(+$("perda").value)+" %/ano");
$("aquec").addEventListener("input",()=>$("vaquec").textContent=fmt(+$("aquec").value,2)+" °C/ano");
function arvores(cobertura){
 let s="";const n=Math.round(cobertura/4);
 for(let i=0;i<n;i++){const x=30+(i*173)%580,y=225+(i*67)%130,r=13+(i*7)%10;
  if(x>285&&x<395)continue;
  s+=`<rect x="${x-2}" y="${y}" width="5" height="16" fill="#5d4630"/>
      <circle cx="${x}" cy="${y-6}" r="${r}" fill="${i%3?"#46603c":"#5f7f55"}"/>`;}
 $("arvores").innerHTML=s;
}
function desenhar(p){
 const u=p.meses[p.meses.length-1];
 arvores(u.cobertura_pct);
 const largura=0.7+u.rio_m/4;
 $("rio").setAttribute("transform",`translate(340 300) scale(${largura} 1) translate(-340 -300)`);
 $("sol").setAttribute("r",24+Math.max(0,u.temp_c-24)*3);
 $("nuvens").setAttribute("opacity",Math.min(0.95,0.35+u.chuva_mm/260));
 $("etiquetas").innerHTML=[
  [u.rotulo,"último mês simulado"],
  [fmt(u.rio_m,2)+" m ± "+fmt(u.rio_incerteza_m,2),"nível do rio fictício"],
  [fmt(u.chuva_mm,0)+" mm","chuva do mês"],
  [fmt(u.especies,0),"espécies observadas"],
  [fmt(u.cobertura_pct)+" %","cobertura florestal"],
  [fmt(u.temp_c)+" °C","temperatura"],
  [fmt(p.saude_brinquedo)+" / 100","saúde de brinquedo"],
  [fmt(p.tendencia_temp_c_ano,2)+" °C/ano","tendência de temperatura"]]
  .map(([v,k])=>`<div class="etiqueta"><b>${v}</b><span>${k}</span></div>`).join("");
 $("alertas").innerHTML=p.alertas.map(a=>`<li>${a}</li>`).join("");
 const c=$("serie"),x=c.getContext("2d");
 x.clearRect(0,0,c.width,c.height);
 const series=[[p.meses.map(m=>m.rio_m),"#2c5f7c"],[p.meses.map(m=>m.especies),"#52704a"],
               [p.meses.map(m=>m.chuva_mm),"#7fa8c9"]];
 for(const [vals,cor] of series){
  const min=Math.min(...vals),max=Math.max(...vals);
  x.strokeStyle=cor;x.lineWidth=2.4;x.beginPath();
  vals.forEach((v,i)=>{const px=16+(c.width-32)*i/(vals.length-1),
   py=14+(c.height-40)*(1-(v-min)/((max-min)||1));
   i?x.lineTo(px,py):x.moveTo(px,py);});
  x.stroke();}
 x.fillStyle="#4a3d28";x.font="11px Georgia";
 x.fillText("rio · espécies · chuva (normalizadas, fictícias)",16,c.height-8);
}
async function atualizar(){
 const corpo={chuva_base_mm:+$("chuva").value,
  perda_cobertura_pct_ano:+$("perda").value,aquecimento_c_ano:+$("aquec").value};
 const r=await fetch("/api/painel",{method:"POST",
  headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
 desenhar(await r.json());
}
$("atualizar").addEventListener("click",atualizar);
fetch("/api/demo").then(r=>r.json()).then(desenhar);
</script></body></html>
"##;

fn responder(fluxo: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let cab = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nCache-Control: no-store\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len());
    let _ = fluxo.write_all(cab.as_bytes());
    let _ = fluxo.write_all(corpo.as_bytes());
}

pub fn tratar_requisicao(requisicao: &str) -> (String, String, String) {
    // (status, content-type, corpo) — separado do socket para testar
    let mut partes = requisicao.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo_req = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let json = "application/json; charset=utf-8".to_string();
    match (metodo, rota) {
        ("GET", "/") => ("200 OK".into(), "text/html; charset=utf-8".into(),
                         PAGINA_HTML.to_string()),
        ("GET", "/api/health") => ("200 OK".into(), json, format!(
            "{{\"ok\":true,\"agente\":\"ara967\",\"nome\":\"Ecossistemas em Dados\",\
             \"porta\":{PORTA_PADRAO},\"versao\":\"{VERSAO}\",\"simulacao_rotulada\":true}}")),
        ("GET", "/api/demo") => {
            let p = painel(&Params::default()).expect("demo válida");
            ("200 OK".into(), json, p.para_json())
        }
        ("POST", "/api/painel") => match Params::de_json(corpo_req)
            .and_then(|params| painel(&params)) {
            Ok(p) => ("200 OK".into(), json, p.para_json()),
            Err(e) => ("400 Bad Request".into(), json,
                       format!("{{\"erro\":\"{}\"}}", e.replace('"', "'"))),
        },
        _ => ("404 Not Found".into(), json,
              "{\"erro\":\"rota desconhecida\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 967 — diorama de bacia em http://127.0.0.1:{porta} (só nesta máquina)");
    println!("Simulação rotulada: bacia fictícia, nenhum dado real.");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo { Ok(f) => f, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let n = fluxo.read(&mut buf).unwrap_or(0);
        let requisicao = String::from_utf8_lossy(&buf[..n]).to_string();
        let (status, tipo, corpo) = tratar_requisicao(&requisicao);
        responder(&mut fluxo, &status, &tipo, &corpo);
    }
    Ok(())
}
