use std::io::{self, Write};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Number,
    Plus,
    Minus,
    Mult,
    Div,
    LParen,
    RParen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub tipo: TokenType,
    pub valor: String,
}

impl Token {
    pub fn new(tipo: TokenType, valor: impl Into<String>) -> Self {
        Self {
            tipo,
            valor: valor.into(),
        }
    }
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: Vec<char>,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        Self {
            input,
            chars,
            pos: 0,
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while self.pos < self.chars.len() {
            let current = self.chars[self.pos];

            if current.is_whitespace() {
                self.pos += 1;
                continue;
            }

            if current.is_ascii_digit() {
                let mut sb = String::new();
                while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
                    sb.push(self.chars[self.pos]);
                    self.pos += 1;
                }
                tokens.push(Token::new(TokenType::Number, sb));
                continue;
            }

            let token = match current {
                '+' => Some(Token::new(TokenType::Plus, "+")),
                '-' => Some(Token::new(TokenType::Minus, "-")),
                '*' => Some(Token::new(TokenType::Mult, "*")),
                '/' => Some(Token::new(TokenType::Div, "/")),
                '(' => Some(Token::new(TokenType::LParen, "(")),
                ')' => Some(Token::new(TokenType::RParen, ")")),
                _ => None,
            };

            if let Some(t) = token {
                tokens.push(t);
            }
            self.pos += 1;
        }

        let _ = self.input;
        tokens
    }
}

fn precedencia(op: &str) -> i32 {
    match op {
        "+" | "-" => 1,
        "*" | "/" => 2,
        _ => 0,
    }
}

fn infix_to_prefix(infix: &str) -> String {
    let mut lexer = Lexer::new(infix);
    let tokens = lexer.tokenize();

    let mut operadores: Vec<String> = Vec::new();
    let mut saida: Vec<String> = Vec::new();

    // Percorre da direita para a esquerda para gerar notação prefixa
    for token in tokens.iter().rev() {
        match token.tipo {
            TokenType::Number => {
                saida.push(token.valor.clone());
            }
            TokenType::RParen => {
                operadores.push(token.valor.clone());
            }
            TokenType::LParen => {
                while let Some(topo) = operadores.pop() {
                    if topo == ")" {
                        break;
                    }
                    saida.push(topo);
                }
            }
            TokenType::Plus | TokenType::Minus | TokenType::Mult | TokenType::Div => {
                while let Some(topo) = operadores.last() {
                    if topo == ")" || precedencia(topo) <= precedencia(&token.valor) {
                        break;
                    }
                    saida.push(operadores.pop().unwrap());
                }
                operadores.push(token.valor.clone());
            }
        }
    }

    while let Some(op) = operadores.pop() {
        if op != "(" && op != ")" {
            saida.push(op);
        }
    }

    saida.reverse();
    saida.join(" ")
}

fn prefix_solver(prefix: &str) -> Result<i32, String> {
    let mut pilha: Vec<i32> = Vec::new();

    // Em notação prefixa, avaliamos da direita para a esquerda
    for token in prefix.split_whitespace().rev() {
        if token.chars().all(|c| c.is_ascii_digit()) {
            let num = token
                .parse::<i32>()
                .map_err(|e| format!("Número inválido '{token}': {e}"))?;
            pilha.push(num);
        } else {
            let o1 = pilha.pop().ok_or_else(|| format!("Falta operando para '{token}'"))?;
            let o2 = pilha.pop().ok_or_else(|| format!("Falta operando para '{token}'"))?;

            let res = match token {
                "+" => o1 + o2,
                "-" => o1 - o2,
                "*" => o1 * o2,
                "/" => {
                    if o2 == 0 {
                        return Err("Divisão por zero".to_string());
                    }
                    o1 / o2
                }
                _ => return Err(format!("Operador desconhecido: '{token}'")),
            };

            pilha.push(res);
        }
    }

    pilha
        .pop()
        .ok_or_else(|| "Expressão prefixa vazia ou inválida".to_string())
}

fn imprime(expressao_infixa: &str) {
    let expressao_prefixa = infix_to_prefix(expressao_infixa);
    match prefix_solver(&expressao_prefixa) {
        Ok(resultado) => {
            println!("Infixa: {expressao_infixa} | Prefixa: {expressao_prefixa} | Resultado: {resultado}");
        }
        Err(err) => {
            println!("Infixa: {expressao_infixa} | Prefixa: {expressao_prefixa} | Erro: {err}");
        }
    }
}

fn main() {
    loop {
        print!("Digite uma expressão infixa: ");
        io::stdout().flush().expect("Falha ao limpar o buffer de saída");

        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler a entrada");

        let expressao = entrada.trim();
        if expressao.eq_ignore_ascii_case("sair") {
            break;
        }

        imprime(expressao);
    }
   
}