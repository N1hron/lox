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
}

impl<'s> Scanner<'s> {
    pub fn new(source: &'s str) -> Self {
        Self {
            source,
            window: (0, 0),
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
        self.peek_char().inspect(|c| self.window.1 += c.len_utf8())
    }

    fn skip_char(&mut self, c: char) -> bool {
        if self.peek_char().filter(|v| *v == c).is_some() {
            self.next_char();
            true
        } else {
            false
        }
    }

    fn collapse_span(&mut self) {
        self.window.0 = self.window.1
    }
}

impl<'s> Iterator for Scanner<'s> {
    type Item = Token<'s>;

    fn next(&mut self) -> Option<Self::Item> {
        self.collapse_span();

        loop {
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
                    if self.skip_char('=') {
                        break Some(Token::new(TokenKind::BangEqual, self.span()));
                    } else {
                        break Some(Token::new(TokenKind::Bang, self.span()));
                    }
                }
                Some('=') => {
                    if self.skip_char('=') {
                        break Some(Token::new(TokenKind::EqualEqual, self.span()));
                    } else {
                        break Some(Token::new(TokenKind::Equal, self.span()));
                    }
                }
                Some('<') => {
                    if self.skip_char('=') {
                        break Some(Token::new(TokenKind::LessEqual, self.span()));
                    } else {
                        break Some(Token::new(TokenKind::Less, self.span()));
                    }
                }
                Some('>') => {
                    if self.skip_char('=') {
                        break Some(Token::new(TokenKind::GreaterEqual, self.span()));
                    } else {
                        break Some(Token::new(TokenKind::Greater, self.span()));
                    }
                }

                Some('/') => {
                    if self.skip_char('/') {
                        loop {
                            if let Some('\n') | None = self.next_char() {
                                self.collapse_span();
                                break;
                            }
                        }
                    } else {
                        break Some(Token::new(TokenKind::Slash, self.span()));
                    }
                }

                Some('\r') => {
                    if self.skip_char('\n') {
                        self.collapse_span();
                        continue;
                    } else {
                        panic!("unexpected carriage return")
                    }
                }

                Some(' ' | '\n') => self.collapse_span(),

                None => break None,
                Some(c) => panic!("unexpected character '{c}'"),
            }
        }
    }
}
