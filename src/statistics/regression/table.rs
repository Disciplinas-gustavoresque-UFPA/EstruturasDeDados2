//! A **tabela de dados**: o "data frame" da regressão.
//!
//! Rust não tem um "data frame" na biblioteca padrão, e os pacotes que têm
//! são externos (a turma não usa pacotes externos). Esta é uma versão
//! mínima, feita para a regressão: um conjunto de colunas numéricas, cada uma
//! com um nome, todas com o mesmo número de linhas.

use std::fmt;

/// Uma tabela de dados com colunas numéricas nomeadas.
///
/// ```text
///  nota  horas_estudo  faltas      ← nomes das colunas
///  7,5   10            2           ← linha 1
///  8,0   12            0           ← linha 2
///  6,3    8            5           ← linha 3
/// ```
///
/// # Como criar
///
/// - Lendo um texto no formato de planilha: [`DataTable::from_text`].
/// - Pelo código, coluna por coluna: [`DataTable::new`] e
///   [`DataTable::add_column`].
///
/// # O que a tabela garante
///
/// Uma tabela criada sem erro sempre tem: nomes não vazios e diferentes
/// entre si; todas as colunas com o mesmo número de linhas; e só números
/// finitos (nenhum valor vazio, `NaN` ou infinito).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataTable {
    names: Vec<String>,
    columns: Vec<Vec<f64>>,
}

/// Os problemas que impedem a tabela de ser montada.
#[derive(Debug, Clone, PartialEq)]
pub enum TableError {
    /// O texto está vazio (ou só tem espaços e linhas em branco).
    EmptyText,
    /// Só existe a linha dos nomes; não há linhas de valores.
    NoDataRows,
    /// A primeira linha só tem números: faltam os nomes das colunas.
    HeaderLooksNumeric,
    /// Uma coluna sem nome.
    EmptyName {
        /// A posição da coluna, contando a partir de 1.
        column: usize,
    },
    /// Duas colunas com o mesmo nome.
    DuplicateName {
        /// O nome repetido.
        name: String,
    },
    /// Uma linha com mais ou menos valores que o número de colunas.
    WrongNumberOfValues {
        /// O número da linha no texto (a linha dos nomes é a 1).
        line: usize,
        /// Quantos valores eram esperados (o número de colunas).
        expected: usize,
        /// Quantos valores a linha tem.
        found: usize,
    },
    /// Um valor vazio.
    MissingValue {
        /// O número da linha no texto.
        line: usize,
        /// O nome da coluna.
        column: String,
    },
    /// Um valor que não é número (por exemplo, "dois").
    NotANumber {
        /// O número da linha no texto.
        line: usize,
        /// O nome da coluna.
        column: String,
        /// O texto encontrado.
        text: String,
    },
    /// Um valor `NaN` ou infinito.
    NotFinite {
        /// O número da linha no texto; numa coluna passada por código
        /// ([`DataTable::add_column`]), a posição do valor, contando a partir de 1.
        line: usize,
        /// O nome da coluna.
        column: String,
    },
    /// Aspas abertas e nunca fechadas.
    UnclosedQuote {
        /// O número da linha no texto.
        line: usize,
    },
    /// Uma coluna passada por código com tamanho diferente das outras.
    DifferentLength {
        /// O nome da coluna.
        name: String,
        /// O número de linhas das outras colunas.
        expected: usize,
        /// O número de valores recebidos.
        found: usize,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::EmptyText => write!(f, "Nenhum dado foi informado: o texto está vazio."),
            TableError::NoDataRows => write!(
                f,
                "A tabela só tem a linha dos nomes; faltam as linhas com os valores."
            ),
            TableError::HeaderLooksNumeric => write!(
                f,
                "A primeira linha deve ter os nomes das colunas (por exemplo: peso,altura), \
                 mas só tem números."
            ),
            TableError::EmptyName { column } => write!(f, "A coluna {column} está sem nome."),
            TableError::DuplicateName { name } => write!(
                f,
                "Há duas colunas chamadas \"{name}\"; cada coluna precisa de um nome diferente."
            ),
            TableError::WrongNumberOfValues {
                line,
                expected,
                found,
            } => write!(
                f,
                "Linha {line}: esperava {expected} valores (um por coluna), mas encontrou {found}."
            ),
            TableError::MissingValue { line, column } => write!(
                f,
                "Linha {line}: falta o valor da coluna \"{column}\". Esta versão não aceita \
                 valores faltantes."
            ),
            TableError::NotANumber { line, column, text } => write!(
                f,
                "Linha {line}: o valor \"{text}\" da coluna \"{column}\" não é um número."
            ),
            TableError::NotFinite { line, column } => write!(
                f,
                "Linha {line}: a coluna \"{column}\" tem um valor infinito ou NaN \
                 (\"não é um número\")."
            ),
            TableError::UnclosedQuote { line } => write!(
                f,
                "Linha {line}: há aspas abertas e não fechadas. Feche as aspas ou tire-as."
            ),
            TableError::DifferentLength {
                name,
                expected,
                found,
            } => write!(
                f,
                "A coluna \"{name}\" tem {found} valores, mas as outras têm {expected}."
            ),
        }
    }
}

impl DataTable {
    /// Cria uma tabela vazia, para receber colunas com [`DataTable::add_column`].
    pub fn new() -> DataTable {
        DataTable::default()
    }

    /// Lê uma tabela escrita como texto, no formato de planilha (CSV).
    ///
    /// # O formato
    ///
    /// - A **primeira linha** tem os nomes das colunas; cada linha seguinte
    ///   tem um valor para cada coluna.
    /// - O **separador** é descoberto pela primeira linha:
    ///   - tabulação (o que se obtém ao copiar células de uma planilha);
    ///   - ponto e vírgula, com **vírgula decimal** (o padrão brasileiro:
    ///     `70,5;1,75`);
    ///   - vírgula, com **ponto decimal** (o padrão internacional:
    ///     `70.5,1.75`).
    ///
    ///   Com tabulação ou ponto e vírgula, tanto `1,75` quanto `1.75` são
    ///   aceitos.
    /// - Espaços em volta dos valores, aspas em volta dos nomes ou dos valores,
    ///   linhas em branco e o fim de linha do Windows (`\r\n`) são ignorados.
    /// - Um campo **entre aspas** pode ter o separador dentro: `"nota, final"`
    ///   é um nome só. Duas aspas seguidas dentro dele valem uma aspa. Um
    ///   campo entre aspas não pode ocupar mais de uma linha.
    /// - Números podem ter sinal e notação científica (`-4e2` = −400).
    ///
    /// # O que não é aceito (e vira erro, com o número da linha)
    ///
    /// Valores faltando, textos que não são números, `NaN` e infinito,
    /// linhas com número de valores diferente do número de colunas, nomes
    /// vazios ou repetidos, aspas abertas e uma primeira linha só com números. Também não há
    /// suporte a separador de milhar (`1.234,5`): escreva `1234,5`.
    ///
    /// # Complexidade
    ///
    /// - Tempo: O(tamanho do texto).
    /// - Espaço: O(linhas × colunas), para guardar os números.
    pub fn from_text(text: &str) -> Result<DataTable, TableError> {
        // Passo 1: separar as linhas, guardando o número de cada uma (contado
        // a partir de 1, como num editor de texto) e pulando as linhas em branco.
        let mut lines: Vec<(usize, &str)> = Vec::new();
        for (index, raw) in text.split('\n').enumerate() {
            let line = raw.trim_end_matches('\r');
            if !line.trim().is_empty() {
                lines.push((index + 1, line));
            }
        }
        if lines.is_empty() {
            return Err(TableError::EmptyText);
        }

        // Passo 2: a primeira linha dá o separador e os nomes.
        let header = lines[0].1;
        let separator = detect_separator(header);
        let decimal_comma = separator != ',';
        let names = split_fields(header, separator)
            .ok_or(TableError::UnclosedQuote { line: lines[0].0 })?;
        let mut all_numbers = true;
        for name in &names {
            if parse_number(name, decimal_comma).is_none() {
                all_numbers = false;
            }
        }
        if all_numbers {
            return Err(TableError::HeaderLooksNumeric);
        }
        for (position, name) in names.iter().enumerate() {
            if name.is_empty() {
                return Err(TableError::EmptyName {
                    column: position + 1,
                });
            }
            if names[..position].contains(name) {
                return Err(TableError::DuplicateName { name: name.clone() });
            }
        }
        if lines.len() == 1 {
            return Err(TableError::NoDataRows);
        }

        // Passo 3: as linhas de valores, conferindo cada valor.
        let mut columns: Vec<Vec<f64>> = vec![Vec::with_capacity(lines.len() - 1); names.len()];
        for &(line_number, line) in &lines[1..] {
            let fields = split_fields(line, separator)
                .ok_or(TableError::UnclosedQuote { line: line_number })?;
            if fields.len() != names.len() {
                return Err(TableError::WrongNumberOfValues {
                    line: line_number,
                    expected: names.len(),
                    found: fields.len(),
                });
            }
            for (position, field) in fields.iter().enumerate() {
                let column = &names[position];
                if field.is_empty() {
                    return Err(TableError::MissingValue {
                        line: line_number,
                        column: column.clone(),
                    });
                }
                let value =
                    parse_number(field, decimal_comma).ok_or_else(|| TableError::NotANumber {
                        line: line_number,
                        column: column.clone(),
                        text: field.clone(),
                    })?;
                if !value.is_finite() {
                    return Err(TableError::NotFinite {
                        line: line_number,
                        column: column.clone(),
                    });
                }
                columns[position].push(value);
            }
        }
        Ok(DataTable { names, columns })
    }

    /// Acrescenta uma coluna pelo código.
    ///
    /// A coluna só entra se: o nome não for vazio nem repetido; tiver o mesmo
    /// número de valores das colunas que já estão na tabela; e todos os
    /// valores forem finitos. Se algo falhar, a tabela fica como estava.
    pub fn add_column(&mut self, name: &str, values: Vec<f64>) -> Result<(), TableError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(TableError::EmptyName {
                column: self.names.len() + 1,
            });
        }
        if self.names.iter().any(|existing| existing == name) {
            return Err(TableError::DuplicateName {
                name: name.to_string(),
            });
        }
        if !self.columns.is_empty() && values.len() != self.n_rows() {
            return Err(TableError::DifferentLength {
                name: name.to_string(),
                expected: self.n_rows(),
                found: values.len(),
            });
        }
        if let Some(index) = values.iter().position(|value| !value.is_finite()) {
            return Err(TableError::NotFinite {
                line: index + 1,
                column: name.to_string(),
            });
        }
        self.names.push(name.to_string());
        self.columns.push(values);
        Ok(())
    }

    /// Os nomes das colunas, na ordem em que aparecem.
    pub fn column_names(&self) -> Vec<&str> {
        self.names.iter().map(|name| name.as_str()).collect()
    }

    /// Os valores da coluna com esse nome, ou `None` se ela não existir.
    pub fn column(&self, name: &str) -> Option<&[f64]> {
        let position = self.names.iter().position(|existing| existing == name)?;
        Some(&self.columns[position])
    }

    /// O número de linhas (de observações).
    pub fn n_rows(&self) -> usize {
        match self.columns.first() {
            Some(column) => column.len(),
            None => 0,
        }
    }

    /// O número de colunas (de variáveis).
    pub fn n_columns(&self) -> usize {
        self.names.len()
    }
}

/// Descobre o separador pela linha dos nomes: tabulação, ponto e vírgula ou
/// vírgula, nessa ordem de preferência. O que está **entre aspas** não conta:
/// em `"nota; final",horas`, o separador é a vírgula.
fn detect_separator(header: &str) -> char {
    let mut has_tab = false;
    let mut has_semicolon = false;
    let mut inside_quotes = false;
    for character in header.chars() {
        match character {
            '"' => inside_quotes = !inside_quotes,
            '\t' if !inside_quotes => has_tab = true,
            ';' if !inside_quotes => has_semicolon = true,
            _ => {}
        }
    }
    if has_tab {
        '\t'
    } else if has_semicolon {
        ';'
    } else {
        ','
    }
}

/// Separa uma linha nos seus campos, tirando os espaços das pontas.
///
/// Segue a regra comum das planilhas (RFC 4180):
///
/// - um campo que **começa** com aspas (depois de espaços) vai até as aspas que
///   o fecham, e o separador dentro dele **não separa**: `"nota, final"` é um
///   campo só;
/// - duas aspas seguidas dentro de um campo entre aspas viram uma aspa;
/// - aspas no meio de um campo sem aspas (`altura "m"`) são só um caractere.
///
/// Devolve `None` se as aspas de algum campo ficarem abertas.
fn split_fields(line: &str, separator: char) -> Option<Vec<String>> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false; // o campo atual começou com aspas
    let mut inside_quotes = false; // estamos entre as aspas
    let mut started = false; // já apareceu algo que não é espaço
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        if inside_quotes {
            if character == '"' {
                if characters.peek() == Some(&'"') {
                    field.push('"');
                    characters.next();
                } else {
                    inside_quotes = false;
                }
            } else {
                field.push(character);
            }
        } else if character == separator {
            fields.push(field.trim().to_string());
            field.clear();
            quoted = false;
            started = false;
        } else if character == '"' && !started {
            quoted = true;
            inside_quotes = true;
            started = true;
        } else {
            if !character.is_whitespace() {
                started = true;
            }
            // Depois de fechar as aspas só se esperam espaços; qualquer outra
            // coisa é mantida como texto.
            if !(quoted && character.is_whitespace()) {
                field.push(character);
            }
        }
    }
    if inside_quotes {
        return None;
    }
    fields.push(field.trim().to_string());
    Some(fields)
}

/// Lê um número escrito como texto. Com vírgula decimal, troca "," por ".".
/// Responde `None` se o texto não for um número (os textos "NaN" e "inf" são
/// números para o Rust; quem chama confere se o valor é finito).
fn parse_number(text: &str, decimal_comma: bool) -> Option<f64> {
    if decimal_comma {
        text.replace(',', ".").parse::<f64>().ok()
    } else {
        text.parse::<f64>().ok()
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
