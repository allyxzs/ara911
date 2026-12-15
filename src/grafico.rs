//! Gráfico SVG da demonstração, desenhado à mão pelo próprio código: o
//! quadro de treino da academia antiga, com a curva de recompensa a giz,
//! a marca da deriva, a detecção e os halteres com as puxadas.
//! Saída determinística (conferida byte a byte no CI).

use crate::exemplo::resultado_demo;
use crate::nucleo::{fmt, Resultado, BRACOS};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn grafico_svg() -> String {
    grafico_de(&resultado_demo())
}

pub fn grafico_de(r: &Resultado) -> String {
    let c = &r.config;
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    // parede verde desbotada da academia
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#46523f\"/>\n");
    for i in 0..8 {
        let y = 58 + i * 58;
        s.push_str(&format!(
            "<line x1=\"0\" y1=\"{y}\" x2=\"820\" y2=\"{y}\" stroke=\"#3c4736\" stroke-width=\"2\"/>\n"
        ));
    }
    // quadro-negro de treino com moldura de madeira
    s.push_str("<rect x=\"30\" y=\"24\" width=\"760\" height=\"382\" fill=\"#6e4f30\"/>\n");
    s.push_str("<rect x=\"42\" y=\"36\" width=\"736\" height=\"358\" fill=\"#26312a\"/>\n");
    // título a giz
    s.push_str("<text x=\"66\" y=\"76\" font-family=\"Georgia,serif\" font-size=\"29\" font-weight=\"bold\" fill=\"#f2ecd8\">ARA 911 · Aprendizado Contínuo</text>\n");
    s.push_str(&format!(
        "<text x=\"66\" y=\"100\" font-family=\"'Courier New',monospace\" font-size=\"14\" fill=\"#cfe0c0\">quadro de treino — {} passos · epsilon {} · seed {} · deriva após o passo {}</text>\n",
        c.passos,
        fmt(c.epsilon, 2),
        c.seed,
        c.deriva.map(|d| d.to_string()).unwrap_or_else(|| "—".into())
    ));
    s.push_str(&format!(
        "<text x=\"754\" y=\"76\" text-anchor=\"end\" font-family=\"'Courier New',monospace\" font-size=\"15\" fill=\"#e8c877\">recompensa {}/{} · média {}</text>\n",
        r.recompensa_total,
        c.passos,
        fmt(r.media, 3)
    ));
    s.push_str(&format!(
        "<text x=\"754\" y=\"100\" text-anchor=\"end\" font-family=\"'Courier New',monospace\" font-size=\"15\" fill=\"#e8c877\">regret {}</text>\n",
        fmt(r.regret, 2)
    ));

    // área do gráfico: x = passo, y = média de recompensa 0..1
    let (x0, x1, y0, y1) = (86.0f64, 754.0f64, 132.0f64, 308.0f64);
    let px = |passo: usize| x0 + (passo as f64 / c.passos as f64) * (x1 - x0);
    let py = |media: f64| y1 - media.clamp(0.0, 1.0) * (y1 - y0);
    for (media, rotulo) in [(0.0, "0"), (0.25, "0,25"), (0.5, "0,5"), (0.75, "0,75"), (1.0, "1")] {
        let y = py(media);
        s.push_str(&format!(
            "<line x1=\"{x0:.1}\" y1=\"{y:.1}\" x2=\"{x1:.1}\" y2=\"{y:.1}\" stroke=\"#3d4a40\" stroke-width=\"1\" stroke-dasharray=\"4 5\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-family=\"'Courier New',monospace\" font-size=\"12\" fill=\"#9db894\">{}</text>\n",
            x0 - 8.0,
            y + 4.0,
            rotulo
        ));
    }
    s.push_str(&format!(
        "<line x1=\"{x0:.1}\" y1=\"{y0:.1}\" x2=\"{x0:.1}\" y2=\"{y1:.1}\" stroke=\"#cfe0c0\" stroke-width=\"2\"/>\n"
    ));
    s.push_str(&format!(
        "<line x1=\"{x0:.1}\" y1=\"{y1:.1}\" x2=\"{x1:.1}\" y2=\"{y1:.1}\" stroke=\"#cfe0c0\" stroke-width=\"2\"/>\n"
    ));
    for passo in [0, c.passos / 2, c.passos] {
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"'Courier New',monospace\" font-size=\"12\" fill=\"#9db894\">{}</text>\n",
            px(passo),
            y1 + 20.0,
            passo
        ));
    }
    // marca da deriva (giz vermelho) e da detecção (giz amarelo)
    if let Some(d) = c.deriva {
        let x = px(d);
        s.push_str(&format!(
            "<line x1=\"{x:.1}\" y1=\"{y0:.1}\" x2=\"{x:.1}\" y2=\"{y1:.1}\" stroke=\"#d98a80\" stroke-width=\"2\" stroke-dasharray=\"7 5\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"'Courier New',monospace\" font-size=\"13\" font-weight=\"bold\" fill=\"#d98a80\">deriva {}</text>\n",
            x,
            y0 - 8.0,
            d + 1
        ));
    }
    if let Some(det) = r.deteccao {
        let x = px(det);
        s.push_str(&format!(
            "<line x1=\"{x:.1}\" y1=\"{y0:.1}\" x2=\"{x:.1}\" y2=\"{y1:.1}\" stroke=\"#e8c877\" stroke-width=\"2\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"'Courier New',monospace\" font-size=\"13\" font-weight=\"bold\" fill=\"#e8c877\">detectada {}</text>\n",
            x + 34.0,
            y0 + 16.0,
            det
        ));
    }
    // curvas: média acumulada (giz branco) e média da janela (giz verde)
    for (janela, cor, largura) in [(false, "#f2ecd8", 3), (true, "#8fc97f", 2)] {
        let pontos: Vec<String> = r
            .curva
            .iter()
            .map(|p| {
                let m = if janela { p.media_janela } else { p.media_acumulada };
                format!("{:.1},{:.1}", px(p.passo), py(m))
            })
            .collect();
        s.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>\n",
            pontos.join(" "),
            cor,
            largura
        ));
    }
    s.push_str("<text x=\"86\" y=\"352\" font-family=\"'Courier New',monospace\" font-size=\"13\" fill=\"#f2ecd8\">— média acumulada</text>\n");
    s.push_str("<text x=\"300\" y=\"352\" font-family=\"'Courier New',monospace\" font-size=\"13\" fill=\"#8fc97f\">— média da janela (100 passos)</text>\n");

    // halteres no rodapé do quadro: puxadas de cada braço
    let max_puxadas = r.bracos.iter().map(|b| b.puxadas).max().unwrap_or(1).max(1);
    for (i, b) in r.bracos.iter().enumerate() {
        let x = 86 + i * 138;
        let largura = (b.puxadas as f64 / max_puxadas as f64 * 104.0).round() as i64;
        let cor = if i == r.braco_preferido { "#e8c877" } else { "#9db894" };
        s.push_str(&format!(
            "<text x=\"{x}\" y=\"376\" font-family=\"'Courier New',monospace\" font-size=\"13\" fill=\"#cfe0c0\">haltere {}</text>\n",
            esc(BRACOS[i].nome)
        ));
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"382\" width=\"104\" height=\"10\" fill=\"#3d4a40\"/>\n"
        ));
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"382\" width=\"{largura}\" height=\"10\" fill=\"{cor}\"/>\n"
        ));
    }
    s.push_str("<text x=\"754\" y=\"438\" text-anchor=\"end\" font-family=\"'Courier New',monospace\" font-size=\"12\" fill=\"#cfe0c0\">127.0.0.1:9110 · 100% local · aprendizado de brinquedo</text>\n");
    s.push_str("</svg>\n");
    s
}
