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

    fn span(&self) -> &'s str {
        &self.source[self.window.0..self.window.1]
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
        'a: loop {
            self.collapse_span();

            break match self.next_char() {
                Some(' ' | '\r' | '\t' | '\n') => continue,

                Some('(') => self.some_token(TokenKind::LeftParen),
                Some(')') => self.some_token(TokenKind::RightParen),
                Some('{') => self.some_token(TokenKind::LeftBrace),
                Some('}') => self.some_token(TokenKind::RightBrace),
                Some(',') => self.some_token(TokenKind::Comma),
                Some('.') => self.some_token(TokenKind::Dot),
                Some('-') => self.some_token(TokenKind::Minus),
                Some('+') => self.some_token(TokenKind::Plus),
                Some(';') => self.some_token(TokenKind::Semicolon),
                Some('*') => self.some_token(TokenKind::Star),

                Some('!') => {
                    if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::BangEqual)
                    } else {
                        self.some_token(TokenKind::Bang)
                    }
                }
                Some('=') => {
                    if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::EqualEqual)
                    } else {
                        self.some_token(TokenKind::Equal)
                    }
                }
                Some('<') => {
                    if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::LessEqual)
                    } else {
                        self.some_token(TokenKind::Less)
                    }
                }
                Some('>') => {
                    if self.next_char_if_eq('=') {
                        self.some_token(TokenKind::GreaterEqual)
                    } else {
                        self.some_token(TokenKind::Greater)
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
                    self.some_token(TokenKind::Slash)
                }

                Some('"') => loop {
                    match self.next_char() {
                        Some('"') => break self.some_token(TokenKind::String),
                        None => {
                            panic!("[ln {}, col {}] unterminated string", self.at.0, self.at.1,)
                        }
                        _ => {}
                    };
                },

                Some('0'..='9') => 'b: loop {
                    if self.next_char_if_eq('.') {
                        loop {
                            if !self.next_char_if_digit() {
                                break 'b self.some_token(TokenKind::Number);
                            }
                        }
                    }
                    if !self.next_char_if_digit() {
                        break self.some_token(TokenKind::Number);
                    }
                },

                Some('_' | 'a'..='z' | 'A'..='Z') => loop {
                    if !self.next_char_if(|c| matches!(c, '_' | 'a'..='z' | 'A'..='Z' | '0'..='9'))
                    {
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
                },

                Some(c) => panic!(
                    "[ln {}, col {}] unexpected character '{c}'",
                    self.at.0, self.at.1
                ),

                None => {
                    if self.is_done {
                        None
                    } else {
                        self.is_done = true;
                        self.some_token(TokenKind::EOF)
                    }
                }
            };
        }
    }
}
