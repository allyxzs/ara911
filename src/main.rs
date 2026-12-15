//! CLI do ARA 911 · Aprendizado Contínuo:
//! demo, simular, bracos, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara911::exemplo::{config_demo, ler_config, resultado_demo};
use ara911::grafico::grafico_svg;
use ara911::json::resultado_json;
use ara911::nucleo::{fmt, relatorio, simular, Config, BRACOS};
use ara911::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara911 1.0.0";

const AJUDA: &str = "\
ARA 911 · Aprendizado Contínuo — subir degrau a degrau, reaprender quando o treino muda
Bandit multi-braço epsilon-greedy 100% local: curva de recompensa, regret
contra o oráculo e detecção de deriva por janelas. Aprendizado de
brinquedo, rotulado: simulação determinística com probabilidades
declaradas — sem IA real e sem dados ao vivo.

Uso:
  ara911 demo                    treino de demonstração fixo (exemplo/config.txt)
  ara911 simular [opções]        roda um treino com os parâmetros dados
  ara911 bracos                  lista os halteres e suas probabilidades
  ara911 grafico [caminho]       gera o SVG do quadro de treino (padrão: assets/grafico.svg)
  ara911 serve [porta]           academia em http://127.0.0.1:9110/
  ara911 --version               versão
  ara911 --help                  esta ajuda

Opções de simular (ausentes = valores da demo):
  --passos N          número de passos (10 a 1000000)
  --epsilon E         probabilidade de explorar (0 a 1; aceita vírgula: 0,10)
  --seed S            seed do RNG xorshift64* próprio
  --deriva PASSO      as probabilidades trocam depois deste passo
  --sem-deriva        treino sem troca de probabilidades
  --arquivo caminho   lê passos/epsilon/seed/deriva de um arquivo chave=valor
  --json              imprime o resultado em JSON (com a curva amostrada)

Exemplos:
  ara911 simular --passos 1000 --epsilon 0,10 --seed 911 --deriva 500
  ara911 simular --passos 2000 --epsilon 0,05 --seed 42 --sem-deriva
  ara911 simular --arquivo exemplo/config.txt --json

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 911 · Aprendizado Contínuo — treino de demonstração");
            print!("{}", relatorio(&resultado_demo()));
            ExitCode::SUCCESS
        }
        "simular" => simular_cli(&args[1..]),
        "bracos" => {
            println!("Halteres do bandit (probabilidade de recompensa declarada):");
            for b in BRACOS {
                println!(
                    "  {}: p {} antes da deriva → {} depois",
                    b.nome,
                    fmt(b.p_antes, 2),
                    fmt(b.p_depois, 2)
                );
            }
            println!("Antes da deriva o melhor é o de 20 kg; depois, o de 10 kg.");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir a academia em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}

fn simular_cli(args: &[String]) -> ExitCode {
    let mut config: Config = config_demo();
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let valor = args.get(i + 1).cloned();
        let mut consome_valor = true;
        match flag {
            "--passos" => match valor.as_deref().and_then(|v| v.parse().ok()) {
                Some(n) => config.passos = n,
                None => return erro_opcao("--passos pede um número inteiro, ex.: --passos 1000"),
            },
            "--epsilon" => {
                match valor
                    .as_deref()
                    .and_then(|v| v.replace(',', ".").parse().ok())
                {
                    Some(e) => config.epsilon = e,
                    None => {
                        return erro_opcao("--epsilon pede um número, ex.: --epsilon 0,10")
                    }
                }
            }
            "--seed" => match valor.as_deref().and_then(|v| v.parse().ok()) {
                Some(s) => config.seed = s,
                None => return erro_opcao("--seed pede um inteiro, ex.: --seed 911"),
            },
            "--deriva" => match valor.as_deref().and_then(|v| v.parse().ok()) {
                Some(d) => config.deriva = Some(d),
                None => return erro_opcao("--deriva pede o passo da troca, ex.: --deriva 500"),
            },
            "--sem-deriva" => {
                config.deriva = None;
                consome_valor = false;
            }
            "--arquivo" => match valor {
                Some(caminho) => match std::fs::read_to_string(&caminho) {
                    Ok(texto) => match ler_config(&texto) {
                        Ok(c) => config = c,
                        Err(msg) => return erro_opcao(&msg),
                    },
                    Err(e) => {
                        return erro_opcao(&format!("não consegui ler {}: {}", caminho, e))
                    }
                },
                None => return erro_opcao("--arquivo pede o caminho do arquivo de configuração"),
            },
            "--json" => {
                json = true;
                consome_valor = false;
            }
            outro => {
                eprintln!("opção desconhecida: {}\n\n{}", outro, AJUDA);
                return ExitCode::from(2);
            }
        }
        i += if consome_valor { 2 } else { 1 };
    }
    match simular(&config) {
        Ok(r) => {
            if json {
                println!("{}", resultado_json(&r));
            } else {
                println!("ARA 911 · Aprendizado Contínuo — simulação");
                print!("{}", relatorio(&r));
            }
            ExitCode::SUCCESS
        }
        Err(msg) => erro_opcao(&format!("simulação recusada: {}", msg)),
    }
}

fn erro_opcao(msg: &str) -> ExitCode {
    eprintln!("{}", msg);
    ExitCode::from(2)
}
