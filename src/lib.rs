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
}

impl<'s> Iterator for Scanner<'s> {
    type Item = Token<'s>;

    fn next(&mut self) -> Option<Self::Item> {
        self.collapse_span();

        'out: loop {
            match self.next_char() {
                Some('(') => break Some(Token::new(TokenKind::LeftParen, self.span())),
                Some(')') => break Some(Token::new(TokenKind::RightParen, self.span())),
                Some('{') => break Some(Token::new(TokenKind::LeftBrace, self.span())),
                Some('}') => break Some(Token::new(TokenKind::RightBrace, self.span())),
                Some(',') => break Some(Token::new(TokenKind::Comma, self.span())),
                Some('.') => break Some(Token::new(TokenKind::Dot, self.span())),
                Some('-') => break Some(Token::new(TokenKind::Minus, self.span())),
                Some('+') => break Some(Token::new(TokenKind::Plus, self.span())),
                Some(';') => break Some(Token::new(TokenKind::Semicolon, self.span())),
                Some('*') => break Some(Token::new(TokenKind::Star, self.span())),

                Some('!') => {
                    break if self.next_char_if_eq('=') {
                        Some(Token::new(TokenKind::BangEqual, self.span()))
                    } else {
                        Some(Token::new(TokenKind::Bang, self.span()))
                    };
                }
                Some('=') => {
                    break if self.next_char_if_eq('=') {
                        Some(Token::new(TokenKind::EqualEqual, self.span()))
                    } else {
                        Some(Token::new(TokenKind::Equal, self.span()))
                    };
                }
                Some('<') => {
                    break if self.next_char_if_eq('=') {
                        Some(Token::new(TokenKind::LessEqual, self.span()))
                    } else {
                        Some(Token::new(TokenKind::Less, self.span()))
                    };
                }
                Some('>') => {
                    break if self.next_char_if_eq('=') {
                        Some(Token::new(TokenKind::GreaterEqual, self.span()))
                    } else {
                        Some(Token::new(TokenKind::Greater, self.span()))
                    };
                }

                Some('/') => {
                    if self.next_char_if_eq('/') {
                        while let Some(c) = self.next_char() {
                            if c == '\n' {
                                self.collapse_span();
                                break;
                            }
                        }
                    } else {
                        break Some(Token::new(TokenKind::Slash, self.span()));
                    }
                }

                Some('"') => {
                    let line = self.line;

                    loop {
                        match self.next_char() {
                            Some('"') => {
                                break 'out Some(Token::new(TokenKind::String, self.span()));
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
                        break 'out Some(Token::new(TokenKind::Number, self.span()));
                    }
                },

                Some(' ' | '\r' | '\t' | '\n') => self.collapse_span(),
                Some(c) => panic!("unexpected character '{c}' on line {}", self.line),

                None => {
                    break if self.is_done {
                        None
                    } else {
                        self.is_done = true;
                        Some(Token::new(TokenKind::EOF, self.span()))
                    };
                }
            }
        }
    }
}
