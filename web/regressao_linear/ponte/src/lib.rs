//! Ponte entre a regressão linear simples (Rust) e a página do navegador.
//!
//! O navegador roda WebAssembly, mas só sabe trocar **números** com ele. Para
//! passar textos (a tabela, o nome da resposta) e receber resultados, a
//! página e esta ponte combinam um caminho simples, sem pacotes externos:
//!
//! 1. a página pede um espaço na memória ([`reservar`]) e escreve nele os
//!    bytes do texto;
//! 2. a página chama uma função ([`colunas`], [`analisar`] ou [`graficos`])
//!    dizendo onde está cada texto;
//! 3. a função escreve a resposta em formato JSON num espaço de saída e
//!    devolve o tamanho; a página lê esse espaço ([`saida`]).
//!
//! Todas as contas são feitas pela biblioteca (`src/statistics/regression`);
//! a página só mostra os resultados.

#![allow(dead_code, unused_imports)]

// Da busca e da ordenação, só os quatro arquivos que a estatística usa. As
// pastas inteiras não servem: outros arquivos delas usam pacotes externos
// (`serde`, `rand`), e a ponte não tem dependências. Os blocos `searching` e
// `sorting` reúnem os quatro com os nomes que a estatística espera
// (`crate::searching::min`, `crate::sorting::merge_sort`...).
#[path = "../../../../src/searching/min.rs"]
mod searching_min;
#[path = "../../../../src/searching/quickselect.rs"]
mod searching_quickselect;
#[path = "../../../../src/sorting/insertion_sort.rs"]
mod sorting_insertion_sort;
#[path = "../../../../src/sorting/merge_sort.rs"]
mod sorting_merge_sort;

mod searching {
    pub use super::searching_min::min;
    pub use super::searching_quickselect::quickselect;
}
mod sorting {
    pub use super::sorting_insertion_sort::insertion_sort;
    pub use super::sorting_merge_sort::merge_sort;
}
#[path = "../../../../src/statistics/mod.rs"]
mod statistics;

use statistics::regression::{
    Analysis, AnalysisWarning, Coefficient, DataTable, FittedModel, PlotLabels, RegressionError,
    regress_on_each, residual_plot_svg, scatter_plot_svg,
};
use std::fmt::Write;
use std::sync::Mutex;

static ENTRADA: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static SAIDA: Mutex<String> = Mutex::new(String::new());

/// O conselho que acompanha todo erro que impede a análise.
const DICA: &str = "Corrija os dados ou escolha outro conjunto de dados.";

/// Reserva `tamanho` bytes para a página escrever os textos de entrada.
#[unsafe(no_mangle)]
pub extern "C" fn reservar(tamanho: usize) -> *mut u8 {
    let mut entrada = ENTRADA.lock().unwrap();
    entrada.clear();
    entrada.resize(tamanho, 0);
    entrada.as_mut_ptr()
}

/// Onde está a última resposta (JSON).
#[unsafe(no_mangle)]
pub extern "C" fn saida() -> *const u8 {
    SAIDA.lock().unwrap().as_ptr()
}

/// Lê o texto que a página escreveu entre `inicio` e `inicio + tamanho`.
fn texto(inicio: usize, tamanho: usize) -> String {
    let entrada = ENTRADA.lock().unwrap();
    String::from_utf8_lossy(&entrada[inicio..inicio + tamanho]).into_owned()
}

fn guardar(json: String) -> usize {
    let tamanho = json.len();
    *SAIDA.lock().unwrap() = json;
    tamanho
}

/// Os nomes das colunas e o número de linhas da tabela, ou o erro de leitura.
#[unsafe(no_mangle)]
pub extern "C" fn colunas(t_inicio: usize, t_tamanho: usize) -> usize {
    guardar(colunas_json(&texto(t_inicio, t_tamanho)))
}

/// A análise completa (resposta contra cada coluna).
#[unsafe(no_mangle)]
pub extern "C" fn analisar(
    t_inicio: usize,
    t_tamanho: usize,
    r_inicio: usize,
    r_tamanho: usize,
    alfa: f64,
) -> usize {
    let tabela = texto(t_inicio, t_tamanho);
    let resposta = texto(r_inicio, r_tamanho);
    guardar(analisar_json(&tabela, &resposta, alfa))
}

/// Os gráficos (dispersão e resíduos) de uma variável explicativa.
#[unsafe(no_mangle)]
pub extern "C" fn graficos(
    t_inicio: usize,
    t_tamanho: usize,
    r_inicio: usize,
    r_tamanho: usize,
    e_inicio: usize,
    e_tamanho: usize,
    alfa: f64,
) -> usize {
    let tabela = texto(t_inicio, t_tamanho);
    let resposta = texto(r_inicio, r_tamanho);
    let explicativa = texto(e_inicio, e_tamanho);
    guardar(graficos_json(&tabela, &resposta, &explicativa, alfa))
}

pub fn colunas_json(texto: &str) -> String {
    match DataTable::from_text(texto) {
        Err(erro) => erro_json(&erro.to_string()),
        Ok(tabela) => {
            let mut json = String::from("{\"ok\":true,\"nomes\":[");
            for (i, nome) in tabela.column_names().iter().enumerate() {
                if i > 0 {
                    json.push(',');
                }
                json.push_str(&string(nome));
            }
            write!(json, "],\"linhas\":{}}}", tabela.n_rows()).unwrap();
            json
        }
    }
}

pub fn analisar_json(texto: &str, resposta: &str, alfa: f64) -> String {
    let tabela = match DataTable::from_text(texto) {
        Ok(tabela) => tabela,
        Err(erro) => return erro_json(&erro.to_string()),
    };
    match regress_on_each(&tabela, resposta, alfa) {
        Err(erro) => erro_json(&erro.to_string()),
        Ok(analise) => analise_json(&analise),
    }
}

pub fn graficos_json(texto: &str, resposta: &str, explicativa: &str, alfa: f64) -> String {
    let tabela = match DataTable::from_text(texto) {
        Ok(tabela) => tabela,
        Err(erro) => return erro_json(&erro.to_string()),
    };
    let (Some(x), Some(y)) = (tabela.column(explicativa), tabela.column(resposta)) else {
        return erro_json("Coluna não encontrada.");
    };
    let regressao = match statistics::regression::simple_linear_regression(x, y, alfa) {
        Ok(regressao) => regressao,
        Err(erro) => return erro_json(&mensagem_da_variavel(explicativa, &erro)),
    };
    let titulo = format!("{resposta} × {explicativa}");
    let rotulos = PlotLabels {
        title: &titulo,
        x_label: explicativa,
        y_label: resposta,
    };
    let dispersao = scatter_plot_svg(x, y, regressao.model.as_ref(), &rotulos);
    let mut json = format!("{{\"ok\":true,\"dispersao\":{}", string(&dispersao));
    match &regressao.model {
        Some(modelo) => {
            let titulo_residuos = format!("Resíduos: {resposta} × {explicativa}");
            let rotulos_residuos = PlotLabels {
                title: &titulo_residuos,
                x_label: explicativa,
                y_label: resposta,
            };
            let residuos = residual_plot_svg(x, y, modelo, &rotulos_residuos);
            write!(json, ",\"residuos\":{}}}", string(&residuos)).unwrap();
        }
        None => json.push_str(",\"residuos\":null}"),
    }
    json
}

/// A mensagem de uma explicativa que não pôde ser analisada, com o nome dela.
fn mensagem_da_variavel(nome: &str, erro: &RegressionError) -> String {
    match erro {
        RegressionError::ConstantX => format!(
            "Todos os valores de \"{nome}\" são iguais: sem variação, não existe inclinação \
             para estimar."
        ),
        outro => outro.to_string(),
    }
}

fn analise_json(a: &Analysis) -> String {
    let mut json = String::new();
    write!(
        json,
        "{{\"ok\":true,\"resposta\":{},\"n\":{},\"alfa\":{},\"avisos\":[",
        string(&a.response),
        a.n,
        numero(a.alpha)
    )
    .unwrap();
    for (i, aviso) in a.warnings.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let tipo = match aviso {
            AnalysisWarning::SmallSample { .. } => "amostra",
            AnalysisWarning::PerfectFit { .. } => "perfeito",
            AnalysisWarning::MultipleTests { .. } => "multiplos",
        };
        write!(
            json,
            "{{\"tipo\":\"{tipo}\",\"texto\":{}}}",
            string(&aviso.to_string())
        )
        .unwrap();
    }
    json.push_str("],\"resultados\":[");
    for (i, resultado) in a.results.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        write!(
            json,
            "{{\"explicativa\":{},",
            string(&resultado.explanatory)
        )
        .unwrap();
        match &resultado.outcome {
            Err(erro) => write!(
                json,
                "\"ok\":false,\"erro\":{}}}",
                string(&mensagem_da_variavel(&resultado.explanatory, erro))
            )
            .unwrap(),
            Ok(regressao) => {
                let t = &regressao.test;
                write!(
                    json,
                    "\"ok\":true,\"teste\":{{\"n\":{},\"r\":{},\"t\":{},\"gl\":{},\"p\":{},\
                     \"significativo\":{}}},\"modelo\":",
                    t.n,
                    numero(t.r),
                    numero(t.t),
                    t.degrees_of_freedom,
                    numero(t.p_value),
                    t.significant
                )
                .unwrap();
                match &regressao.model {
                    None => json.push_str("null}"),
                    Some(m) => {
                        json.push_str(&modelo_json(m));
                        json.push('}');
                    }
                }
            }
        }
    }
    json.push_str("]}");
    json
}

fn modelo_json(m: &FittedModel) -> String {
    format!(
        "{{\"b0\":{},\"b1\":{},\"r2\":{},\"s\":{},\"nivel\":{},\"perfeito\":{}}}",
        coeficiente_json(&m.intercept),
        coeficiente_json(&m.slope),
        numero(m.r_squared),
        numero(m.residual_std_error),
        numero(m.confidence_level),
        m.perfect_fit
    )
}

fn coeficiente_json(c: &Coefficient) -> String {
    let opcional = |v: Option<f64>| v.map(numero).unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"est\":{},\"ep\":{},\"t\":{},\"p\":{},\"li\":{},\"ls\":{}}}",
        numero(c.estimate),
        numero(c.std_error),
        opcional(c.t),
        opcional(c.p_value),
        numero(c.ci_lower),
        numero(c.ci_upper)
    )
}

fn erro_json(mensagem: &str) -> String {
    format!(
        "{{\"ok\":false,\"erro\":{},\"dica\":{}}}",
        string(mensagem),
        string(DICA)
    )
}

/// Um número em JSON. JSON não tem infinito: vira o texto "inf" ou "-inf".
fn numero(v: f64) -> String {
    if v.is_finite() {
        format!("{v:e}")
    } else if v > 0.0 {
        "\"inf\"".to_string()
    } else if v < 0.0 {
        "\"-inf\"".to_string()
    } else {
        "null".to_string()
    }
}

/// Um texto em JSON, entre aspas, com os caracteres especiais protegidos.
fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_texto_com_aspas_e_quebras_vira_json_valido() {
        assert_eq!(string("a\"b\\c\nd\te"), "\"a\\\"b\\\\c\\nd\\te\"");
    }

    #[test]
    fn test_infinito_vira_texto() {
        assert_eq!(numero(f64::INFINITY), "\"inf\"");
        assert_eq!(numero(1.5), "1.5e0");
    }

    #[test]
    fn test_erro_de_leitura_traz_a_dica() {
        let json = analisar_json("", "y", 0.05);
        assert!(json.starts_with("{\"ok\":false"));
        assert!(json.contains("Corrija os dados"));
    }

    #[test]
    fn test_analise_simples() {
        let json = analisar_json("x,y\n1,2\n2,4\n3,5\n4,7\n5,8\n", "y", 0.05);
        assert!(json.contains("\"explicativa\":\"x\""), "{json}");
        assert!(json.contains("\"significativo\":true"), "{json}");
    }
}
