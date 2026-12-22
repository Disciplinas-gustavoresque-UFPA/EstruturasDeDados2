// Testes de `table.rs`.

use super::{DataTable, TableError};

fn ler(texto: &str) -> DataTable {
    DataTable::from_text(texto).expect("deveria ler")
}

fn erro(texto: &str) -> TableError {
    DataTable::from_text(texto).expect_err("deveria dar erro")
}

#[test]
fn test_reads_comma_separated_text() {
    let t = ler("nota,horas\n7.5,10\n8,12\n6.25,8\n");
    assert_eq!(t.column_names(), vec!["nota", "horas"]);
    assert_eq!(t.n_rows(), 3);
    assert_eq!(t.n_columns(), 2);
    assert_eq!(t.column("nota"), Some(&[7.5, 8.0, 6.25][..]));
    assert_eq!(t.column("horas"), Some(&[10.0, 12.0, 8.0][..]));
    assert_eq!(t.column("idade"), None);
}

#[test]
fn test_reads_semicolon_with_decimal_comma() {
    // O formato das planilhas em português: ";" separa e "," é a vírgula decimal.
    let t = ler("peso;altura\n70,5;1,75\n82;1,80\n");
    assert_eq!(t.column("peso"), Some(&[70.5, 82.0][..]));
    assert_eq!(t.column("altura"), Some(&[1.75, 1.80][..]));
}

#[test]
fn test_reads_tab_separated_text_copied_from_a_spreadsheet() {
    let t = ler("x\ty\n1\t2,5\n3\t4.5\n");
    assert_eq!(t.column("y"), Some(&[2.5, 4.5][..]));
}

#[test]
fn test_ignores_spaces_quotes_windows_line_ends_and_blank_lines() {
    let t = ler("\n \"x\" , \"y\" \r\n 1 , 2 \r\n\r\n 3 , -4e2 \r\n\n");
    assert_eq!(t.column_names(), vec!["x", "y"]);
    assert_eq!(t.column("y"), Some(&[2.0, -400.0][..]));
}

#[test]
fn test_rejects_empty_text() {
    assert_eq!(erro(""), TableError::EmptyText);
    assert_eq!(erro(" \n\n  \n"), TableError::EmptyText);
}

#[test]
fn test_rejects_header_without_rows() {
    assert_eq!(erro("x,y\n"), TableError::NoDataRows);
}

#[test]
fn test_rejects_first_line_made_of_numbers() {
    assert_eq!(erro("1,2\n3,4\n"), TableError::HeaderLooksNumeric);
}

#[test]
fn test_rejects_empty_and_duplicate_names() {
    assert_eq!(erro("x,,z\n1,2,3\n"), TableError::EmptyName { column: 2 });
    assert_eq!(
        erro("x,y,x\n1,2,3\n"),
        TableError::DuplicateName {
            name: "x".to_string()
        }
    );
}

#[test]
fn test_rejects_rows_with_wrong_number_of_values() {
    assert_eq!(
        erro("x,y\n1,2\n3\n"),
        TableError::WrongNumberOfValues {
            line: 3,
            expected: 2,
            found: 1
        }
    );
    assert_eq!(
        erro("x,y\n1,2,3\n"),
        TableError::WrongNumberOfValues {
            line: 2,
            expected: 2,
            found: 3
        }
    );
}

#[test]
fn test_rejects_missing_values() {
    assert_eq!(
        erro("x,y\n1,2\n3, \n"),
        TableError::MissingValue {
            line: 3,
            column: "y".to_string()
        }
    );
}

#[test]
fn test_rejects_text_that_is_not_a_number() {
    assert_eq!(
        erro("x,y\n1,dois\n"),
        TableError::NotANumber {
            line: 2,
            column: "y".to_string(),
            text: "dois".to_string()
        }
    );
    // Com "," como separador, "1,5" vira dois valores; com ".", "1.5.2" não é número.
    assert_eq!(
        erro("x;y\n1.5.2;3\n"),
        TableError::NotANumber {
            line: 2,
            column: "x".to_string(),
            text: "1.5.2".to_string()
        }
    );
}

#[test]
fn test_rejects_nan_and_infinity_written_in_the_text() {
    assert_eq!(
        erro("x,y\n1,NaN\n"),
        TableError::NotFinite {
            line: 2,
            column: "y".to_string()
        }
    );
    assert_eq!(
        erro("x,y\n1,2\ninf,3\n"),
        TableError::NotFinite {
            line: 3,
            column: "x".to_string()
        }
    );
}

#[test]
fn test_reads_one_column_and_many_columns() {
    assert_eq!(ler("y\n1\n2\n").n_columns(), 1);
    let cabecalho: Vec<String> = (0..100).map(|i| format!("v{i}")).collect();
    let linha: Vec<String> = (0..100).map(|i| i.to_string()).collect();
    let texto = format!(
        "{}\n{}\n{}\n",
        cabecalho.join(","),
        linha.join(","),
        linha.join(",")
    );
    let t = ler(&texto);
    assert_eq!(t.n_columns(), 100);
    assert_eq!(t.column("v99"), Some(&[99.0, 99.0][..]));
}

#[test]
fn test_add_column_by_code() {
    let mut t = DataTable::new();
    assert_eq!(t.add_column("x", vec![1.0, 2.0, 3.0]), Ok(()));
    assert_eq!(t.add_column("y", vec![2.0, 4.0, 7.0]), Ok(()));
    assert_eq!(t.column_names(), vec!["x", "y"]);
    assert_eq!(t.n_rows(), 3);
}

#[test]
fn test_add_column_rejects_problems() {
    let mut t = DataTable::new();
    t.add_column("x", vec![1.0, 2.0, 3.0]).unwrap();
    assert_eq!(
        t.add_column("y", vec![1.0, 2.0]),
        Err(TableError::DifferentLength {
            name: "y".to_string(),
            expected: 3,
            found: 2
        })
    );
    assert_eq!(
        t.add_column("x", vec![4.0, 5.0, 6.0]),
        Err(TableError::DuplicateName {
            name: "x".to_string()
        })
    );
    assert_eq!(
        t.add_column("  ", vec![4.0, 5.0, 6.0]),
        Err(TableError::EmptyName { column: 2 })
    );
    assert_eq!(
        t.add_column("z", vec![4.0, f64::NAN, 6.0]),
        Err(TableError::NotFinite {
            line: 2,
            column: "z".to_string()
        })
    );
    // Nada disso entrou na tabela.
    assert_eq!(t.n_columns(), 1);
}

#[test]
fn test_error_messages_point_to_the_place() {
    let msg = TableError::NotANumber {
        line: 7,
        column: "peso".to_string(),
        text: "abc".to_string(),
    }
    .to_string();
    assert!(
        msg.contains('7') && msg.contains("peso") && msg.contains("abc"),
        "{msg}"
    );
}

#[test]
fn test_quoted_name_may_contain_the_separator() {
    // Nome entre aspas com vírgula dentro, num texto separado por vírgula.
    let t = ler("\"nota, final\",horas\n7,10\n8,12\n");
    assert_eq!(t.column_names(), vec!["nota, final", "horas"]);
    assert_eq!(t.column("nota, final"), Some(&[7.0, 8.0][..]));
    // O mesmo com ponto e vírgula e com tabulação.
    let t = ler("\"nota; final\";horas\n7,5;10\n8;12\n");
    assert_eq!(t.column_names(), vec!["nota; final", "horas"]);
    let t = ler("\"nota\tfinal\"\thoras\n7\t10\n8\t12\n");
    assert_eq!(t.column_names(), vec!["nota\tfinal", "horas"]);
}

#[test]
fn test_separator_inside_quotes_does_not_choose_the_separator() {
    // O ";" está entre aspas: o separador da tabela continua sendo a vírgula
    // (e o ponto é o decimal).
    let t = ler("\"a;b\",c\n1.5,2\n3,4\n");
    assert_eq!(t.column_names(), vec!["a;b", "c"]);
    assert_eq!(t.column("a;b"), Some(&[1.5, 3.0][..]));
}

#[test]
fn test_doubled_quotes_become_one_quote() {
    let t = ler("\"altura \"\"m\"\"\",peso\n1.7,70\n1.8,80\n");
    assert_eq!(t.column_names(), vec!["altura \"m\"", "peso"]);
}

#[test]
fn test_quoted_values_are_read_as_numbers() {
    let t = ler("a,b\n\"7.5\",\"10\"\n8,12\n");
    assert_eq!(t.column("a"), Some(&[7.5, 8.0][..]));
    assert_eq!(t.column("b"), Some(&[10.0, 12.0][..]));
}

#[test]
fn test_quote_in_the_middle_of_a_name_is_just_a_character() {
    let t = ler("altura \"m\",peso\n1.7,70\n1.8,80\n");
    assert_eq!(t.column_names(), vec!["altura \"m\"", "peso"]);
}

#[test]
fn test_unclosed_quote_is_an_error_with_the_line() {
    assert_eq!(
        erro("\"nota,horas\n7,10\n8,12\n"),
        TableError::UnclosedQuote { line: 1 }
    );
    assert_eq!(
        erro("a,b\n1,\"2\n3,4\n"),
        TableError::UnclosedQuote { line: 2 }
    );
    let mensagem = erro("a,b\n1,\"2\n").to_string();
    assert!(mensagem.contains("Linha 2"), "{mensagem}");
}
