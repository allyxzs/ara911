//! Núcleo do ARA 911 · Aprendizado Contínuo.
//!
//! Aprendizado de brinquedo, rotulado como tal: um bandit multi-braço
//! (epsilon-greedy) sobre probabilidades declaradas neste arquivo, com RNG
//! próprio de seed fixa. É uma simulação local e determinística para
//! estudar exploração × aproveitamento, arrependimento (regret) e deriva
//! de conceito — não há IA real, dados ao vivo nem rede.
//!
//! Os "braços" são os halteres da academia: cada um paga recompensa 1 com
//! a probabilidade declarada e 0 caso contrário. Na deriva, as
//! probabilidades trocam depois de um passo fixo e o melhor haltere muda;
//! um detector por janelas compara a recompensa média recente com a da
//! janela anterior e, ao confirmar a queda, sinaliza a mudança e zera as
//! estimativas para o agente reaprender.

/// Um braço do bandit: nome do haltere e probabilidades antes/depois da deriva.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Braco {
    pub nome: &'static str,
    pub p_antes: f64,
    pub p_depois: f64,
}

/// Os cinco halteres. Antes da deriva o melhor é o de 20 kg (p = 0,80);
/// depois da deriva o melhor passa a ser o de 10 kg (p = 0,85) e o de
/// 20 kg desaba para 0,25 — é essa troca que o detector precisa pegar.
pub const BRACOS: [Braco; 5] = [
    Braco { nome: "5 kg", p_antes: 0.15, p_depois: 0.15 },
    Braco { nome: "10 kg", p_antes: 0.35, p_depois: 0.85 },
    Braco { nome: "15 kg", p_antes: 0.50, p_depois: 0.50 },
    Braco { nome: "20 kg", p_antes: 0.80, p_depois: 0.25 },
    Braco { nome: "25 kg", p_antes: 0.40, p_depois: 0.40 },
];

/// Janela (em passos) de cada lado do detector de deriva.
pub const JANELA_DETECTOR: usize = 50;
/// De quantos em quantos passos o detector é avaliado.
pub const PASSO_DETECTOR: usize = 10;
/// Queda mínima da média recente contra a anterior para suspeitar de deriva.
pub const LIMIAR_DERIVA: f64 = 0.25;
/// O detector só suspeita se o agente vinha bem (média anterior alta):
/// queda a partir de um patamar baixo é ruído do aquecimento, não deriva.
pub const PATAMAR_DETECTOR: f64 = 0.55;
/// Janela da média móvel mostrada na curva de recompensa.
pub const JANELA_CURVA: usize = 100;

/// Configuração de uma simulação.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    pub passos: usize,
    pub epsilon: f64,
    pub seed: u64,
    /// Passo após o qual as probabilidades trocam (`None` = sem deriva).
    /// Com `deriva = Some(500)`, os passos 1..=500 usam `p_antes` e os
    /// passos 501 em diante usam `p_depois`.
    pub deriva: Option<usize>,
}

impl Config {
    pub fn validar(&self) -> Result<(), String> {
        if !(10..=1_000_000).contains(&self.passos) {
            return Err(format!(
                "passos deve ficar entre 10 e 1000000 (veio {})",
                self.passos
            ));
        }
        if !self.epsilon.is_finite() || !(0.0..=1.0).contains(&self.epsilon) {
            return Err(format!(
                "epsilon deve ficar entre 0 e 1 (veio {})",
                self.epsilon
            ));
        }
        if let Some(d) = self.deriva {
            if d == 0 || d >= self.passos {
                return Err(format!(
                    "deriva deve ficar entre 1 e {} (veio {})",
                    self.passos - 1,
                    d
                ));
            }
        }
        Ok(())
    }

    /// Probabilidade verdadeira do braço `i` no passo `passo` (1-based).
    pub fn probabilidade(&self, i: usize, passo: usize) -> f64 {
        match self.deriva {
            Some(d) if passo > d => BRACOS[i].p_depois,
            _ => BRACOS[i].p_antes,
        }
    }

    /// Índice do melhor braço verdadeiro no passo `passo` (o oráculo).
    pub fn melhor_braco(&self, passo: usize) -> usize {
        let mut melhor = 0;
        for i in 1..BRACOS.len() {
            if self.probabilidade(i, passo) > self.probabilidade(melhor, passo) {
                melhor = i;
            }
        }
        melhor
    }
}

/// RNG próprio: xorshift64* (Marsaglia/Vigna), só aritmética de u64.
/// Determinístico entre plataformas — mesma seed, mesma sequência.
#[derive(Debug, Clone)]
pub struct Xorshift64 {
    estado: u64,
}

impl Xorshift64 {
    pub fn new(seed: u64) -> Self {
        // Seed 0 travaria o xorshift em zero; remapeia para uma constante.
        let estado = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Xorshift64 { estado }
    }

    pub fn proximo_u64(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniforme em [0, 1) com 53 bits de mantissa.
    pub fn proximo_f64(&mut self) -> f64 {
        (self.proximo_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Índice uniforme em 0..n.
    pub fn indice(&mut self, n: usize) -> usize {
        (self.proximo_f64() * n as f64) as usize % n
    }
}

/// Um ponto amostrado da curva de recompensa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PontoCurva {
    pub passo: usize,
    pub media_acumulada: f64,
    pub media_janela: f64,
    pub regret_acumulado: f64,
}

/// Estatísticas finais de um braço.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EstatBraco {
    pub puxadas: usize,
    pub recompensas: usize,
    /// Estimativa Q atual do agente (média incremental desde o último
    /// reinício); 0 se o braço não foi puxado desde então.
    pub estimativa: f64,
    /// Puxadas desde o último reinício das estimativas.
    pub puxadas_desde_reinicio: usize,
}

/// Resultado completo de uma simulação.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub config: Config,
    pub recompensa_total: usize,
    pub media: f64,
    /// Regret esperado acumulado: soma, passo a passo, de
    /// p(melhor braço) − p(braço escolhido), com as probabilidades
    /// verdadeiras daquele passo.
    pub regret: f64,
    /// Recompensa esperada do oráculo que sempre puxa o melhor braço.
    pub oraculo_esperado: f64,
    pub bracos: [EstatBraco; 5],
    pub curva: Vec<PontoCurva>,
    /// Passo em que o detector confirmou a deriva, se confirmou.
    pub deteccao: Option<usize>,
    /// Quantas vezes as estimativas foram zeradas após uma detecção.
    pub reinicios: usize,
    /// Braço com maior estimativa Q ao fim do treino.
    pub braco_preferido: usize,
    /// Média de recompensa da primeira e da segunda metade do treino.
    pub media_primeira_metade: f64,
    pub media_segunda_metade: f64,
}

/// Detector de deriva por janelas: a cada `PASSO_DETECTOR` passos, compara
/// a média das últimas `JANELA_DETECTOR` recompensas com a média das
/// `JANELA_DETECTOR` anteriores. Queda maior que `LIMIAR_DERIVA` em duas
/// avaliações seguidas confirma a deriva (a confirmação dupla derruba o
/// falso alarme). Depois de confirmar, entra em quarentena por duas
/// janelas para não disparar de novo enquanto o agente reaprende.
#[derive(Debug, Clone)]
pub struct DetectorDeriva {
    suspeitas_seguidas: usize,
    quarentena_ate: usize,
}

impl DetectorDeriva {
    pub fn new() -> Self {
        DetectorDeriva { suspeitas_seguidas: 0, quarentena_ate: 0 }
    }

    /// Alimenta o histórico de recompensas até o passo atual (1-based).
    /// Devolve `true` só no passo em que a deriva é confirmada.
    pub fn avaliar(&mut self, recompensas: &[u8], passo: usize) -> bool {
        if passo < 2 * JANELA_DETECTOR
            || passo % PASSO_DETECTOR != 0
            || passo <= self.quarentena_ate
        {
            return false;
        }
        let recente: f64 = recompensas[passo - JANELA_DETECTOR..passo]
            .iter()
            .map(|&r| r as f64)
            .sum::<f64>()
            / JANELA_DETECTOR as f64;
        let anterior: f64 = recompensas[passo - 2 * JANELA_DETECTOR..passo - JANELA_DETECTOR]
            .iter()
            .map(|&r| r as f64)
            .sum::<f64>()
            / JANELA_DETECTOR as f64;
        if anterior >= PATAMAR_DETECTOR && anterior - recente > LIMIAR_DERIVA {
            self.suspeitas_seguidas += 1;
            if self.suspeitas_seguidas >= 2 {
                self.suspeitas_seguidas = 0;
                self.quarentena_ate = passo + 2 * JANELA_DETECTOR;
                return true;
            }
        } else {
            self.suspeitas_seguidas = 0;
        }
        false
    }
}

impl Default for DetectorDeriva {
    fn default() -> Self {
        Self::new()
    }
}

/// Roda a simulação epsilon-greedy inteira, de forma determinística.
///
/// Regras do treino:
/// - os primeiros passos puxam cada haltere uma vez (aquecimento), e o
///   mesmo acontece depois de um reinício por deriva detectada;
/// - depois, com probabilidade epsilon explora um braço uniforme; senão
///   aproveita o braço de maior estimativa Q (empate: menor índice);
/// - Q é a média incremental das recompensas do braço desde o reinício;
/// - ao confirmar deriva, o detector zera Q e contadores de estimativa
///   (as puxadas totais do relatório não são apagadas).
pub fn simular(config: &Config) -> Result<Resultado, String> {
    config.validar()?;
    let k = BRACOS.len();
    let mut rng = Xorshift64::new(config.seed);
    let mut q = [0.0f64; 5];
    let mut contagem = [0usize; 5]; // desde o último reinício
    let mut puxadas = [0usize; 5];
    let mut recompensas_braco = [0usize; 5];
    let mut recompensas: Vec<u8> = Vec::with_capacity(config.passos);
    let mut total = 0usize;
    let mut regret = 0.0f64;
    let mut oraculo = 0.0f64;
    let mut detector = DetectorDeriva::new();
    let mut deteccao: Option<usize> = None;
    let mut reinicios = 0usize;
    // Amostragem da curva: no máximo ~51 pontos, sempre incluindo o fim.
    let passo_amostra = (config.passos / 50).max(1);
    let mut curva: Vec<PontoCurva> = Vec::new();

    for passo in 1..=config.passos {
        // Escolha do braço: aquecimento, exploração ou aproveitamento.
        let braco = if let Some(i) = (0..k).find(|&i| contagem[i] == 0) {
            i
        } else if rng.proximo_f64() < config.epsilon {
            rng.indice(k)
        } else {
            let mut melhor = 0;
            for i in 1..k {
                if q[i] > q[melhor] {
                    melhor = i;
                }
            }
            melhor
        };

        let p = config.probabilidade(braco, passo);
        let p_melhor = config.probabilidade(config.melhor_braco(passo), passo);
        let recompensa: u8 = if rng.proximo_f64() < p { 1 } else { 0 };

        contagem[braco] += 1;
        q[braco] += (recompensa as f64 - q[braco]) / contagem[braco] as f64;
        puxadas[braco] += 1;
        recompensas_braco[braco] += recompensa as usize;
        total += recompensa as usize;
        recompensas.push(recompensa);
        regret += p_melhor - p;
        oraculo += p_melhor;

        if passo % passo_amostra == 0 || passo == config.passos {
            let ini_janela = passo.saturating_sub(JANELA_CURVA);
            let soma_janela: usize =
                recompensas[ini_janela..passo].iter().map(|&r| r as usize).sum();
            curva.push(PontoCurva {
                passo,
                media_acumulada: total as f64 / passo as f64,
                media_janela: soma_janela as f64 / (passo - ini_janela) as f64,
                regret_acumulado: regret,
            });
        }

        if detector.avaliar(&recompensas, passo) {
            if deteccao.is_none() {
                deteccao = Some(passo);
            }
            reinicios += 1;
            q = [0.0; 5];
            contagem = [0; 5];
        }
    }

    let metade = config.passos / 2;
    let soma_primeira: usize = recompensas[..metade].iter().map(|&r| r as usize).sum();
    let mut bracos = [EstatBraco {
        puxadas: 0,
        recompensas: 0,
        estimativa: 0.0,
        puxadas_desde_reinicio: 0,
    }; 5];
    for i in 0..k {
        bracos[i] = EstatBraco {
            puxadas: puxadas[i],
            recompensas: recompensas_braco[i],
            estimativa: q[i],
            puxadas_desde_reinicio: contagem[i],
        };
    }
    let mut preferido = 0;
    for i in 1..k {
        if q[i] > q[preferido] {
            preferido = i;
        }
    }

    Ok(Resultado {
        config: *config,
        recompensa_total: total,
        media: total as f64 / config.passos as f64,
        regret,
        oraculo_esperado: oraculo,
        bracos,
        curva,
        deteccao,
        reinicios,
        braco_preferido: preferido,
        media_primeira_metade: soma_primeira as f64 / metade as f64,
        media_segunda_metade: (total - soma_primeira) as f64
            / (config.passos - metade) as f64,
    })
}

/// Formata com vírgula decimal (pt-BR), `casas` casas.
pub fn fmt(v: f64, casas: usize) -> String {
    format!("{:.*}", casas, v).replace('.', ",")
}

/// Relatório de texto do treino, usado pela CLI (`demo` e `simular`).
pub fn relatorio(r: &Resultado) -> String {
    let c = &r.config;
    let mut s = String::new();
    s.push_str(&format!(
        "Treino: {} passos · epsilon {} · seed {} · deriva {}\n",
        c.passos,
        fmt(c.epsilon, 2),
        c.seed,
        match c.deriva {
            Some(d) => format!("após o passo {}", d),
            None => "nenhuma".to_string(),
        }
    ));
    s.push_str(
        "Halteres (p antes → p depois da deriva): 5 kg 0,15→0,15 · 10 kg 0,35→0,85 · \
         15 kg 0,50→0,50 · 20 kg 0,80→0,25 · 25 kg 0,40→0,40\n",
    );
    s.push_str(&format!(
        "Recompensa total: {} de {} · média {}\n",
        r.recompensa_total,
        c.passos,
        fmt(r.media, 3)
    ));
    s.push_str(&format!(
        "Média 1ª metade {} · 2ª metade {}\n",
        fmt(r.media_primeira_metade, 3),
        fmt(r.media_segunda_metade, 3)
    ));
    s.push_str(&format!(
        "Regret (arrependimento) esperado: {} · oráculo esperado: {}\n",
        fmt(r.regret, 2),
        fmt(r.oraculo_esperado, 2)
    ));
    for (i, b) in r.bracos.iter().enumerate() {
        s.push_str(&format!(
            "  haltere {}: {} puxadas · {} recompensas · estimativa Q {}\n",
            BRACOS[i].nome,
            b.puxadas,
            b.recompensas,
            fmt(b.estimativa, 3)
        ));
    }
    s.push_str(&format!(
        "Haltere preferido ao fim: {} (Q {})\n",
        BRACOS[r.braco_preferido].nome,
        fmt(r.bracos[r.braco_preferido].estimativa, 3)
    ));
    match (c.deriva, r.deteccao) {
        (Some(d), Some(det)) => s.push_str(&format!(
            "Deriva no passo {} · detectada no passo {} ({} passos depois) · reinícios: {}\n",
            d + 1,
            det,
            det - (d + 1),
            r.reinicios
        )),
        (Some(d), None) => s.push_str(&format!(
            "Deriva no passo {} · detector não confirmou a mudança\n",
            d + 1
        )),
        (None, Some(det)) => s.push_str(&format!(
            "Sem deriva no treino · detector disparou no passo {} (falso alarme) · reinícios: {}\n",
            det, r.reinicios
        )),
        (None, None) => {
            s.push_str("Sem deriva no treino · detector quieto (nenhum falso alarme)\n")
        }
    }
    s.push_str(
        "Aprendizado de brinquedo: simulação local determinística com probabilidades \
         declaradas — sem IA real e sem dados ao vivo.\n",
    );
    s
}
