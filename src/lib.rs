//! ARA 967 — Ecossistemas em Dados.
//!
//! Painel SIMULADO e ROTULADO de uma bacia hidrográfica fictícia:
//! chuva, nível do rio, espécies observadas, cobertura florestal e
//! temperatura gerados por fórmulas de brinquedo com seed fixa.
//! Nenhum dado real de sensor ou satélite é lido.

pub mod core;
pub mod grafico;
pub mod web;

pub const VERSAO: &str = "1.0.0";
pub const PORTA_PADRAO: u16 = 9670;
pub const AVISO: &str = "SIMULAÇÃO ROTULADA: bacia e indicadores fictícios, \
gerados por fórmulas de brinquedo. Não é monitoramento real; tendências e \
alertas servem para aprender o método, com incerteza explícita.";
