//! Núcleo: série mensal fictícia da bacia, tendências, alertas, incerteza.

use crate::AVISO;

#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    pub seed: u64,
    pub meses: usize,
    pub chuva_base_mm: f64,
    pub perda_cobertura_pct_ano: f64,
    pub aquecimento_c_ano: f64,
}

impl Default for Params {
    fn default() -> Self {
        Params { seed: 967, meses: 24, chuva_base_mm: 140.0,
                 perda_cobertura_pct_ano: 1.2, aquecimento_c_ano: 0.25 }
    }
}

impl Params {
    pub fn validar(&self) -> Result<(), String> {
        if !(6..=60).contains(&self.meses) {
            return Err("meses precisa estar entre 6 e 60".into());
        }
        if !(20.0..=400.0).contains(&self.chuva_base_mm) {
            return Err("chuva_base_mm precisa estar entre 20 e 400".into());
        }
        if !(0.0..=10.0).contains(&self.perda_cobertura_pct_ano) {
            return Err("perda_cobertura_pct_ano precisa estar entre 0 e 10".into());
        }
        if !(-1.0..=2.0).contains(&self.aquecimento_c_ano) {
            return Err("aquecimento_c_ano precisa estar entre -1 e 2".into());
        }
        Ok(())
    }

    /// Lê números de um JSON simples (objeto plano), sem crates externas.
    pub fn de_json(texto: &str) -> Result<Params, String> {
        let mut p = Params::default();
        if let Some(v) = numero_json(texto, "seed") { p.seed = v as u64; }
        if let Some(v) = numero_json(texto, "meses") { p.meses = v as usize; }
        if let Some(v) = numero_json(texto, "chuva_base_mm") { p.chuva_base_mm = v; }
        if let Some(v) = numero_json(texto, "perda_cobertura_pct_ano") {
            p.perda_cobertura_pct_ano = v;
        }
        if let Some(v) = numero_json(texto, "aquecimento_c_ano") { p.aquecimento_c_ano = v; }
        p.validar()?;
        Ok(p)
    }
}

pub fn numero_json(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{}\"", chave);
    let inicio = texto.find(&padrao)? + padrao.len();
    let resto = texto[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

struct Lcg(u64);
impl Lcg {
    fn proximo(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / (1u64 << 31) as f64
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mes {
    pub indice: usize,
    pub rotulo: String,
    pub chuva_mm: f64,
    pub rio_m: f64,
    pub rio_incerteza_m: f64,
    pub especies: f64,
    pub cobertura_pct: f64,
    pub temp_c: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Painel {
    pub params: Params,
    pub meses: Vec<Mes>,
    pub tendencia_rio_m_ano: f64,
    pub tendencia_especies_ano: f64,
    pub tendencia_temp_c_ano: f64,
    pub alertas: Vec<String>,
    pub saude_brinquedo: f64, // 0..100, índice inventado e rotulado
}

const MESES_NOME: [&str; 12] = ["jan", "fev", "mar", "abr", "mai", "jun",
                               "jul", "ago", "set", "out", "nov", "dez"];

fn inclinacao_anual(valores: &[f64]) -> f64 {
    // tendência sem viés de estação: média dos últimos 12 meses contra
    // a dos primeiros 12, dividida pelos anos entre os centros.
    let n = valores.len();
    if n > 12 {
        let media = |fatia: &[f64]| fatia.iter().sum::<f64>() / fatia.len() as f64;
        let anos = (n - 12) as f64 / 12.0;
        return (media(&valores[n - 12..]) - media(&valores[..12])) / anos;
    }
    let nf = n as f64;
    let mx = (nf - 1.0) / 2.0;
    let my: f64 = valores.iter().sum::<f64>() / nf;
    let num: f64 = valores.iter().enumerate()
        .map(|(i, v)| (i as f64 - mx) * (v - my)).sum();
    let den: f64 = (0..n).map(|i| (i as f64 - mx).powi(2)).sum();
    if den == 0.0 { 0.0 } else { num / den * 12.0 }
}

pub fn painel(params: &Params) -> Result<Painel, String> {
    params.validar()?;
    let mut rng = Lcg(params.seed.wrapping_mul(2654435761) | 1);
    let mut meses = Vec::new();
    let mut rio = 2.4_f64;
    for i in 0..params.meses {
        let ano_frac = i as f64 / 12.0;
        let estacao = ((i % 12) as f64 / 12.0 * std::f64::consts::TAU).sin();
        let chuva = (params.chuva_base_mm * (1.0 + 0.55 * estacao)
            * (0.75 + 0.5 * rng.proximo())).max(2.0);
        // rio responde à chuva com inércia (brinquedo hidrológico)
        let alvo = 0.7 + chuva / 75.0;
        rio += (alvo - rio) * 0.45 + (rng.proximo() - 0.5) * 0.12;
        let cobertura = (78.0 - params.perda_cobertura_pct_ano * ano_frac).max(5.0);
        let especies = (46.0 + (cobertura - 70.0) * 0.55 + (rio - 2.2) * 2.0
            + (rng.proximo() - 0.5) * 3.0).max(3.0);
        let temp = 24.5 + 2.6 * estacao + params.aquecimento_c_ano * ano_frac
            + (rng.proximo() - 0.5) * 0.7;
        meses.push(Mes {
            indice: i,
            rotulo: format!("{}/{}", MESES_NOME[i % 12], 2025 + i / 12),
            chuva_mm: arred(chuva, 1),
            rio_m: arred(rio, 2),
            rio_incerteza_m: arred(0.12 + 0.05 * (1.0 - cobertura / 100.0), 2),
            especies: arred(especies, 0),
            cobertura_pct: arred(cobertura, 1),
            temp_c: arred(temp, 1),
        });
    }
    let serie = |f: fn(&Mes) -> f64| meses.iter().map(f).collect::<Vec<_>>();
    let t_rio = inclinacao_anual(&serie(|m| m.rio_m));
    let t_esp = inclinacao_anual(&serie(|m| m.especies));
    let t_temp = inclinacao_anual(&serie(|m| m.temp_c));

    let mut alertas = Vec::new();
    for m in &meses {
        if m.rio_m < 1.2 {
            alertas.push(format!("{}: rio baixo ({:.2} m ± {:.2}) — seca simulada",
                                 m.rotulo, m.rio_m, m.rio_incerteza_m));
        }
        if m.rio_m > 4.2 {
            alertas.push(format!("{}: rio alto ({:.2} m ± {:.2}) — cheia simulada",
                                 m.rotulo, m.rio_m, m.rio_incerteza_m));
        }
    }
    let (primeiro, ultimo) = (&meses[0], meses.last().unwrap());
    if ultimo.especies < primeiro.especies * 0.9 {
        alertas.push(format!("espécies observadas caíram de {:.0} para {:.0} no período (fictício)",
                             primeiro.especies, ultimo.especies));
    }
    if ultimo.cobertura_pct < 70.0 {
        alertas.push(format!("cobertura florestal simulada em {:.1}% — abaixo de 70%",
                             ultimo.cobertura_pct));
    }
    if t_temp > 0.3 {
        alertas.push(format!("tendência de temperatura +{:.2} °C/ano na simulação", t_temp));
    }
    if alertas.is_empty() {
        alertas.push("nenhum alerta na simulação — bacia fictícia estável".into());
    }
    let saude = (ultimo.cobertura_pct * 0.6 + (ultimo.especies / 55.0 * 100.0).min(100.0) * 0.4
        - alertas.len() as f64 * 1.5).clamp(0.0, 100.0);

    Ok(Painel { params: params.clone(), meses,
                tendencia_rio_m_ano: arred(t_rio, 3),
                tendencia_especies_ano: arred(t_esp, 2),
                tendencia_temp_c_ano: arred(t_temp, 3),
                alertas, saude_brinquedo: arred(saude, 1) })
}

pub fn arred(v: f64, casas: u32) -> f64 {
    let f = 10f64.powi(casas as i32);
    (v * f).round() / f
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

impl Painel {
    pub fn para_json(&self) -> String {
        let meses: Vec<String> = self.meses.iter().map(|m| format!(
            "{{\"indice\":{},\"rotulo\":\"{}\",\"chuva_mm\":{},\"rio_m\":{},\
             \"rio_incerteza_m\":{},\"especies\":{},\"cobertura_pct\":{},\"temp_c\":{}}}",
            m.indice, m.rotulo, m.chuva_mm, m.rio_m, m.rio_incerteza_m,
            m.especies, m.cobertura_pct, m.temp_c)).collect();
        let alertas: Vec<String> = self.alertas.iter()
            .map(|a| format!("\"{}\"", esc(a))).collect();
        format!(
            "{{\"agente\":\"ara967\",\"nome\":\"Ecossistemas em Dados\",\
             \"simulacao_rotulada\":true,\"aviso\":\"{}\",\
             \"params\":{{\"seed\":{},\"meses\":{},\"chuva_base_mm\":{},\
             \"perda_cobertura_pct_ano\":{},\"aquecimento_c_ano\":{}}},\
             \"meses\":[{}],\"tendencia_rio_m_ano\":{},\"tendencia_especies_ano\":{},\
             \"tendencia_temp_c_ano\":{},\"alertas\":[{}],\"saude_brinquedo\":{}}}",
            esc(AVISO), self.params.seed, self.params.meses, self.params.chuva_base_mm,
            self.params.perda_cobertura_pct_ano, self.params.aquecimento_c_ano,
            meses.join(","), self.tendencia_rio_m_ano, self.tendencia_especies_ano,
            self.tendencia_temp_c_ano, alertas.join(","), self.saude_brinquedo)
    }

    pub fn resumo_texto(&self) -> String {
        let p = &self.params;
        let ultimo = self.meses.last().unwrap();
        let mut s = format!(
            "ARA 967 — Ecossistemas em Dados (diorama de bacia em caixa de vidro)\n{AVISO}\n\n\
             params: seed={} meses={} chuva_base_mm={:.0} perda_cobertura_pct_ano={:.1} \
             aquecimento_c_ano={:.2} data_referencia=2026-12-16\n",
            p.seed, p.meses, p.chuva_base_mm, p.perda_cobertura_pct_ano, p.aquecimento_c_ano);
        s += &format!("ultimo_mes: {} chuva_mm={:.1} rio_m={:.2}±{:.2} especies={:.0} \
                       cobertura_pct={:.1} temp_c={:.1}\n",
                      ultimo.rotulo, ultimo.chuva_mm, ultimo.rio_m, ultimo.rio_incerteza_m,
                      ultimo.especies, ultimo.cobertura_pct, ultimo.temp_c);
        s += &format!("tendencia_rio_m_ano: {:.3}\ntendencia_especies_ano: {:.2}\n\
                       tendencia_temp_c_ano: {:.3}\nsaude_brinquedo: {:.1}\n",
                      self.tendencia_rio_m_ano, self.tendencia_especies_ano,
                      self.tendencia_temp_c_ano, self.saude_brinquedo);
        s += &format!("\nalertas ({}):\n", self.alertas.len());
        for a in &self.alertas {
            s += &format!("  - {a}\n");
        }
        s += "\nsérie mensal fictícia (mês chuva_mm rio_m especies cobertura_% temp_c):\n";
        for m in &self.meses {
            s += &format!("  {} {:6.1} {:5.2} {:4.0} {:5.1} {:5.1}\n",
                          m.rotulo, m.chuva_mm, m.rio_m, m.especies,
                          m.cobertura_pct, m.temp_c);
        }
        s
    }
}
