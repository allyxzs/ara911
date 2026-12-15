//! Configuração da demonstração: o arquivo `exemplo/config.txt` embutido
//! no binário, para a demo ser idêntica em qualquer máquina (sem depender
//! de relógio, mtime ou git).

use crate::nucleo::{simular, Config, Resultado};

/// O texto de `exemplo/config.txt`, embutido em tempo de compilação.
pub const CONFIG_DEMO_TEXTO: &str = include_str!("../exemplo/config.txt");

/// Lê uma configuração `chave=valor` (passos, epsilon, seed, deriva).
/// `deriva=nenhuma` (ou ausente) desliga a troca de probabilidades.
pub fn ler_config(texto: &str) -> Result<Config, String> {
    let mut passos: Option<usize> = None;
    let mut epsilon: Option<f64> = None;
    let mut seed: Option<u64> = None;
    let mut deriva: Option<Option<usize>> = None;
    for linha in texto.lines() {
        let linha = linha.split('#').next().unwrap_or("").trim();
        if linha.is_empty() {
            continue;
        }
        let (chave, valor) = linha
            .split_once('=')
            .ok_or_else(|| format!("linha de configuração sem '=': {}", linha))?;
        let (chave, valor) = (chave.trim(), valor.trim());
        match chave {
            "passos" => {
                passos = Some(
                    valor
                        .parse()
                        .map_err(|_| format!("passos inválido: {}", valor))?,
                )
            }
            "epsilon" => {
                epsilon = Some(
                    valor
                        .replace(',', ".")
                        .parse()
                        .map_err(|_| format!("epsilon inválido: {}", valor))?,
                )
            }
            "seed" => {
                seed = Some(valor.parse().map_err(|_| format!("seed inválida: {}", valor))?)
            }
            "deriva" => {
                deriva = Some(if valor == "nenhuma" || valor == "0" {
                    None
                } else {
                    Some(
                        valor
                            .parse()
                            .map_err(|_| format!("deriva inválida: {}", valor))?,
                    )
                })
            }
            outra => return Err(format!("chave de configuração desconhecida: {}", outra)),
        }
    }
    let config = Config {
        passos: passos.ok_or("configuração sem passos")?,
        epsilon: epsilon.ok_or("configuração sem epsilon")?,
        seed: seed.ok_or("configuração sem seed")?,
        deriva: deriva.unwrap_or(None),
    };
    config.validar()?;
    Ok(config)
}

/// A configuração fixa da demonstração (1000 passos, epsilon 0,10,
/// seed 911, deriva após o passo 500).
pub fn config_demo() -> Config {
    ler_config(CONFIG_DEMO_TEXTO).expect("exemplo/config.txt é válido")
}

/// Roda a demonstração determinística.
pub fn resultado_demo() -> Resultado {
    simular(&config_demo()).expect("configuração da demo é válida")
}
