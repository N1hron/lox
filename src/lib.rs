#![allow(unused)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Single-character tokens
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals
    Identifier,
    String,
    Number,

    // Keywords
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    EOF,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'s> {
    kind: TokenKind,
    lexeme: &'s str,
}

impl<'s> Token<'s> {
    pub fn new(kind: TokenKind, lexeme: &'s str) -> Self {
        Self { kind, lexeme }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scanner<'s> {
    source: &'s str,
    window: (usize, usize),
    line: usize,
    is_done: bool,
}

impl<'s> Scanner<'s> {
    pub fn new(source: &'s str) -> Self {
        Self {
            source,
            window: (0, 0),
            line: 1,
            is_done: false,
        }
    }

    fn rest(&self) -> &'s str {
        &self.source[self.window.0..]
    }

    fn span(&self) -> &'s str {
        &self.source[self.window.0..self.window.1]
    }

    fn peek_char(&self) -> Option<char> {
        self.source[self.window.1..].chars().next()
    }

    fn next_char(&mut self) -> Option<char> {
        self.peek_char().inspect(|c| {
            self.window.1 += c.len_utf8();

            if *c == '\n' {
                self.line += 1
            }
        })
    }

    fn next_char_if(&mut self, f: impl FnOnce(&char) -> bool) -> bool {
        if self.peek_char().filter(f).is_some() {
            self.next_char();
            true
        } else {
            false
        }
    }

    fn next_char_if_eq(&mut self, c: char) -> bool {
        self.next_char_if(|v| *v == c)
    }

    fn next_char_if_digit(&mut self) -> bool {
        self.next_char_if(char::is_ascii_digit)
    }

    fn collapse_span(&mut self) {
        self.window.0 = self.window.1
    }

    fn token(&self, kind: TokenKind) -> Token<'s> {
        Token::new(kind, self.span())
    }

    fn some_token(&self, kind: TokenKind) -> Option<Token<'s>> {
        Some(self.token(kind))
    }
}

impl<'s> Iterator for Scanner<'s> {
    type Item = Token<'s>;

    fn next(&mut self) -> Option<Self::Item> {
        self.collapse_span();

        'out: loop {
            match self.next_char() {
                Some('(') => break self.some_token(TokenKind::LeftParen),
                Some(')') => break self.some_token(TokenKind::RightParen),
                Some('{') => break self.some_token(TokenKind::LeftBrace),
                Some('}') => break self.some_token(TokenKind::RightBrace),
                Some(',') => break self.some_token(TokenKind::Comma),
                Some('.') => break self.some_token(TokenKind::Dot),
                Some('-') => break self.some_token(TokenKind::Minus),
                Some('+') => break self.some_token(TokenKind::Plus),
                Some(';') => break self.some_token(TokenKind::Semicolon),
                Some('*') => break self.some_token(TokenKind::Star),

                Some('!') => {
                    break if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::BangEqual)
                    } else {
                        self.some_token(TokenKind::Bang)
                    };
                }
                Some('=') => {
                    break if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::EqualEqual)
                    } else {
                        self.some_token(TokenKind::Equal)
                    };
                }
                Some('<') => {
                    break if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::LessEqual)
                    } else {
                        self.some_token(TokenKind::Less)
                    };
                }
                Some('>') => {
                    break if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::GreaterEqual)
                    } else {
                        self.some_token(TokenKind::Greater)
                    };
                }

                Some('/') => {
                    if self.next_char_if_eq('/') {
                        loop {
                            if let Some('\n') | None = self.next_char() {
                                break self.collapse_span();
                            }
                        }
                    } else if self.next_char_if_eq('*') {
                        loop {
                            if let Some('*') | None = self.next_char()
                                && let Some('/') | None = self.next_char()
                            {
                                break self.collapse_span();
                            }
                        }
                    } else {
                        break self.some_token(TokenKind::Slash);
                    }
                }

                Some('"') => {
                    let line = self.line;

                    loop {
                        match self.next_char() {
                            Some('"') => {
                                break 'out self.some_token(TokenKind::String);
                            }
                            None => {
                                if line == self.line {
                                    panic!("unterminated string on line {line}")
                                } else {
                                    panic!("unterminated string on lines {line}-{}", self.line)
                                }
                            }
                            _ => continue,
                        }
                    }
                }

                Some('0'..='9') => loop {
                    if self.next_char_if_eq('.') {
                        while self.next_char_if_digit() {}
                    }
                    if !self.next_char_if_digit() {
                        break 'out self.some_token(TokenKind::Number);
                    }
                },

                Some('_' | 'a'..='z' | 'A'..='Z') => {
                    while self
                        .next_char_if(|c| matches!(c, '_' | 'a'..='z' | 'A'..='Z' | '0'..='9'))
                    {
                    }

                    break match self.span() {
                        "and" => self.some_token(TokenKind::And),
                        "class" => self.some_token(TokenKind::Class),
                        "else" => self.some_token(TokenKind::Else),
                        "false" => self.some_token(TokenKind::False),
                        "for" => self.some_token(TokenKind::For),
                        "fun" => self.some_token(TokenKind::Fun),
                        "if" => self.some_token(TokenKind::If),
                        "nil" => self.some_token(TokenKind::Nil),
                        "or" => self.some_token(TokenKind::Or),
                        "print" => self.some_token(TokenKind::Print),
                        "return" => self.some_token(TokenKind::Return),
                        "super" => self.some_token(TokenKind::Super),
                        "this" => self.some_token(TokenKind::This),
                        "true" => self.some_token(TokenKind::True),
                        "var" => self.some_token(TokenKind::Var),
                        "while" => self.some_token(TokenKind::While),

                        _ => self.some_token(TokenKind::Identifier),
                    };
                }

                Some(' ' | '\r' | '\t' | '\n') => self.collapse_span(),
                Some(c) => panic!("unexpected character '{c}' on line {}", self.line),

                None => {
                    break if self.is_done {
                        None
                    } else {
                        self.is_done = true;
                        self.some_token(TokenKind::EOF)
                    };
                }
            }
        }
    }
}
