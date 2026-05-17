#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    Let,
    Fn,
    If,
    Else,
    While,
    For,
    In,
    Match,
    Return,
    Struct,
    True,
    False,
    Mut,
    Break,
    Continue,

    // Literals
    Integer(i64),
    Float(f64),
    StringLit(String),

    // Identifier
    Ident(String),

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
    Not,
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,

    // Delimiters
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Semicolon,
    Colon,
    ColonColon,
    DotDot,
    DotDotEq,
    FatArrow,
    Arrow,
    Dot,

    // Special macros
    PrintlnMacro,
    VecMacro,
    FormatMacro,

    // EOF
    EOF,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn current(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.input.get(self.pos).copied();
        self.pos += 1;
        c
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.current() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(c) = self.current() {
            self.advance();
            if c == '\n' {
                break;
            }
        }
    }

    fn read_string(&mut self) -> Token {
        // consume opening "
        self.advance();
        let mut s = String::new();
        loop {
            match self.current() {
                None => break,
                Some('"') => {
                    self.advance();
                    break;
                }
                Some('\\') => {
                    self.advance();
                    match self.advance() {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('r') => s.push('\r'),
                        Some('\\') => s.push('\\'),
                        Some('"') => s.push('"'),
                        Some('0') => s.push('\0'),
                        Some(c) => {
                            s.push('\\');
                            s.push(c);
                        }
                        None => break,
                    }
                }
                Some(c) => {
                    s.push(c);
                    self.advance();
                }
            }
        }
        Token::StringLit(s)
    }

    fn read_number(&mut self) -> Token {
        let mut num = String::new();
        let mut is_float = false;
        while let Some(c) = self.current() {
            if c.is_ascii_digit() {
                num.push(c);
                self.advance();
            } else if c == '.' && self.peek().map_or(false, |p| p.is_ascii_digit()) {
                is_float = true;
                num.push(c);
                self.advance();
            } else if c == '_' {
                self.advance(); // allow _ in numbers
            } else {
                break;
            }
        }
        if is_float {
            Token::Float(num.parse().unwrap_or(0.0))
        } else {
            Token::Integer(num.parse().unwrap_or(0))
        }
    }

    fn read_ident(&mut self) -> Token {
        let mut ident = String::new();
        while let Some(c) = self.current() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(c);
                self.advance();
            } else {
                break;
            }
        }
        // Check for macro call: ident followed by !
        if self.current() == Some('!') {
            match ident.as_str() {
                "println" => {
                    self.advance(); // consume !
                    return Token::PrintlnMacro;
                }
                "vec" => {
                    self.advance();
                    return Token::VecMacro;
                }
                "format" => {
                    self.advance();
                    return Token::FormatMacro;
                }
                _ => {
                    // Unknown macro, just return as ident
                }
            }
        }
        match ident.as_str() {
            "let" => Token::Let,
            "fn" => Token::Fn,
            "if" => Token::If,
            "else" => Token::Else,
            "while" => Token::While,
            "for" => Token::For,
            "in" => Token::In,
            "match" => Token::Match,
            "return" => Token::Return,
            "struct" => Token::Struct,
            "true" => Token::True,
            "false" => Token::False,
            "mut" => Token::Mut,
            "break" => Token::Break,
            "continue" => Token::Continue,
            _ => Token::Ident(ident),
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace();
            match self.current() {
                None => {
                    tokens.push(Token::EOF);
                    break;
                }
                Some('/') if self.peek() == Some('/') => {
                    self.skip_line_comment();
                }
                Some('"') => tokens.push(self.read_string()),
                Some(c) if c.is_ascii_digit() => tokens.push(self.read_number()),
                Some(c) if c.is_alphabetic() || c == '_' => tokens.push(self.read_ident()),
                Some('+') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::PlusEq);
                    } else {
                        tokens.push(Token::Plus);
                    }
                }
                Some('-') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::MinusEq);
                    } else if self.current() == Some('>') {
                        self.advance();
                        tokens.push(Token::Arrow);
                    } else {
                        tokens.push(Token::Minus);
                    }
                }
                Some('*') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::StarEq);
                    } else {
                        tokens.push(Token::Star);
                    }
                }
                Some('/') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::SlashEq);
                    } else {
                        tokens.push(Token::Slash);
                    }
                }
                Some('%') => {
                    self.advance();
                    tokens.push(Token::Percent);
                }
                Some('=') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::EqEq);
                    } else if self.current() == Some('>') {
                        self.advance();
                        tokens.push(Token::FatArrow);
                    } else {
                        tokens.push(Token::Eq);
                    }
                }
                Some('!') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::NotEq);
                    } else {
                        tokens.push(Token::Not);
                    }
                }
                Some('<') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::LtEq);
                    } else {
                        tokens.push(Token::Lt);
                    }
                }
                Some('>') => {
                    self.advance();
                    if self.current() == Some('=') {
                        self.advance();
                        tokens.push(Token::GtEq);
                    } else {
                        tokens.push(Token::Gt);
                    }
                }
                Some('&') => {
                    self.advance();
                    if self.current() == Some('&') {
                        self.advance();
                        tokens.push(Token::And);
                    }
                    // single & not supported
                }
                Some('|') => {
                    self.advance();
                    if self.current() == Some('|') {
                        self.advance();
                        tokens.push(Token::Or);
                    }
                    // single | used for match patterns - skip for now
                }
                Some('(') => {
                    self.advance();
                    tokens.push(Token::LParen);
                }
                Some(')') => {
                    self.advance();
                    tokens.push(Token::RParen);
                }
                Some('{') => {
                    self.advance();
                    tokens.push(Token::LBrace);
                }
                Some('}') => {
                    self.advance();
                    tokens.push(Token::RBrace);
                }
                Some('[') => {
                    self.advance();
                    tokens.push(Token::LBracket);
                }
                Some(']') => {
                    self.advance();
                    tokens.push(Token::RBracket);
                }
                Some(',') => {
                    self.advance();
                    tokens.push(Token::Comma);
                }
                Some(';') => {
                    self.advance();
                    tokens.push(Token::Semicolon);
                }
                Some(':') => {
                    self.advance();
                    if self.current() == Some(':') {
                        self.advance();
                        tokens.push(Token::ColonColon);
                    } else {
                        tokens.push(Token::Colon);
                    }
                }
                Some('.') => {
                    self.advance();
                    if self.current() == Some('.') {
                        self.advance();
                        if self.current() == Some('=') {
                            self.advance();
                            tokens.push(Token::DotDotEq);
                        } else {
                            tokens.push(Token::DotDot);
                        }
                    } else {
                        tokens.push(Token::Dot);
                    }
                }
                Some(c) => {
                    // skip unknown chars
                    eprintln!("Warning: unknown character '{}'", c);
                    self.advance();
                }
            }
        }
        tokens
    }
}
