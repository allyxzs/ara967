use ara967::core::{painel, Params};
use ara967::grafico::grafico_svg;
use ara967::web::{tratar_requisicao, PAGINA_HTML};

#[test]
fn demo_deterministica_e_rotulada() {
    let a = painel(&Params::default()).unwrap();
    let b = painel(&Params::default()).unwrap();
    assert_eq!(a, b);
    assert!(a.para_json().contains("\"simulacao_rotulada\":true"));
    assert!(a.resumo_texto().contains("SIMULAÇÃO ROTULADA"));
}

#[test]
fn serie_tem_24_meses_e_faixas_sensatas() {
    let p = painel(&Params::default()).unwrap();
    assert_eq!(p.meses.len(), 24);
    for m in &p.meses {
        assert!(m.chuva_mm >= 2.0 && m.rio_m > 0.0 && m.rio_incerteza_m > 0.0);
        assert!((5.0..=100.0).contains(&m.cobertura_pct));
        assert!(m.especies >= 3.0);
    }
    assert_eq!(p.meses[0].rotulo, "jan/2025");
    assert_eq!(p.meses[23].rotulo, "dez/2026");
}

#[test]
fn cobertura_cai_com_perda_e_especies_acompanham() {
    let intacta = painel(&Params { perda_cobertura_pct_ano: 0.0, ..Default::default() })
        .unwrap();
    let devastada = painel(&Params { perda_cobertura_pct_ano: 6.0, ..Default::default() })
        .unwrap();
    assert!(devastada.meses.last().unwrap().cobertura_pct
        < intacta.meses.last().unwrap().cobertura_pct);
    assert!(devastada.saude_brinquedo < intacta.saude_brinquedo);
    assert!(devastada.alertas.iter().any(|a| a.contains("cobertura")));
}

#[test]
fn seca_gera_alerta_de_rio_baixo() {
    let seco = painel(&Params { chuva_base_mm: 25.0, ..Default::default() }).unwrap();
    assert!(seco.alertas.iter().any(|a| a.contains("rio baixo")),
            "alertas: {:?}", seco.alertas);
}

#[test]
fn aquecimento_aparece_na_tendencia() {
    let quente = painel(&Params { aquecimento_c_ano: 1.2, meses: 60,
                                   ..Default::default() }).unwrap();
    assert!(quente.tendencia_temp_c_ano > 0.5,
            "tendência {}", quente.tendencia_temp_c_ano);
}

#[test]
fn parametros_invalidos_e_json() {
    assert!(painel(&Params { meses: 3, ..Default::default() }).is_err());
    assert!(Params::de_json("{\"meses\": 999}").is_err());
    let p = Params::de_json("{\"seed\": 42, \"meses\": 12, \"chuva_base_mm\": 90}")
        .unwrap();
    assert_eq!((p.seed, p.meses), (42, 12));
    assert_eq!(p.chuva_base_mm, 90.0);
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("bacia fictícia"));
    assert!(grafico_svg().contains("incerteza"));
}

#[test]
fn api_health_demo_pagina_e_post() {
    let (status, _, corpo) = tratar_requisicao("GET /api/health HTTP/1.1\r\n\r\n");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true") && corpo.contains("\"porta\":9670"));
    let (_, _, corpo) = tratar_requisicao("GET /api/demo HTTP/1.1\r\n\r\n");
    assert!(corpo.contains("\"simulacao_rotulada\":true"));
    let (status, tipo, pagina) = tratar_requisicao("GET / HTTP/1.1\r\n\r\n");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(pagina.contains("caixa de vidro"));
    assert!(!PAGINA_HTML.contains("https://"));
    let (status, _, corpo) = tratar_requisicao(
        "POST /api/painel HTTP/1.1\r\n\r\n{\"chuva_base_mm\": 80}");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"chuva_base_mm\":80"));
    let (status, _, _) = tratar_requisicao(
        "POST /api/painel HTTP/1.1\r\n\r\n{\"meses\": 999}");
    assert_eq!(status, "400 Bad Request");
    let (status, _, _) = tratar_requisicao("GET /nada HTTP/1.1\r\n\r\n");
    assert_eq!(status, "404 Not Found");
}
