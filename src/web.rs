//! Servidor web local (só 127.0.0.1) e a página da academia antiga:
//! escada de treino de madeira com degraus numerados a giz, halteres de
//! ferro no chão e o quadro-negro de treino com a curva de recompensa.
//! Sem CDN, sem fontes externas: 100% offline, CSS/JS desenhados à mão.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{config_demo, resultado_demo};
use crate::json::resultado_json;
use crate::nucleo::{simular, Config};

pub const PORTA_PADRAO: u16 = 9110;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 911 · Aprendizado Contínuo — academia em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 256 KiB.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", crate::json::escapar(msg)),
    )
}

fn parametro<'a>(query: &'a str, nome: &str) -> Option<&'a str> {
    query.split('&').find_map(|par| {
        let (chave, valor) = par.split_once('=')?;
        if chave == nome {
            Some(valor)
        } else {
            None
        }
    })
}

/// Monta a configuração de /api/simular a partir da query. Parâmetros
/// ausentes caem nos valores da demo; `deriva=nenhuma` desliga a deriva.
fn config_da_query(query: &str) -> Result<Config, String> {
    let padrao = config_demo();
    let passos = match parametro(query, "passos") {
        Some(v) => v
            .parse::<usize>()
            .map_err(|_| format!("passos inválido: {}", v))?,
        None => padrao.passos,
    };
    let epsilon = match parametro(query, "epsilon") {
        Some(v) => v
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| format!("epsilon inválido: {}", v))?,
        None => padrao.epsilon,
    };
    let seed = match parametro(query, "seed") {
        Some(v) => v.parse::<u64>().map_err(|_| format!("seed inválida: {}", v))?,
        None => padrao.seed,
    };
    let deriva = match parametro(query, "deriva") {
        Some("nenhuma") | Some("0") => None,
        Some(v) => Some(
            v.parse::<usize>()
                .map_err(|_| format!("deriva inválida: {}", v))?,
        ),
        // Sem deriva explícita: usa a da demo quando ela cabe no treino.
        None => padrao.deriva.filter(|&d| d < passos),
    };
    let config = Config { passos, epsilon, seed, deriva };
    config.validar()?;
    Ok(config)
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
/// `caminho` pode trazer a query string.
pub fn rotear(metodo: &str, caminho: &str) -> (&'static str, &'static str, String) {
    let (rota, query) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara911\",\"nome\":\"Aprendizado Contínuo\",\"porta\":9110}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, resultado_json(&resultado_demo())),
        ("GET", "/api/simular") => match config_da_query(query) {
            Ok(config) => match simular(&config) {
                Ok(r) => ("200 OK", JSON, resultado_json(&r)),
                Err(msg) => erro("400 Bad Request", &msg),
            },
            Err(msg) => erro("400 Bad Request", &msg),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/simular") => {
            erro("405 Method Not Allowed", "método não permitido neste degrau")
        }
        _ => erro("404 Not Found", "caminho não encontrado na academia"),
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 911 · Aprendizado Contínuo — escada de treino</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; color:#f2ecd8; font-family: Georgia,'Times New Roman',serif;
    background:
      repeating-linear-gradient(0deg, transparent 0 56px, rgba(0,0,0,.18) 56px 58px),
      repeating-linear-gradient(90deg, rgba(0,0,0,.10) 0 2px, transparent 2px 118px),
      linear-gradient(180deg,#55634c 0,#46523f 72%,#3c4736 100%); }
  .chao { height:54px; margin-top:18px;
    background: repeating-linear-gradient(90deg,#6e4f30 0 92px,#5f4228 92px 94px),
      linear-gradient(180deg,#7a5733,#5a3f24);
    border-top:6px solid #4a3420; }
  .academia { max-width:1180px; margin:0 auto; padding:20px 18px 0; }
  /* placa pintada na parede, desbotada */
  .placa { text-align:center; margin:2px 0 16px; }
  .placa .letreiro { display:inline-block; padding:10px 34px 8px; color:#f2ecd8;
    border:3px solid rgba(242,236,216,.75); outline:1px solid rgba(242,236,216,.35);
    outline-offset:5px; background:rgba(38,49,42,.45); }
  .placa h1 { margin:0; font-size:31px; letter-spacing:7px; text-transform:uppercase;
    font-weight:normal; text-shadow:0 2px 0 rgba(0,0,0,.35); }
  .placa h1 .num { font-family:'Courier New',monospace; color:#e8c877; letter-spacing:2px; }
  .placa p { margin:5px 0 0; font-style:italic; color:#d8e2c8; }
  .placa .local { font-family:'Courier New',monospace; font-size:12px; color:#e8c877;
    margin-top:7px; letter-spacing:1px; }
  .salao { display:flex; gap:22px; align-items:flex-start; flex-wrap:wrap; }
  /* escada de treino de madeira */
  .escada-area { flex:1 1 480px; min-width:340px; }
  .escada { position:relative; height:470px; }
  .degrau { position:absolute; width:118px; height:20px;
    background:linear-gradient(180deg,#9a7448,#7a5733 55%,#5f4228);
    border:1px solid #4a3420; border-bottom:5px solid #4a3420;
    box-shadow:0 7px 12px rgba(0,0,0,.4); }
  .degrau::before { content:""; position:absolute; left:8px; right:8px; top:4px; height:2px;
    background:rgba(242,236,216,.28); }
  .degrau .n { position:absolute; right:7px; top:1px; font-family:'Courier New',monospace;
    font-weight:bold; font-size:15px; color:rgba(242,236,216,.9);
    text-shadow:0 0 3px rgba(242,236,216,.5); }
  .degrau.alcancado { background:linear-gradient(180deg,#b98d57,#8a653c 55%,#6e4f30); }
  .degrau.alcancado .n { color:#ffe9a8; }
  .degrau .risco { position:absolute; left:10px; top:8px; width:34px; height:3px;
    background:rgba(242,236,216,.55); transform:rotate(-4deg); border-radius:2px; }
  .corrimao { position:absolute; left:6%; bottom:8%; width:104%; height:9px;
    background:linear-gradient(180deg,#3a3a3a,#171717); border-radius:5px;
    transform:rotate(-33deg); transform-origin:left center; opacity:.85; }
  #atleta { position:absolute; width:54px; height:92px; transition:left .7s ease,bottom .7s ease;
    filter:drop-shadow(0 4px 4px rgba(0,0,0,.45)); }
  .giz-parede { position:absolute; font-family:'Courier New',monospace; color:rgba(242,236,216,.75);
    font-size:14px; transform:rotate(-3deg); }
  /* halteres de ferro no chão */
  .halteres { display:flex; gap:10px; margin-top:6px; }
  .haltere { flex:1; text-align:center; padding:8px 2px 6px; background:rgba(38,49,42,.5);
    border:1px solid rgba(242,236,216,.25); }
  .haltere .ferro { display:flex; align-items:center; justify-content:center; height:38px; }
  .haltere .prato { background:radial-gradient(circle at 38% 35%,#5a5a5a,#262626 70%);
    border:2px solid #101010; border-radius:50%; }
  .haltere .barra { width:26px; height:7px; background:linear-gradient(180deg,#8a8a8a,#3d3d3d); }
  .haltere .nome { font-family:'Courier New',monospace; font-size:13px; color:#f2ecd8; }
  .haltere .pux { font-family:'Courier New',monospace; font-size:11px; color:#cfe0c0; }
  .haltere .trilho { height:8px; margin:5px 8px 2px; background:rgba(0,0,0,.4); }
  .haltere .preenche { height:100%; width:0; background:#9db894; transition:width .6s ease; }
  .haltere.preferido { border-color:#e8c877; box-shadow:0 0 0 1px #e8c877 inset; }
  .haltere.preferido .preenche { background:#e8c877; }
  .haltere.preferido .nome { color:#ffe9a8; font-weight:bold; }
  /* quadro-negro de treino */
  .quadro { flex:1 1 500px; min-width:360px; background:#26312a;
    border:12px solid #6e4f30; outline:2px solid #4a3420;
    box-shadow:0 18px 36px rgba(0,0,0,.5), inset 0 0 70px rgba(0,0,0,.45);
    padding:16px 20px 18px; }
  .quadro h2 { margin:0 0 2px; font-size:21px; letter-spacing:3px; text-transform:uppercase;
    font-weight:normal; color:#f2ecd8; }
  .quadro .sub { font-family:'Courier New',monospace; font-size:12.5px; color:#cfe0c0; margin-bottom:12px; }
  .controles { display:flex; flex-wrap:wrap; gap:12px 16px; align-items:flex-end;
    font-family:'Courier New',monospace; font-size:13px; color:#cfe0c0; }
  .controles label { display:flex; flex-direction:column; gap:4px; }
  .controles input[type=number] { width:96px; background:transparent; color:#f2ecd8;
    border:none; border-bottom:2px dashed rgba(242,236,216,.65); padding:3px 2px;
    font-family:'Courier New',monospace; font-size:16px; }
  .controles input[type=number]:focus { outline:none; border-bottom-color:#e8c877; }
  .controles .deriva-linha { flex-direction:row; align-items:center; gap:7px; padding-bottom:5px; }
  #treinar { font-family:Georgia,serif; font-size:17px; letter-spacing:2px; cursor:pointer;
    background:transparent; color:#ffe9a8; border:2px solid #e8c877; padding:8px 22px;
    text-transform:uppercase; }
  #treinar:hover { background:rgba(232,200,119,.16); }
  #curva { width:100%; height:230px; display:block; margin-top:14px; }
  .legenda { font-family:'Courier New',monospace; font-size:12px; color:#cfe0c0; margin-top:4px; }
  .legenda .branco { color:#f2ecd8; } .legenda .verde { color:#8fc97f; }
  .legenda .vermelho { color:#d98a80; } .legenda .amarelo { color:#e8c877; }
  #placar { font-family:'Courier New',monospace; font-size:14.5px; line-height:1.75;
    color:#f2ecd8; margin-top:12px; border-top:1px dashed rgba(242,236,216,.4); padding-top:10px;
    white-space:pre-wrap; }
  #placar b { color:#ffe9a8; }
  .aviso { margin-top:12px; font-style:italic; font-size:13.5px; color:#d8b8a8;
    border:1px dashed rgba(217,138,128,.6); padding:8px 12px; }
  #erro { color:#ffb3a3; font-family:'Courier New',monospace; font-size:13px; min-height:18px; margin-top:8px; }
</style>
</head>
<body>
<div class="academia">
  <div class="placa">
    <div class="letreiro">
      <h1>Academia <span class="num">ARA 911</span></h1>
      <p>Aprendizado Contínuo — subir degrau a degrau, reaprender quando o treino muda</p>
    </div>
    <div class="local">100% local e privado · 127.0.0.1:9110 · sem rede, sem contas</div>
  </div>
  <div class="salao">
    <div class="escada-area">
      <div class="escada" id="escada">
        <div class="corrimao"></div>
        <div class="giz-parede" style="left:4%;top:6%">epsilon-greedy:<br>explorar × aproveitar</div>
        <div class="giz-parede" style="right:2%;top:44%;transform:rotate(2deg)">o melhor haltere<br>pode trocar…</div>
        <svg id="atleta" viewBox="0 0 54 92" aria-label="atleta subindo a escada">
          <circle cx="30" cy="10" r="8" fill="#e8c39a" stroke="#4a3420" stroke-width="2"/>
          <path d="M28 18 L24 46" stroke="#7c3f2a" stroke-width="7" stroke-linecap="round"/>
          <path d="M24 46 L12 66 L10 86" stroke="#2e4638" stroke-width="6" fill="none" stroke-linecap="round"/>
          <path d="M24 46 L38 62 L44 80" stroke="#2e4638" stroke-width="6" fill="none" stroke-linecap="round"/>
          <path d="M27 24 L44 34" stroke="#e8c39a" stroke-width="5" stroke-linecap="round"/>
          <g><rect x="40" y="31" width="10" height="5" fill="#3d3d3d"/>
             <circle cx="39" cy="33" r="7" fill="#262626"/><circle cx="51" cy="33" r="7" fill="#262626"/></g>
          <path d="M27 24 L12 38" stroke="#e8c39a" stroke-width="5" stroke-linecap="round"/>
        </svg>
      </div>
      <div class="halteres" id="halteres"></div>
    </div>
    <div class="quadro">
      <h2>Quadro de treino</h2>
      <div class="sub">bandit de 5 halteres · recompensa 0 ou 1 · probabilidades declaradas</div>
      <div class="controles">
        <label>passos <input type="number" id="passos" value="1000" min="10" max="1000000" step="50"></label>
        <label>epsilon <input type="number" id="epsilon" value="0.10" min="0" max="1" step="0.01"></label>
        <label>seed <input type="number" id="seed" value="911" min="0" step="1"></label>
        <label class="deriva-linha"><input type="checkbox" id="com-deriva" checked> deriva após
          <input type="number" id="deriva" value="500" min="1" step="50" style="width:76px"></label>
        <button id="treinar" type="button">Treinar</button>
      </div>
      <div id="erro"></div>
      <canvas id="curva" width="640" height="300"></canvas>
      <div class="legenda"><span class="branco">— média acumulada</span> ·
        <span class="verde">— média da janela (100)</span> ·
        <span class="vermelho">┊ deriva</span> · <span class="amarelo">│ detectada</span></div>
      <div id="placar">aquecendo os halteres…</div>
      <div class="aviso">Aprendizado de brinquedo, rotulado: simulação local e determinística
        com probabilidades declaradas no código — sem IA real e sem dados ao vivo.
        Ao detectar a deriva, o agente zera as estimativas e reaprende.</div>
    </div>
  </div>
</div>
<div class="chao"></div>
<script>
"use strict";
var escada = document.getElementById("escada");
var degraus = [];
for (var i = 0; i < 10; i++) {
  var d = document.createElement("div");
  d.className = "degrau";
  d.style.left = (3 + i * 8.6) + "%";
  d.style.bottom = (4 + i * 9.2) + "%";
  d.innerHTML = '<span class="risco"></span><span class="n">' + (i + 1) + "</span>";
  escada.appendChild(d);
  degraus.push(d);
}
function fmt(v, casas) { return Number(v).toFixed(casas).replace(".", ","); }
function desenharCurva(dados) {
  var cv = document.getElementById("curva"), ctx = cv.getContext("2d");
  var W = cv.width, H = cv.height, x0 = 46, x1 = W - 14, y0 = 18, y1 = H - 34;
  ctx.clearRect(0, 0, W, H);
  ctx.font = "13px 'Courier New',monospace";
  [0, 0.25, 0.5, 0.75, 1].forEach(function (m) {
    var y = y1 - m * (y1 - y0);
    ctx.strokeStyle = "rgba(207,224,192,.25)"; ctx.setLineDash([4, 5]);
    ctx.beginPath(); ctx.moveTo(x0, y); ctx.lineTo(x1, y); ctx.stroke();
    ctx.setLineDash([]); ctx.fillStyle = "#9db894"; ctx.textAlign = "right";
    ctx.fillText(fmt(m, 2), x0 - 7, y + 4);
  });
  ctx.strokeStyle = "#cfe0c0"; ctx.lineWidth = 2;
  ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x0, y1); ctx.lineTo(x1, y1); ctx.stroke();
  ctx.fillStyle = "#9db894"; ctx.textAlign = "center";
  [0, Math.floor(dados.passos / 2), dados.passos].forEach(function (p) {
    ctx.fillText(String(p), x0 + p / dados.passos * (x1 - x0), y1 + 20);
  });
  function marca(passo, cor, rotulo, tracejada) {
    var x = x0 + passo / dados.passos * (x1 - x0);
    ctx.strokeStyle = cor; ctx.lineWidth = 2;
    ctx.setLineDash(tracejada ? [7, 5] : []);
    ctx.beginPath(); ctx.moveTo(x, y0); ctx.lineTo(x, y1); ctx.stroke();
    ctx.setLineDash([]); ctx.fillStyle = cor; ctx.textAlign = "center";
    ctx.fillText(rotulo, x, y0 - 5);
  }
  if (dados.deriva !== null) marca(dados.deriva, "#d98a80", "deriva " + (dados.deriva + 1), true);
  if (dados.deteccao !== null) marca(dados.deteccao, "#e8c877", "detectada " + dados.deteccao, false);
  [["media_janela", "#8fc97f", 2], ["media_acumulada", "#f2ecd8", 3]].forEach(function (serie) {
    ctx.strokeStyle = serie[1]; ctx.lineWidth = serie[2]; ctx.lineJoin = "round";
    ctx.beginPath();
    dados.curva.forEach(function (p, idx) {
      var x = x0 + p.passo / dados.passos * (x1 - x0);
      var y = y1 - Math.max(0, Math.min(1, p[serie[0]])) * (y1 - y0);
      if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.stroke();
  });
}
function mostrar(dados) {
  desenharCurva(dados);
  var maxPux = Math.max.apply(null, dados.bracos.map(function (b) { return b.puxadas; }).concat([1]));
  document.getElementById("halteres").innerHTML = dados.bracos.map(function (b) {
    var tam = 20 + parseInt(b.nome, 10);
    var pref = b.nome === dados.braco_preferido ? " preferido" : "";
    return '<div class="haltere' + pref + '"><div class="ferro">' +
      '<span class="prato" style="width:' + tam + 'px;height:' + tam + 'px"></span>' +
      '<span class="barra"></span>' +
      '<span class="prato" style="width:' + tam + 'px;height:' + tam + 'px"></span></div>' +
      '<div class="nome">' + b.nome + '</div>' +
      '<div class="pux">' + b.puxadas + " puxadas · Q " + fmt(b.estimativa, 3) + "</div>" +
      '<div class="pux">p ' + fmt(b.p_antes, 2) + " → " + fmt(b.p_depois, 2) + "</div>" +
      '<div class="trilho"><div class="preenche" style="width:' +
      Math.round(b.puxadas / maxPux * 100) + '%"></div></div></div>';
  }).join("");
  var ultima = dados.curva[dados.curva.length - 1];
  var degrau = Math.max(0, Math.min(9, Math.round(ultima.media_janela * 10) - 1));
  degraus.forEach(function (d, idx) { d.classList.toggle("alcancado", idx <= degrau); });
  var atleta = document.getElementById("atleta");
  atleta.style.left = (6 + degrau * 8.6) + "%";
  atleta.style.bottom = (7.5 + degrau * 9.2) + "%";
  var derivaTxt = dados.deriva === null ? "sem deriva" :
    "deriva no passo " + (dados.deriva + 1) + (dados.deteccao === null ?
      " · detector não confirmou" :
      " · detectada no passo " + dados.deteccao + " (" +
      (dados.deteccao - dados.deriva - 1) + " depois) · reinícios " + dados.reinicios);
  document.getElementById("placar").innerHTML =
    "recompensa <b>" + dados.recompensa_total + "/" + dados.passos + "</b> · média <b>" +
    fmt(dados.media, 3) + "</b> (1ª metade " + fmt(dados.media_primeira_metade, 3) +
    " · 2ª " + fmt(dados.media_segunda_metade, 3) + ")\n" +
    "regret esperado <b>" + fmt(dados.regret, 2) + "</b> · oráculo esperado " +
    fmt(dados.oraculo_esperado, 2) + "\n" +
    "haltere preferido ao fim: <b>" + dados.braco_preferido + "</b>\n" + derivaTxt;
  document.getElementById("erro").textContent = "";
}
function treinar(url) {
  fetch(url).then(function (r) { return r.json(); }).then(function (dados) {
    if (dados.erro) { document.getElementById("erro").textContent = dados.erro; return; }
    mostrar(dados);
  }).catch(function () {
    document.getElementById("erro").textContent = "não consegui falar com a API local";
  });
}
document.getElementById("treinar").addEventListener("click", function () {
  var q = "?passos=" + encodeURIComponent(document.getElementById("passos").value) +
    "&epsilon=" + encodeURIComponent(document.getElementById("epsilon").value) +
    "&seed=" + encodeURIComponent(document.getElementById("seed").value) +
    "&deriva=" + (document.getElementById("com-deriva").checked ?
      encodeURIComponent(document.getElementById("deriva").value) : "nenhuma");
  treinar("/api/simular" + q);
});
treinar("/api/demo");
</script>
</body>
</html>
"##;
