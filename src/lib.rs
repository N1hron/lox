use std::{error, fmt, result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    UnexpectedChar(char),
    UnterminatedString,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorKind::UnexpectedChar(c) => write!(f, "unexpected character '{c}'"),
            ErrorKind::UnterminatedString => write!(f, "unterminated string"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    at: (usize, usize),
}

impl Error {
    pub fn new(kind: ErrorKind, at: (usize, usize)) -> Self {
        Self { kind, at }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[ln {}, col {}] {}", self.at.0, self.at.1, self.kind)
    }
}

impl error::Error for Error {}

pub type Result<T> = result::Result<T, Error>;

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
    at: (usize, usize),
    is_done: bool,
}

impl<'s> Scanner<'s> {
    pub fn new(source: &'s str) -> Self {
        Self {
            source,
            window: (0, 0),
            at: (1, 1),
            is_done: false,
        }
    }

    fn window_str(&self) -> &'s str {
        &self.source[self.window.0..self.window.1]
    }

    fn collapse_window(&mut self) {
        self.window.0 = self.window.1
    }

    fn peek_char(&self) -> Option<char> {
        self.source[self.window.1..].chars().next()
    }

    fn next_char(&mut self) -> Option<char> {
        self.peek_char().inspect(|c| {
            if *c == '\n' {
                self.at = (self.at.0 + 1, 1);
            } else {
                self.at.1 += 1;
            }
            self.window.1 += c.len_utf8();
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

    fn token(&self, kind: TokenKind) -> Option<<Self as Iterator>::Item> {
        Some(Ok(Token::new(kind, self.window_str())))
    }

    fn error(&self, kind: ErrorKind) -> Option<<Self as Iterator>::Item> {
        Some(Err(Error::new(kind, self.at)))
    }
}

impl<'s> Iterator for Scanner<'s> {
    type Item = Result<Token<'s>>;

    fn next(&mut self) -> Option<Self::Item> {
        'a: loop {
            self.collapse_window();

            break match self.next_char() {
                Some(' ' | '\r' | '\t' | '\n') => continue,

                Some('(') => self.token(TokenKind::LeftParen),
                Some(')') => self.token(TokenKind::RightParen),
                Some('{') => self.token(TokenKind::LeftBrace),
                Some('}') => self.token(TokenKind::RightBrace),
                Some(',') => self.token(TokenKind::Comma),
                Some('.') => self.token(TokenKind::Dot),
                Some('-') => self.token(TokenKind::Minus),
                Some('+') => self.token(TokenKind::Plus),
                Some(';') => self.token(TokenKind::Semicolon),
                Some('*') => self.token(TokenKind::Star),

                Some('!') => {
                    if self.next_char_if_eq('=') {
                        self.token(TokenKind::BangEqual)
                    } else {
                        self.token(TokenKind::Bang)
                    }
                }
                Some('=') => {
                    if self.next_char_if_eq('=') {
                        self.token(TokenKind::EqualEqual)
                    } else {
                        self.token(TokenKind::Equal)
                    }
                }
                Some('<') => {
                    if self.next_char_if_eq('=') {
                        self.token(TokenKind::LessEqual)
                    } else {
                        self.token(TokenKind::Less)
                    }
                }
                Some('>') => {
                    if self.next_char_if_eq('=') {
                        self.token(TokenKind::GreaterEqual)
                    } else {
                        self.token(TokenKind::Greater)
                    }
                }

                Some('/') => {
                    if self.next_char_if_eq('/') {
                        loop {
                            if let Some('\n') | None = self.next_char() {
                                continue 'a;
                            }
                        }
                    }
                    if self.next_char_if_eq('*') {
                        loop {
                            if let Some('*') | None = self.next_char()
                                && let Some('/') | None = self.next_char()
                            {
                                continue 'a;
                            }
                        }
                    }
                    self.token(TokenKind::Slash)
                }

                Some('"') => loop {
                    break match self.next_char() {
                        Some('"') => self.token(TokenKind::String),
                        None => self.error(ErrorKind::UnterminatedString),
                        _ => continue,
                    };
                },

                Some('0'..='9') => 'b: loop {
                    if self.next_char_if_eq('.') {
                        loop {
                            if !self.next_char_if_digit() {
                                break 'b self.token(TokenKind::Number);
                            }
                        }
                    }
                    if !self.next_char_if_digit() {
                        break self.token(TokenKind::Number);
                    }
                },

                Some('_' | 'a'..='z' | 'A'..='Z') => loop {
                    if !self.next_char_if(|c| matches!(c, '_' | 'a'..='z' | 'A'..='Z' | '0'..='9'))
                    {
                        break match self.window_str() {
                            "and" => self.token(TokenKind::And),
                            "class" => self.token(TokenKind::Class),
                            "else" => self.token(TokenKind::Else),
                            "false" => self.token(TokenKind::False),
                            "for" => self.token(TokenKind::For),
                            "fun" => self.token(TokenKind::Fun),
                            "if" => self.token(TokenKind::If),
                            "nil" => self.token(TokenKind::Nil),
                            "or" => self.token(TokenKind::Or),
                            "print" => self.token(TokenKind::Print),
                            "return" => self.token(TokenKind::Return),
                            "super" => self.token(TokenKind::Super),
                            "this" => self.token(TokenKind::This),
                            "true" => self.token(TokenKind::True),
                            "var" => self.token(TokenKind::Var),
                            "while" => self.token(TokenKind::While),
                            _ => self.token(TokenKind::Identifier),
                        };
                    }
                },

                Some(c) => Some(Err(Error::new(ErrorKind::UnexpectedChar(c), self.at))),

                None => {
                    if self.is_done {
                        None
                    } else {
                        self.is_done = true;
                        self.token(TokenKind::EOF)
                    }
                }
            };
        }
    }
}
