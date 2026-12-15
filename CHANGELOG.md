# Changelog — ARA 911 · Aprendizado Contínuo

## 1.0.0 — 2026-12-15

- Primeira versão: bandit multi-braço epsilon-greedy 100% local em
  português, em Rust (só stdlib, sem crates externas).
- Aprendizado de brinquedo, rotulado no README e na interface:
  simulação determinística com probabilidades declaradas, sem IA real
  e sem dados ao vivo.
- Cinco halteres com probabilidades antes/depois da deriva (o melhor
  troca de 20 kg para 10 kg), RNG próprio xorshift64* com seed fixa,
  aquecimento puxando cada braço uma vez e estimativas Q por média
  incremental.
- Curva de recompensa (média acumulada e média da janela de 100
  passos), regret esperado contra o oráculo que conhece o melhor
  braço e médias por metade do treino.
- Detector de deriva por janelas (50 contra 50 passos, queda > 0,25 a
  partir de patamar ≥ 0,55, confirmação em duas avaliações seguidas);
  ao confirmar, zera as estimativas para o agente reaprender.
- CLI: `demo` determinística (configuração de `exemplo/config.txt`
  embutida), `simular` (`--passos`, `--epsilon`, `--seed`, `--deriva`,
  `--sem-deriva`, `--arquivo`, `--json`), `bracos`, `grafico`,
  `serve`, `--version`, `--help`.
- Academia antiga no navegador em `127.0.0.1:9110`: escada de treino
  de madeira com degraus numerados a giz, atleta que sobe conforme a
  média da janela, halteres de ferro com as puxadas e quadro-negro de
  treino com controles e curva de recompensa desenhada.
- API JSON local: `/api/health`, `/api/demo`,
  `/api/simular?passos=&epsilon=&seed=&deriva=` (200/400/404/405).
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a
  byte no CI; `demo.gif`/`print.png` (820×460) gerados com PIL a partir
  da saída real da demo (`tools/make_assets.py`).
