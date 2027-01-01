//! Ponte entre a correlação de Kendall (Rust) e a página do navegador.
//!
//! **Esta pasta não faz nenhuma conta.** O tau-b e as contagens de pares vêm
//! de `statistics::kendall_tau_details` (`src/statistics/kendall.rs`), o
//! Pearson de `statistics::correlation`, a leitura da tabela de
//! `DataTable::from_text` e o gráfico de `scatter_plot_svg` (os dois da
//! regressão, `src/statistics/regression/`). A ponte só leva os textos até
//! essas funções e devolve as respostas para a página.
//!
//! O navegador roda WebAssembly, mas só sabe trocar **números** com ele. Para
//! passar textos (a tabela, os nomes das colunas) e receber resultados, a
//! página e esta ponte combinam um caminho simples, sem pacotes externos:
//!
//! 1. a página pede um espaço na memória ([`reservar`]) e escreve nele os
//!    bytes dos textos;
//! 2. a página chama [`colunas`] ou [`calcular`], dizendo onde está cada
//!    texto;
//! 3. a função escreve a resposta em formato JSON num espaço de saída e
//!    devolve o tamanho; a página lê esse espaço ([`saida`]).

// O módulo `statistics` entra inteiro, mas a ponte usa só uma parte dele;
// sem esta linha, o compilador avisaria de cada função que ficou sem uso.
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

use statistics::regression::{DataTable, PlotLabels, scatter_plot_svg};
use statistics::{correlation, kendall_tau_details};
use std::fmt::Write;
use std::sync::Mutex;

static ENTRADA: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static SAIDA: Mutex<String> = Mutex::new(String::new());

/// O conselho que acompanha todo erro de leitura da tabela.
const DICA: &str = "Corrija os dados ou escolha outro exemplo.";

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

/// O tau-b, as contagens de pares, o Pearson e o gráfico de duas colunas.
#[unsafe(no_mangle)]
pub extern "C" fn calcular(
    t_inicio: usize,
    t_tamanho: usize,
    x_inicio: usize,
    x_tamanho: usize,
    y_inicio: usize,
    y_tamanho: usize,
) -> usize {
    let tabela = texto(t_inicio, t_tamanho);
    let x = texto(x_inicio, x_tamanho);
    let y = texto(y_inicio, y_tamanho);
    guardar(calcular_json(&tabela, &x, &y))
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

/// Todos os valores da coluna são iguais?
fn constante(valores: &[f64]) -> bool {
    valores.iter().all(|&v| v == valores[0])
}

fn valor_curto(v: f64) -> String {
    // −0 aparece como 0, para a mensagem não confundir.
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v}")
}

/// A resposta de [`calcular`], em JSON. Antes de chamar a biblioteca, confere
/// os dois casos em que ela responderia `None` com uma tabela já lida (menos
/// de 2 linhas e coluna constante), para a página explicar o motivo.
pub fn calcular_json(texto: &str, nome_x: &str, nome_y: &str) -> String {
    let tabela = match DataTable::from_text(texto) {
        Ok(tabela) => tabela,
        Err(erro) => return erro_json(&erro.to_string()),
    };
    let (Some(x), Some(y)) = (tabela.column(nome_x), tabela.column(nome_y)) else {
        return erro_json("Coluna não encontrada.");
    };
    if x.len() < 2 {
        return erro_json(
            "Com uma linha só não há nenhum par para comparar: são necessárias pelo menos 2 linhas.",
        );
    }
    let (cx, cy) = (constante(x), constante(y));
    if cx || cy {
        let mensagem = match (cx, cy) {
            (true, true) if nome_x == nome_y => format!(
                "Todos os valores de \"{nome_x}\" são iguais (todos {}).",
                valor_curto(x[0])
            ),
            (true, true) => format!(
                "Todos os valores de \"{nome_x}\" são iguais (todos {}), e os de \"{nome_y}\" também (todos {}).",
                valor_curto(x[0]),
                valor_curto(y[0])
            ),
            (true, false) => format!(
                "Todos os valores de \"{nome_x}\" são iguais (todos {}).",
                valor_curto(x[0])
            ),
            _ => format!(
                "Todos os valores de \"{nome_y}\" são iguais (todos {}).",
                valor_curto(y[0])
            ),
        };
        return format!(
            "{{\"ok\":false,\"erro\":{},\"dica\":{}}}",
            string(&mensagem),
            string(
                "Numa coluna constante, todos os pares empatam: não há ordem para comparar, e a \
                 conta do tau-b fica 0 ÷ 0. Por isso a função responde None (sem resposta)."
            )
        );
    }
    let Some(k) = kendall_tau_details(x, y) else {
        return erro_json("Não foi possível calcular.");
    };
    let pearson = correlation(x, y);
    let titulo = format!("{nome_y} × {nome_x}");
    let rotulos = PlotLabels {
        title: &titulo,
        x_label: nome_x,
        y_label: nome_y,
    };
    let grafico = scatter_plot_svg(x, y, None, &rotulos);
    let mut json = String::new();
    write!(
        json,
        "{{\"ok\":true,\"x\":{},\"y\":{},\"n\":{},\"tau\":{},\"pearson\":{},\"pares\":{},\
         \"c\":{},\"d\":{},\"ex\":{},\"ey\":{},\"e2\":{},\"grafico\":{}}}",
        string(nome_x),
        string(nome_y),
        k.n,
        numero(k.tau_b),
        pearson.map(numero).unwrap_or_else(|| "null".to_string()),
        k.pairs,
        k.concordant,
        k.discordant,
        k.tied_x,
        k.tied_y,
        k.tied_both,
        string(&grafico)
    )
    .unwrap();
    json
}

fn erro_json(mensagem: &str) -> String {
    format!(
        "{{\"ok\":false,\"erro\":{},\"dica\":{}}}",
        string(mensagem),
        string(DICA)
    )
}

/// Um número em JSON (que não tem infinito nem NaN: esses viram `null`).
fn numero(v: f64) -> String {
    if v.is_finite() {
        format!("{v:e}")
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
    fn test_anscombe_iv_traz_as_contagens() {
        let tabela = "x,y\n8,6.58\n8,5.76\n8,7.71\n8,8.84\n8,8.47\n8,7.04\n8,5.25\n19,12.50\n8,5.56\n8,7.91\n8,6.89";
        let json = calcular_json(tabela, "x", "y");
        for trecho in [
            "\"ok\":true",
            "\"n\":11",
            "\"pares\":55",
            "\"c\":10",
            "\"d\":0",
            "\"ex\":45",
            "\"ey\":0",
            "\"e2\":0",
        ] {
            assert!(json.contains(trecho), "faltou {trecho} em {json}");
        }
    }

    #[test]
    fn test_dados_proprios_com_ponto_e_virgula_e_virgula_decimal() {
        // O formato de planilha em português: ";" separa, "," é a vírgula decimal.
        let json = calcular_json(
            "horas;nota\n1,5;4,0\n2,5;6,5\n4,0;6,0\n5,5;9,0",
            "horas",
            "nota",
        );
        assert!(json.contains("\"ok\":true"), "{json}");
        assert!(
            json.contains("\"c\":5") && json.contains("\"d\":1"),
            "{json}"
        );
    }

    #[test]
    fn test_coluna_constante_explica_o_motivo() {
        let json = calcular_json("a,b\n0,0\n0,0\n-0,0", "a", "b");
        assert!(json.starts_with("{\"ok\":false"), "{json}");
        assert!(
            json.contains("todos 0), e os de \\\"b\\\" também (todos 0)"),
            "{json}"
        );
    }

    #[test]
    fn test_uma_linha_so() {
        let json = calcular_json("x,y\n1,2", "x", "y");
        assert!(
            json.contains("são necessárias pelo menos 2 linhas"),
            "{json}"
        );
    }

    #[test]
    fn test_erro_de_leitura_traz_a_dica() {
        let json = calcular_json("x,y\n1,2\n2,quatro", "x", "y");
        assert!(json.contains("quatro") && json.contains(DICA), "{json}");
    }
}
