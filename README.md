<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo do ARA 911 · Aprendizado Contínuo: escada de treino de madeira com degraus numerados a giz e atleta subindo com haltere">
</p>

# ARA 911 · Aprendizado Contínuo

> **Subir degrau a degrau — e reaprender quando o treino muda.**

![Demonstração do ARA 911 · Aprendizado Contínuo: o atleta sobe a escada de treino enquanto a curva de recompensa é riscada a giz no quadro-negro](assets/demo.gif)

`Rust (só stdlib)` · `100% local e privado` · `127.0.0.1:9110` · `sem crates externas` · `MIT`

Um agente que aprende com a experiência, numa **academia antiga**: escada de
treino de madeira com degraus numerados a giz, halteres de ferro no chão e
quadro-negro de treino com a curva de recompensa. Por baixo do objeto, um
**bandit multi-braço epsilon-greedy** de verdade — exploração ×
aproveitamento, **regret** contra o oráculo que conhece o melhor braço e
**detecção de deriva** quando o mundo muda no meio do treino. Tudo roda na
sua máquina: sem conta, nuvem, telemetria nem fonte externa.

> **Honestidade científica — aprendizado de brinquedo.** Isto é uma
> simulação local e determinística com probabilidades declaradas no
> código, feita para estudar como um agente aprende e reaprende. Não há
> IA real, modelo treinado nem dados ao vivo: os "halteres" pagam
> recompensa 0 ou 1 sorteada por um RNG próprio de seed fixa.

![Print da academia do ARA 911 com o atleta no degrau 8 e o quadro de treino da demonstração](assets/print.png)

![Gráfico SVG do quadro de treino: curva de recompensa a giz, marca da deriva no passo 501 e da detecção no passo 550](assets/grafico.svg)

## O treino

Cinco halteres, cada um com probabilidade declarada de pagar recompensa 1
a cada puxada. No meio do treino acontece a **deriva**: as probabilidades
trocam e o melhor haltere muda — sem avisar o agente.

| Haltere | p antes da deriva | p depois da deriva |
|---|---:|---:|
| 5 kg | 0,15 | 0,15 |
| 10 kg | 0,35 | **0,85** |
| 15 kg | 0,50 | 0,50 |
| 20 kg | **0,80** | 0,25 |
| 25 kg | 0,40 | 0,40 |

As regras do aprendizado, iguais na CLI, na API e na página:

| Peça | Como funciona |
|---|---|
| Aquecimento | os primeiros passos puxam cada haltere uma vez (e de novo após cada reinício) |
| Exploração | com probabilidade **epsilon**, puxa um haltere uniforme ao acaso |
| Aproveitamento | senão, puxa o haltere de maior estimativa **Q** (empate: menor índice) |
| Estimativa Q | média incremental das recompensas daquele haltere desde o último reinício |
| RNG | xorshift64\* próprio, seed fixa — mesma seed, mesmo treino, em qualquer máquina |
| Curva de recompensa | média acumulada e média da janela dos últimos 100 passos, amostradas em até 50 pontos |
| Regret (arrependimento) | soma passo a passo de p(melhor haltere) − p(haltere escolhido), com as probabilidades verdadeiras daquele passo |
| Oráculo | recompensa esperada de quem sempre puxa o melhor haltere do momento |
| Detector de deriva | a cada 10 passos, compara a média das últimas 50 recompensas com a das 50 anteriores; queda > 0,25 a partir de um patamar ≥ 0,55, confirmada em duas avaliações seguidas, sinaliza a mudança |
| Reaprendizado | ao confirmar a deriva, o detector zera Q e os contadores de estimativa (as puxadas totais ficam no relatório) e o agente recomeça a explorar; o detector entra em quarentena por 100 passos |

Medido nas seeds 1–100 do treino da demo: o detector pegou a deriva em
**98 de 100** treinos (entre os passos 520 e 560) e deu **1 falso alarme
em 100** treinos sem deriva. Não é garantia — é o comportamento observado
desta simulação de brinquedo.

## Demonstração (valores reais)

`./bin/ara911 demo` roda o treino fixo de `exemplo/config.txt` (embutido
no binário): 1000 passos, epsilon 0,10, seed 911, deriva após o passo 500.
Não depende de relógio, mtime nem git:

```text
ARA 911 · Aprendizado Contínuo — treino de demonstração
Treino: 1000 passos · epsilon 0,10 · seed 911 · deriva após o passo 500
Halteres (p antes → p depois da deriva): 5 kg 0,15→0,15 · 10 kg 0,35→0,85 · 15 kg 0,50→0,50 · 20 kg 0,80→0,25 · 25 kg 0,40→0,40
Recompensa total: 668 de 1000 · média 0,668
Média 1ª metade 0,612 · 2ª metade 0,724
Regret (arrependimento) esperado: 156,20 · oráculo esperado: 825,00
  haltere 5 kg: 26 puxadas · 2 recompensas · estimativa Q 0,077
  haltere 10 kg: 418 puxadas · 342 recompensas · estimativa Q 0,838
  haltere 15 kg: 261 puxadas · 137 recompensas · estimativa Q 0,333
  haltere 20 kg: 254 puxadas · 169 recompensas · estimativa Q 0,154
  haltere 25 kg: 41 puxadas · 18 recompensas · estimativa Q 0,308
Haltere preferido ao fim: 10 kg (Q 0,838)
Deriva no passo 501 · detectada no passo 550 (49 passos depois) · reinícios: 1
Aprendizado de brinquedo: simulação local determinística com probabilidades declaradas — sem IA real e sem dados ao vivo.
```

A história que a curva conta: a média da janela sobe até **0,81** por
volta do passo 420 (o agente achou o haltere de 20 kg), despenca para
**0,57** no passo 620 depois da deriva, o detector confirma a mudança no
passo **550**, as estimativas zeram e a janela volta a **0,80** no passo
820 — agora com o haltere de 10 kg, o novo melhor.

## Como rodar (CLI)

Precisa só do Rust (`cargo`). O lançador usa o binário de release se ele
existir; senão compila com o cargo do sistema. Nenhuma crate é baixada.

```sh
./bin/ara911 demo                 # treino de demonstração fixo
./bin/ara911 bracos               # halteres e probabilidades declaradas
./bin/ara911 simular --passos 1000 --epsilon 0,10 --seed 911 --deriva 500
./bin/ara911 simular --passos 2000 --epsilon 0,05 --seed 42 --sem-deriva
./bin/ara911 simular --arquivo exemplo/config.txt --json
./bin/ara911 grafico              # regenera assets/grafico.svg (byte a byte)
./bin/ara911 serve                # academia em http://127.0.0.1:9110/
./bin/ara911 --version            # ara911 1.0.0
./bin/ara911 --help
```

Opções de `simular` (ausentes = valores da demo): `--passos N` (10 a
1 000 000), `--epsilon E` (0 a 1, aceita vírgula), `--seed S`,
`--deriva PASSO` (as probabilidades trocam depois deste passo),
`--sem-deriva`, `--arquivo caminho` (configuração `chave=valor` como a
de `exemplo/config.txt`) e `--json` (resultado com a curva amostrada).

Dois extremos para experimentar — valores reais, seed 42, sem deriva:

- **epsilon 0** (nunca explora): trava no primeiro haltere que pagou no
  aquecimento — recompensa **155/1000**, regret **648,55**. Aprender sem
  explorar é decorar o primeiro acaso.
- **epsilon 0,10**: acha o haltere de 20 kg — recompensa **746/1000**,
  regret **68,90**, preferido 20 kg (Q 0,821).

## Interface web

```sh
./bin/ara911 serve        # http://127.0.0.1:9110/ (Ctrl+C para fechar)
```

A página é a academia: placa pintada na parede verde, **escada de treino
de madeira** com 10 degraus numerados a giz (o atleta sobe conforme a
média da janela do treino), **halteres de ferro** no chão com puxadas,
estimativa Q e probabilidades de cada braço, e o **quadro-negro de
treino** com os controles (passos, epsilon, seed, deriva), a curva de
recompensa desenhada a giz — média acumulada, média da janela, marca da
deriva e da detecção — e o placar do treino. HTML/CSS/JS inline, sem CDN
e sem fonte externa: funciona 100% offline.

## API JSON

Só em `127.0.0.1`, sem autenticação (é a sua máquina):

| Rota | O que devolve |
|---|---|
| `GET /` | a página da academia |
| `GET /api/health` | `{"ok":true,"agente":"ara911","nome":"Aprendizado Contínuo","porta":9110}` |
| `GET /api/demo` | o resultado da demonstração em JSON |
| `GET /api/simular?passos=&epsilon=&seed=&deriva=` | um treino com os parâmetros dados (ausentes = demo; `deriva=nenhuma` desliga) |

Exemplo (trecho de `GET /api/demo`):

```json
{"passos":1000,"epsilon":0.1000,"seed":911,"deriva":500,
 "recompensa_total":668,"media":0.6680,"media_primeira_metade":0.6120,
 "media_segunda_metade":0.7240,"regret":156.2000,"oraculo_esperado":825.0000,
 "deteccao":550,"reinicios":1,"braco_preferido":"10 kg",
 "bracos":[{"nome":"5 kg","p_antes":0.1500,"p_depois":0.1500,"puxadas":26,
            "recompensas":2,"estimativa":0.0769}, …],
 "curva":[{"passo":20,"media_acumulada":0.5500,"media_janela":0.5500,
           "regret_acumulado":…}, …],
 "aviso":"aprendizado de brinquedo: simulacao local deterministica, sem IA real"}
```

Parâmetros inválidos devolvem `400` com `{"erro":"…"}`; rota desconhecida,
`404`; método errado numa rota conhecida, `405`.

## Testes

```sh
cargo test        # ou: make test
make check        # testes + grafico.svg conferido byte a byte
make demo         # compila e roda a demonstração
make assets       # regenera print.png/demo.gif com PIL (tools/make_assets.py)
```

São 17 testes de integração cobrindo as âncoras da demo (668/1000, regret
156,20, detecção no passo 550), determinismo, leitura da configuração do
exemplo, o RNG xorshift64\*, validações, os extremos de epsilon (0 trava,
1 espalha, 0,10 vence), coerência regret × oráculo, a curva amostrada
(queda e recuperação), o detector por janelas (queda brusca, histórico
estável alto e baixo), JSON, API (200/400/404/405), página offline e o
gráfico SVG determinístico. O CI (`.github/workflows/ci.yml`, Ubuntu
24.04) roda os testes, a demo, uma simulação e confere o
`assets/grafico.svg` byte a byte.

## Privacidade

100% local e privado: o servidor escuta só em `127.0.0.1:9110`, não há
rede externa, conta, telemetria nem dependência de terceiros — só a
stdlib do Rust. A simulação é determinística e as probabilidades são
declaradas no código (`src/nucleo.rs`); nada do que você treina sai da
máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
