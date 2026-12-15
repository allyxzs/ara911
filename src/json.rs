//! JSON mínimo, só stdlib: escapar texto e montar as respostas da API.

use crate::nucleo::{Resultado, BRACOS};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Número JSON com 4 casas decimais (ponto decimal, sem "-0.0000").
fn num(v: f64) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{:.4}", v)
}

/// O resultado da simulação como JSON: configuração, totais, regret,
/// detecção, halteres e a curva de recompensa amostrada.
pub fn resultado_json(r: &Resultado) -> String {
    let c = &r.config;
    let bracos: Vec<String> = r
        .bracos
        .iter()
        .enumerate()
        .map(|(i, b)| {
            format!(
                "{{\"nome\":\"{}\",\"p_antes\":{},\"p_depois\":{},\"puxadas\":{},\
                 \"recompensas\":{},\"estimativa\":{}}}",
                escapar(BRACOS[i].nome),
                num(BRACOS[i].p_antes),
                num(BRACOS[i].p_depois),
                b.puxadas,
                b.recompensas,
                num(b.estimativa)
            )
        })
        .collect();
    let curva: Vec<String> = r
        .curva
        .iter()
        .map(|p| {
            format!(
                "{{\"passo\":{},\"media_acumulada\":{},\"media_janela\":{},\
                 \"regret_acumulado\":{}}}",
                p.passo,
                num(p.media_acumulada),
                num(p.media_janela),
                num(p.regret_acumulado)
            )
        })
        .collect();
    format!(
        "{{\"passos\":{},\"epsilon\":{},\"seed\":{},\"deriva\":{},\
         \"recompensa_total\":{},\"media\":{},\"media_primeira_metade\":{},\
         \"media_segunda_metade\":{},\"regret\":{},\"oraculo_esperado\":{},\
         \"deteccao\":{},\"reinicios\":{},\"braco_preferido\":\"{}\",\
         \"bracos\":[{}],\"curva\":[{}],\
         \"aviso\":\"aprendizado de brinquedo: simulacao local deterministica, sem IA real\"}}",
        c.passos,
        num(c.epsilon),
        c.seed,
        match c.deriva {
            Some(d) => d.to_string(),
            None => "null".to_string(),
        },
        r.recompensa_total,
        num(r.media),
        num(r.media_primeira_metade),
        num(r.media_segunda_metade),
        num(r.regret),
        num(r.oraculo_esperado),
        match r.deteccao {
            Some(d) => d.to_string(),
            None => "null".to_string(),
        },
        r.reinicios,
        escapar(BRACOS[r.braco_preferido].nome),
        bracos.join(","),
        curva.join(",")
    )
}
