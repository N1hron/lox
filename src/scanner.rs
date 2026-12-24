use core::num;
use std::{error, fmt, result};

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorKind<'s> {
    InvalidNumber(&'s str),
    UnexpectedChar(char),
    UnterminatedString,
}

impl<'s> fmt::Display for ErrorKind<'s> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorKind::InvalidNumber(s) => write!(f, "invalid number '{s}'"),
            ErrorKind::UnexpectedChar(c) => write!(f, "unexpected character '{c}'"),
            ErrorKind::UnterminatedString => write!(f, "unterminated string"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error<'s> {
    kind: ErrorKind<'s>,
    at: (usize, usize),
}

impl<'s> Error<'s> {
    pub fn new(kind: ErrorKind<'s>, at: (usize, usize)) -> Self {
        Self { kind, at }
    }
}

impl<'s> fmt::Display for Error<'s> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[ln {}, col {}] {}", self.at.0, self.at.1, self.kind)
    }
}

impl<'s> error::Error for Error<'s> {}

pub type Result<'s, T> = result::Result<T, Error<'s>>;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind<'s> {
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

    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    Identifier(&'s str),
    String(&'s str),
    Number(f64),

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

impl<'s> fmt::Display for Token<'s> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            TokenKind::LeftParen => write!(f, "LEFT_PAREN {} null", self.lexeme),
            TokenKind::RightParen => write!(f, "RIGHT_PAREN {} null", self.lexeme),
            TokenKind::LeftBrace => write!(f, "LEFT_BRACE {} null", self.lexeme),
            TokenKind::RightBrace => write!(f, "RIGHT_BRACE {} null", self.lexeme),
            TokenKind::Comma => write!(f, "COMMA {} null", self.lexeme),
            TokenKind::Dot => write!(f, "DOT {} null", self.lexeme),
            TokenKind::Minus => write!(f, "MINUS {} null", self.lexeme),
            TokenKind::Plus => write!(f, "PLUS {} null", self.lexeme),
            TokenKind::Semicolon => write!(f, "SEMICOLON {} null", self.lexeme),
            TokenKind::Slash => write!(f, "SLASH {} null", self.lexeme),
            TokenKind::Star => write!(f, "STAR {} null", self.lexeme),
            TokenKind::Bang => write!(f, "BANG {} null", self.lexeme),
            TokenKind::BangEqual => write!(f, "BANG_EQUAL {} null", self.lexeme),
            TokenKind::Equal => write!(f, "EQUAL {} null", self.lexeme),
            TokenKind::EqualEqual => write!(f, "EQUAL_EQUAL {} null", self.lexeme),
            TokenKind::Greater => write!(f, "GREATER {} null", self.lexeme),
            TokenKind::GreaterEqual => write!(f, "GREATER_EQUAL {} null", self.lexeme),
            TokenKind::Less => write!(f, "LESS {} null", self.lexeme),
            TokenKind::LessEqual => write!(f, "LESS_EQUAL {} null", self.lexeme),
            TokenKind::Identifier(s) => write!(f, "IDENTIFIER {} {s}", self.lexeme),
            TokenKind::String(s) => write!(f, "STRING {} {s}", self.lexeme),
            TokenKind::Number(n) => write!(f, "FLOAT {} {n}", self.lexeme),
            TokenKind::And => write!(f, "AND {} null", self.lexeme),
            TokenKind::Class => write!(f, "CLASS {} null", self.lexeme),
            TokenKind::Else => write!(f, "ELSE {} null", self.lexeme),
            TokenKind::False => write!(f, "FALSE {} null", self.lexeme),
            TokenKind::Fun => write!(f, "FUN {} null", self.lexeme),
            TokenKind::For => write!(f, "FOR {} null", self.lexeme),
            TokenKind::If => write!(f, "IF {} null", self.lexeme),
            TokenKind::Nil => write!(f, "NIL {} null", self.lexeme),
            TokenKind::Or => write!(f, "OR {} null", self.lexeme),
            TokenKind::Print => write!(f, "PRINT {} null", self.lexeme),
            TokenKind::Return => write!(f, "RETURN {} null", self.lexeme),
            TokenKind::Super => write!(f, "SUPER {} null", self.lexeme),
            TokenKind::This => write!(f, "THIS {} null", self.lexeme),
            TokenKind::True => write!(f, "TRUE {} null", self.lexeme),
            TokenKind::Var => write!(f, "VAR {} null", self.lexeme),
            TokenKind::While => write!(f, "WHILE {} null", self.lexeme),
            TokenKind::EOF => write!(f, "EOF {} null", self.lexeme),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token<'s> {
    kind: TokenKind<'s>,
    lexeme: &'s str,
}

impl<'s> Token<'s> {
    pub fn new(kind: TokenKind<'s>, lexeme: &'s str) -> Self {
        Self { kind, lexeme }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scanner<'s> {
    source: &'s str,
    frame: (usize, usize),
    at: (usize, usize),
    is_done: bool,
}

impl<'s> Scanner<'s> {
    pub fn new(source: &'s str) -> Self {
        Self {
            source,
            frame: (0, 0),
            at: (1, 1),
            is_done: false,
        }
    }

    fn frame_str(&self) -> &'s str {
        &self.source[self.frame.0..self.frame.1]
    }

    fn frame_str_inset(&self, l: usize, r: usize) -> &'s str {
        let f = &self.frame_str();
        &f[l..f.len() - r]
    }

    fn frame_f64(&self) -> result::Result<f64, num::ParseFloatError> {
        self.frame_str().parse::<f64>()
    }

    fn collapse_frame(&mut self) {
        self.frame.0 = self.frame.1
    }

    fn peek_char(&self) -> Option<char> {
        self.source[self.frame.1..].chars().next()
    }

    fn next_char(&mut self) -> Option<char> {
        self.peek_char().inspect(|c| {
            if *c == '\n' {
                self.at = (self.at.0 + 1, 1);
            } else {
                self.at.1 += 1;
            }
            self.frame.1 += c.len_utf8();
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

    fn token(&self, kind: TokenKind<'s>) -> Option<<Self as Iterator>::Item> {
        Some(Ok(Token::new(kind, self.frame_str())))
    }

    fn error(&self, kind: ErrorKind<'s>) -> Option<<Self as Iterator>::Item> {
        Some(Err(Error::new(kind, self.at)))
    }
}

impl<'s> Iterator for Scanner<'s> {
    type Item = Result<'s, Token<'s>>;

    fn next(&mut self) -> Option<Self::Item> {
        'a: loop {
            self.collapse_frame();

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
                        Some('"') => self.token(TokenKind::String(self.frame_str_inset(1, 1))),
                        None => self.error(ErrorKind::UnterminatedString),

                        _ => continue,
                    };
                },

                Some('0'..='9') => 'b: loop {
                    if self.next_char_if_eq('.') {
                        loop {
                            if !self.next_char_if_digit() {
                                break 'b if let Ok(n) = self.frame_f64() {
                                    self.token(TokenKind::Number(n))
                                } else {
                                    self.error(ErrorKind::InvalidNumber(self.frame_str()))
                                };
                            }
                        }
                    }
                    if !self.next_char_if_digit() {
                        break if let Ok(n) = self.frame_f64() {
                            self.token(TokenKind::Number(n))
                        } else {
                            self.error(ErrorKind::InvalidNumber(self.frame_str()))
                        };
                    }
                },

                Some('_' | 'a'..='z' | 'A'..='Z') => loop {
                    if !self.next_char_if(|c| matches!(c, '_' | 'a'..='z' | 'A'..='Z' | '0'..='9'))
                    {
                        break match self.frame_str() {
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

                            _ => self.token(TokenKind::Identifier(self.frame_str())),
                        };
                    }
                },

                Some(c) => self.error(ErrorKind::UnexpectedChar(c)),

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
