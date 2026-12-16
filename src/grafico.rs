//! Gráfico SVG gerado pelo próprio código: séries normalizadas da bacia
//! fictícia com faixa de incerteza do rio. Determinístico byte a byte.

use crate::core::{painel, Params};

pub fn grafico_svg() -> String {
    let p = painel(&Params::default()).expect("demo válida");
    let (l, a, mx, my) = (820.0, 460.0, 64.0, 60.0);
    let (gw, gh) = (l - mx - 30.0, a - my - 70.0);
    let n = p.meses.len() as f64;
    let x = |i: usize| mx + gw * i as f64 / (n - 1.0);
    let norm = |valores: &[f64]| -> Vec<f64> {
        let (min, max) = valores.iter().fold((f64::MAX, f64::MIN),
            |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        valores.iter().map(|v| if max > min { (v - min) / (max - min) } else { 0.5 })
            .collect()
    };
    let y = |v: f64| my + gh * (1.0 - v);
    let rio: Vec<f64> = p.meses.iter().map(|m| m.rio_m).collect();
    let chuva: Vec<f64> = p.meses.iter().map(|m| m.chuva_mm).collect();
    let esp: Vec<f64> = p.meses.iter().map(|m| m.especies).collect();
    let (rio_n, chuva_n, esp_n) = (norm(&rio), norm(&chuva), norm(&esp));
    let linha = |serie: &[f64], cor: &str, largura: f64| -> String {
        let pontos: Vec<String> = serie.iter().enumerate()
            .map(|(i, v)| format!("{:.1},{:.1}", x(i), y(*v))).collect();
        format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>",
                pontos.join(" "), cor, largura)
    };
    // faixa de incerteza do rio (normalizada junto com a série)
    let (rmin, rmax) = rio.iter().fold((f64::MAX, f64::MIN),
        |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let escala = if rmax > rmin { 1.0 / (rmax - rmin) } else { 0.0 };
    let mut faixa: Vec<String> = p.meses.iter().enumerate()
        .map(|(i, m)| format!("{:.1},{:.1}", x(i), y(rio_n[i] + m.rio_incerteza_m * escala)))
        .collect();
    faixa.extend(p.meses.iter().enumerate().rev()
        .map(|(i, m)| format!("{:.1},{:.1}", x(i), y(rio_n[i] - m.rio_incerteza_m * escala))));

    let mut s = String::new();
    s += &format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\" \
                   viewBox=\"0 0 {l} {a}\" font-family=\"Georgia,serif\">\n");
    s += &format!("<rect width=\"{l}\" height=\"{a}\" fill=\"#eef2e4\"/>\n");
    s += &format!("<text x=\"{mx}\" y=\"34\" font-size=\"21\" fill=\"#274434\">\
                   ARA 967 · Ecossistemas em Dados — bacia fictícia</text>\n");
    s += &format!("<text x=\"{mx}\" y=\"52\" font-size=\"12\" fill=\"#6b5a3e\">\
                   séries normalizadas · faixa = incerteza do rio · simulação rotulada · \
                   seed {}</text>\n", p.params.seed);
    for g in 0..=4 {
        let gy = my + gh * g as f64 / 4.0;
        s += &format!("<line x1=\"{mx}\" y1=\"{gy:.1}\" x2=\"{:.1}\" y2=\"{gy:.1}\" \
                       stroke=\"#cfd8bd\"/>\n", mx + gw);
    }
    s += &format!("<polygon points=\"{}\" fill=\"#3d7ea6\" opacity=\"0.18\"/>\n",
                  faixa.join(" "));
    s += &linha(&chuva_n, "#7fa8c9", 2.0);
    s += "\n";
    s += &linha(&rio_n, "#2c5f7c", 3.0);
    s += "\n";
    s += &linha(&esp_n, "#52704a", 2.5);
    s += "\n";
    for (i, m) in p.meses.iter().enumerate() {
        if i % 3 == 0 {
            s += &format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" \
                           text-anchor=\"middle\" fill=\"#4a3d28\">{}</text>\n",
                          x(i), my + gh + 18.0, m.rotulo);
        }
    }
    let ultimo = p.meses.last().unwrap();
    s += &format!("<text x=\"{mx}\" y=\"{:.1}\" font-size=\"13\" fill=\"#2c5f7c\">\
                   — rio (m) ± incerteza</text>\n", a - 34.0);
    s += &format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"13\" fill=\"#7fa8c9\">\
                   — chuva (mm)</text>\n", mx + 230.0, a - 34.0);
    s += &format!("<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"13\" fill=\"#52704a\">\
                   — espécies observadas</text>\n", mx + 390.0, a - 34.0);
    s += &format!("<text x=\"{mx}\" y=\"{:.1}\" font-size=\"12\" fill=\"#274434\">\
                   último mês {}: rio {:.2} m · espécies {:.0} · cobertura {:.1}% · \
                   saúde de brinquedo {:.1}/100</text>\n",
                  a - 12.0, ultimo.rotulo, ultimo.rio_m, ultimo.especies,
                  ultimo.cobertura_pct, p.saude_brinquedo);
    s += "</svg>\n";
    s
}
