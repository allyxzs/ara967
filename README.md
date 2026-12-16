<p align="center">
  <img src="assets/demo.gif" width="820" alt="Diorama de bacia hidrográfica em caixa de vidro: morros, rio serpenteando e árvores surgindo conforme a cobertura simulada">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Caixa de vidro com morros, rio e árvores em miniatura">
</p>

<h1 align="center">ARA 967 — Ecossistemas em Dados</h1>

<p align="center"><em>Florestas, rios e espécies em tempo real — dentro da caixa de vidro.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Vitrine de madeira com o diorama da bacia e etiquetas de espécime com os indicadores">
</p>

> **Simulação rotulada:** a bacia é **fictícia** e os indicadores são
> gerados por **fórmulas de brinquedo** com seed fixa. Nenhum sensor,
> satélite ou dado real é lido. Tendências, alertas e o índice de saúde
> servem para aprender o método de um painel ambiental — com a
> **incerteza explícita** ao lado de cada número do rio.

O **Ecossistemas em Dados** simula 24 meses de uma bacia: chuva com
estação do ano, nível do rio respondendo à chuva com inércia, espécies
observadas acompanhando cobertura florestal e rio, cobertura caindo à
taxa que você escolher e temperatura com aquecimento configurável.
Sobre a série ele calcula **tendências anuais sem viés de estação**
(média dos últimos 12 meses contra os primeiros 12), **alertas**
(rio baixo/alto, queda de espécies, cobertura abaixo de 70%,
aquecimento) e um **índice de saúde de brinquedo** 0–100, rotulado
como inventado.

Mexa nos parâmetros e veja o ecossistema responder: pouca chuva gera
alertas de seca; perda de cobertura derruba espécies e saúde.

## Exemplo conferido (demo determinística)

`./bin/ara967 demo` — seed 967, 24 meses (resumo; a saída completa traz
a série mensal):

```text
ARA 967 — Ecossistemas em Dados (diorama de bacia em caixa de vidro)
SIMULAÇÃO ROTULADA: bacia e indicadores fictícios, gerados por fórmulas de brinquedo. Não é monitoramento real; tendências e alertas servem para aprender o método, com incerteza explícita.

params: seed=967 meses=24 chuva_base_mm=140 perda_cobertura_pct_ano=1.2 aquecimento_c_ano=0.25 data_referencia=2026-12-16
ultimo_mes: dez/2026 chuva_mm=86.8 rio_m=1.70±0.13 especies=49 cobertura_pct=75.7 temp_c=24.0
tendencia_rio_m_ano: -0.111
tendencia_especies_ano: -1.17
tendencia_temp_c_ano: 0.433
saude_brinquedo: 79.6

alertas (1):
  - nenhum alerta na simulação — bacia fictícia estável
```

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Séries normalizadas de rio, chuva e espécies da bacia fictícia, com faixa de incerteza do rio">
</p>

O gráfico é gerado pelo próprio código
(`./bin/ara967 grafico assets/grafico.svg`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) e biblioteca padrão — **zero crates externas**, sem rede.

```sh
./bin/ara967 demo                              # bacia fictícia da demo
./bin/ara967 painel exemplo/indicadores.json   # seus parâmetros (JSON)
./bin/ara967 painel --chuva-base-mm 60 --perda-cobertura-pct-ano 4
./bin/ara967 grafico assets/grafico.svg        # séries em SVG
./bin/ara967 serve                             # diorama web em 127.0.0.1:9670
./bin/ara967 --version
```

Ou pelos atalhos: `make demo`, `make serve`, `make test`, `make check`.

## A interface: diorama em caixa de vidro

A página é uma vitrine de museu: caixa de madeira, vidro com reflexo,
morros, rio que **engrossa conforme o nível simulado**, árvores que
**somem conforme a cobertura cai**, sol que cresce com a temperatura e
nuvens conforme a chuva. Ao lado, etiquetas de espécime com os
indicadores e o gráfico das séries.

## API JSON local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara967", "nome": "Ecossistemas em Dados", "porta": 9670, "simulacao_rotulada": true, ...}` |
| `GET /api/demo` | painel completo da demo (série, tendências, alertas) |
| `POST /api/painel` | idem, com `{"seed", "meses", "chuva_base_mm", "perda_cobertura_pct_ano", "aquecimento_c_ano"}` |

## Testes

```sh
make test    # 8 testes de integração: núcleo, alertas, gráfico, API
make check   # testes + gráfico byte a byte + demo + exemplo
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:9670`, nada sai da
máquina, sem telemetria e sem CDN.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
