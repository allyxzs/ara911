//! Testes de integração do ARA 911 · Aprendizado Contínuo: âncoras da
//! demo, RNG, epsilon-greedy, regret, detector de deriva, API
//! (200/400/404/405), gráfico e página offline.

use ara911::exemplo::{config_demo, ler_config, resultado_demo, CONFIG_DEMO_TEXTO};
use ara911::grafico::{grafico_de, grafico_svg};
use ara911::json::resultado_json;
use ara911::nucleo::{relatorio, simular, Config, DetectorDeriva, Xorshift64, BRACOS};
use ara911::web::{pagina, rotear};

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

#[test]
fn demo_ancoras() {
    let r = resultado_demo();
    assert_eq!(r.config.passos, 1000);
    assert!(perto(r.config.epsilon, 0.10));
    assert_eq!(r.config.seed, 911);
    assert_eq!(r.config.deriva, Some(500));
    assert_eq!(r.recompensa_total, 668);
    assert!(perto(r.media, 0.668));
    assert!(perto(r.media_primeira_metade, 0.612));
    assert!(perto(r.media_segunda_metade, 0.724));
    assert!(perto(r.regret, 156.20), "regret {}", r.regret);
    assert!(perto(r.oraculo_esperado, 825.00));
    let puxadas: Vec<usize> = r.bracos.iter().map(|b| b.puxadas).collect();
    assert_eq!(puxadas, vec![26, 418, 261, 254, 41]);
    let recompensas: Vec<usize> = r.bracos.iter().map(|b| b.recompensas).collect();
    assert_eq!(recompensas, vec![2, 342, 137, 169, 18]);
    assert_eq!(r.braco_preferido, 1); // 10 kg, o melhor depois da deriva
    assert!(perto(r.bracos[1].estimativa, 0.838));
    assert_eq!(r.deteccao, Some(550));
    assert_eq!(r.reinicios, 1);
}

#[test]
fn demo_relatorio_contem_valores() {
    let texto = relatorio(&resultado_demo());
    assert!(texto.contains("Recompensa total: 668 de 1000 · média 0,668"));
    assert!(texto.contains("Regret (arrependimento) esperado: 156,20"));
    assert!(texto.contains("haltere 10 kg: 418 puxadas"));
    assert!(texto.contains("Deriva no passo 501 · detectada no passo 550 (49 passos depois)"));
    assert!(texto.contains("Aprendizado de brinquedo"));
}

#[test]
fn demo_deterministica() {
    assert_eq!(resultado_demo(), resultado_demo());
    let config = config_demo();
    assert_eq!(simular(&config).unwrap(), simular(&config).unwrap());
}

#[test]
fn config_do_exemplo() {
    let config = ler_config(CONFIG_DEMO_TEXTO).unwrap();
    assert_eq!(config, config_demo());
    // deriva desligada e epsilon com vírgula
    let c = ler_config("passos=200\nepsilon=0,25\nseed=7\nderiva=nenhuma\n").unwrap();
    assert_eq!(c.passos, 200);
    assert!(perto(c.epsilon, 0.25));
    assert_eq!(c.deriva, None);
    assert!(ler_config("passos=200\n").is_err());
    assert!(ler_config("passos=200\nepsilon=0.1\nseed=1\npeso=3\n").is_err());
    assert!(ler_config("linha sem igual").is_err());
}

#[test]
fn rng_xorshift_deterministico() {
    let mut a = Xorshift64::new(911);
    let mut b = Xorshift64::new(911);
    for _ in 0..1000 {
        let v = a.proximo_f64();
        assert_eq!(v, b.proximo_f64());
        assert!((0.0..1.0).contains(&v));
    }
    // seeds diferentes, sequências diferentes; seed 0 não trava em zero
    assert_ne!(
        Xorshift64::new(1).proximo_u64(),
        Xorshift64::new(2).proximo_u64()
    );
    let mut zero = Xorshift64::new(0);
    assert_ne!(zero.proximo_u64(), zero.proximo_u64());
    // média de muitos uniformes perto de 0,5
    let mut rng = Xorshift64::new(42);
    let media: f64 = (0..20_000).map(|_| rng.proximo_f64()).sum::<f64>() / 20_000.0;
    assert!((media - 0.5).abs() < 0.02, "média {}", media);
}

#[test]
fn probabilidades_e_oraculo() {
    let config = config_demo();
    assert_eq!(config.melhor_braco(1), 3); // 20 kg antes
    assert_eq!(config.melhor_braco(500), 3);
    assert_eq!(config.melhor_braco(501), 1); // 10 kg depois
    assert!(perto(config.probabilidade(3, 500), 0.80));
    assert!(perto(config.probabilidade(3, 501), 0.25));
    assert_eq!(BRACOS.len(), 5);
}

#[test]
fn validacoes_da_config() {
    let base = config_demo();
    assert!(simular(&Config { passos: 5, ..base }).is_err());
    assert!(simular(&Config { passos: 2_000_000, ..base }).is_err());
    assert!(simular(&Config { epsilon: -0.1, ..base }).is_err());
    assert!(simular(&Config { epsilon: 1.5, ..base }).is_err());
    assert!(simular(&Config { epsilon: f64::NAN, ..base }).is_err());
    assert!(simular(&Config { deriva: Some(0), ..base }).is_err());
    assert!(simular(&Config { deriva: Some(1000), ..base }).is_err());
    assert!(simular(&Config { deriva: None, ..base }).is_ok());
}

#[test]
fn epsilon_zero_so_aproveita_e_um_so_explora() {
    let base = Config { passos: 1000, epsilon: 0.0, seed: 42, deriva: None };
    let guloso = simular(&base).unwrap();
    // sem exploração, quase tudo vai para um único haltere
    let max_puxadas = guloso.bracos.iter().map(|b| b.puxadas).max().unwrap();
    assert!(max_puxadas > 900, "puxadas do preferido: {}", max_puxadas);

    let explorador = simular(&Config { epsilon: 1.0, ..base }).unwrap();
    // explorando sempre, as puxadas se espalham pelos cinco halteres
    for b in explorador.bracos {
        assert!(b.puxadas > 120 && b.puxadas < 300, "puxadas {}", b.puxadas);
    }
    // epsilon 0 trava no primeiro haltere que pagou no aquecimento
    // (Q = 1,0 e empate pelo menor índice): regret altíssimo.
    // Explorar sempre também paga caro. O meio-termo vence os dois.
    let equilibrado = simular(&Config { epsilon: 0.10, ..base }).unwrap();
    assert_eq!(equilibrado.braco_preferido, 3); // achou o de 20 kg
    assert!(equilibrado.regret + 100.0 < explorador.regret);
    assert!(equilibrado.regret + 100.0 < guloso.regret);
}

#[test]
fn regret_e_oraculo_coerentes() {
    let r = resultado_demo();
    // oráculo: 500 passos a 0,80 + 500 a 0,85
    assert!(perto(r.oraculo_esperado, 500.0 * 0.80 + 500.0 * 0.85));
    // regret positivo e menor que o oráculo; recompensa realizada perto
    // do esperado do agente (oráculo − regret), dentro do ruído
    assert!(r.regret > 0.0 && r.regret < r.oraculo_esperado);
    let esperado_agente = r.oraculo_esperado - r.regret;
    assert!((r.recompensa_total as f64 - esperado_agente).abs() < 40.0);
    // puxadas somam os passos; recompensas somam o total
    assert_eq!(r.bracos.iter().map(|b| b.puxadas).sum::<usize>(), 1000);
    assert_eq!(
        r.bracos.iter().map(|b| b.recompensas).sum::<usize>(),
        r.recompensa_total
    );
}

#[test]
fn curva_amostrada() {
    let r = resultado_demo();
    assert_eq!(r.curva.len(), 50);
    assert_eq!(r.curva.first().unwrap().passo, 20);
    let ultimo = r.curva.last().unwrap();
    assert_eq!(ultimo.passo, 1000);
    assert!(perto(ultimo.media_acumulada, r.media));
    assert!(perto(ultimo.regret_acumulado, r.regret));
    // regret acumulado nunca diminui
    for par in r.curva.windows(2) {
        assert!(par[1].regret_acumulado >= par[0].regret_acumulado);
    }
    // a janela cai após a deriva e se recupera depois da detecção
    let janela = |passo: usize| {
        r.curva.iter().find(|p| p.passo == passo).unwrap().media_janela
    };
    assert!(janela(420) > 0.75);
    assert!(janela(620) < janela(420) - 0.15);
    assert!(janela(820) > 0.75);
}

#[test]
fn detector_por_janelas() {
    // histórico sintético: 200 recompensas altas, depois queda brusca
    let mut historico = vec![1u8; 200];
    historico.extend(vec![0u8; 200]);
    let mut detector = DetectorDeriva::new();
    let mut deteccao = None;
    for passo in 1..=historico.len() {
        if detector.avaliar(&historico, passo) {
            deteccao = Some(passo);
            break;
        }
    }
    let passo = deteccao.expect("a queda brusca deve ser detectada");
    assert!(passo > 200 && passo <= 300, "detecção em {}", passo);

    // histórico estável e alto: nenhum disparo
    let estavel = vec![1u8; 400];
    let mut detector = DetectorDeriva::new();
    for passo in 1..=estavel.len() {
        assert!(!detector.avaliar(&estavel, passo));
    }
    // histórico estável e baixo: queda a partir de patamar baixo não alarma
    let baixo: Vec<u8> = (0..400).map(|i| (i % 4 == 0) as u8).collect();
    let mut detector = DetectorDeriva::new();
    for passo in 1..=baixo.len() {
        assert!(!detector.avaliar(&baixo, passo));
    }
}

#[test]
fn sem_deriva_detector_quieto_na_demo() {
    let config = Config { deriva: None, ..config_demo() };
    let r = simular(&config).unwrap();
    assert_eq!(r.deteccao, None);
    assert_eq!(r.reinicios, 0);
    // sem deriva, o preferido continua sendo o de 20 kg
    assert_eq!(r.braco_preferido, 3);
}

#[test]
fn json_do_resultado() {
    let json = resultado_json(&resultado_demo());
    assert!(json.contains("\"recompensa_total\":668"));
    assert!(json.contains("\"media\":0.6680"));
    assert!(json.contains("\"regret\":156.2000"));
    assert!(json.contains("\"deteccao\":550"));
    assert!(json.contains("\"braco_preferido\":\"10 kg\""));
    assert!(json.contains("\"curva\":[{\"passo\":20"));
    assert!(json.contains("aprendizado de brinquedo"));
}

#[test]
fn api_health_demo_simular() {
    let (status, tipo, corpo) = rotear("GET", "/api/health");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("application/json"));
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara911\""));
    assert!(corpo.contains("\"porta\":9110"));

    let (status, _, corpo) = rotear("GET", "/api/demo");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"recompensa_total\":668"));
    assert!(corpo.contains("\"deteccao\":550"));

    let (status, _, corpo) =
        rotear("GET", "/api/simular?passos=1000&epsilon=0.10&seed=911&deriva=500");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"recompensa_total\":668"));

    // epsilon com vírgula e deriva desligada
    let (status, _, corpo) =
        rotear("GET", "/api/simular?passos=500&epsilon=0,20&seed=7&deriva=nenhuma");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"deriva\":null"));
    assert!(corpo.contains("\"passos\":500"));

    // sem parâmetros: valores da demo
    let (status, _, corpo) = rotear("GET", "/api/simular");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"seed\":911"));
}

#[test]
fn api_erros() {
    assert_eq!(rotear("GET", "/api/simular?passos=abc").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/api/simular?passos=5").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/api/simular?epsilon=2").0, "400 Bad Request");
    assert_eq!(rotear("GET", "/api/simular?seed=-1").0, "400 Bad Request");
    assert_eq!(
        rotear("GET", "/api/simular?passos=100&deriva=500").0,
        "400 Bad Request"
    );
    assert_eq!(rotear("GET", "/nada").0, "404 Not Found");
    assert_eq!(rotear("POST", "/api/demo").0, "405 Method Not Allowed");
    assert_eq!(rotear("POST", "/").0, "405 Method Not Allowed");
}

#[test]
fn pagina_da_academia_offline() {
    let (status, tipo, corpo) = rotear("GET", "/");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("Academia"));
    assert!(corpo.contains("ARA 911"));
    assert!(corpo.contains("Quadro de treino"));
    assert!(corpo.contains("/api/simular"));
    assert!(corpo.contains("/api/demo"));
    assert!(corpo.contains("Aprendizado de brinquedo"));
    // nada de rede externa: sem CDN, sem fonte externa
    assert!(!corpo.contains("http://"), "página não pode apontar para fora");
    assert!(!corpo.contains("https://"));
    assert!(!corpo.contains("@import"));
    assert_eq!(pagina(), corpo);
}

#[test]
fn grafico_svg_deterministico() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert_eq!(svg, grafico_de(&resultado_demo()));
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("ARA 911 · Aprendizado Contínuo"));
    assert!(svg.contains("recompensa 668/1000"));
    assert!(svg.contains("deriva 501"));
    assert!(svg.contains("detectada 550"));
    assert!(svg.contains("polyline"));
    assert!(svg.trim_end().ends_with("</svg>"));
}
