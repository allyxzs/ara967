//! CLI do ARA 967: demo, painel, grafico, serve.

use std::process::ExitCode;

use ara967::core::{painel, Params};
use ara967::grafico::grafico_svg;
use ara967::{web, PORTA_PADRAO, VERSAO};

fn ajuda() {
    println!("ARA 967 — Ecossistemas em Dados (diorama de bacia em caixa de vidro)");
    println!("Painel simulado e rotulado de indicadores fictícios. Sem rede.\n");
    println!("Uso: ara967 <comando>");
    println!("  demo                     bacia fictícia da demo (seed 967, 24 meses)");
    println!("  painel [arquivo.json]    painel com parâmetros do JSON e/ou flags");
    println!("      --seed N --meses N --chuva-base-mm N");
    println!("      --perda-cobertura-pct-ano N --aquecimento-c-ano N");
    println!("  grafico [arquivo.svg]    gráfico SVG das séries (padrão: stdout)");
    println!("  serve [--porta N]        diorama web em 127.0.0.1:{PORTA_PADRAO}");
    println!("  --version | --help");
}

fn numero(args: &[String], flag: &str) -> Result<Option<f64>, String> {
    match args.iter().position(|a| a == flag) {
        Some(i) => args.get(i + 1)
            .ok_or_else(|| format!("{flag} precisa de um valor"))?
            .parse::<f64>().map(Some)
            .map_err(|_| format!("valor inválido para {flag}")),
        None => Ok(None),
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("--help") | Some("-h") | Some("ajuda") => { ajuda(); Ok(()) }
        Some("--version") | Some("-V") => { println!("ara967 {VERSAO}"); Ok(()) }
        Some("demo") => {
            print!("{}", painel(&Params::default())?.resumo_texto());
            Ok(())
        }
        Some("painel") => {
            let mut params = match args.get(1).filter(|a| !a.starts_with("--")) {
                Some(arquivo) => {
                    let texto = std::fs::read_to_string(arquivo)
                        .map_err(|e| format!("não li {arquivo}: {e}"))?;
                    Params::de_json(&texto)?
                }
                None => Params::default(),
            };
            if let Some(v) = numero(args, "--seed")? { params.seed = v as u64; }
            if let Some(v) = numero(args, "--meses")? { params.meses = v as usize; }
            if let Some(v) = numero(args, "--chuva-base-mm")? { params.chuva_base_mm = v; }
            if let Some(v) = numero(args, "--perda-cobertura-pct-ano")? {
                params.perda_cobertura_pct_ano = v;
            }
            if let Some(v) = numero(args, "--aquecimento-c-ano")? {
                params.aquecimento_c_ano = v;
            }
            print!("{}", painel(&params)?.resumo_texto());
            Ok(())
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(arquivo) => std::fs::write(arquivo, svg)
                    .map_err(|e| format!("não escrevi {arquivo}: {e}")),
                None => { print!("{svg}"); Ok(()) }
            }
        }
        Some("serve") => {
            let porta = numero(args, "--porta")?
                .map(|v| v as u16).unwrap_or(PORTA_PADRAO);
            web::servir(porta).map_err(|e| e.to_string())
        }
        Some(outro) => Err(format!("comando desconhecido: {outro} (tente --help)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
    }
}
