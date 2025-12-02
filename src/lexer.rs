use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().peekable(),
        }
    }
    pub fn next_token(&mut self) -> Option<Token> {
        while let Some(&c) = self.chars.peek() {
            return if c == '"' {
                self.chars.next();
                let text = self.consume_while(|c| c != '"');

                self.chars.next();
                Some(Token {
                    kind: TokenKind::QSTRING,
                    text: Some(text),
                })
            } else if c == '-' || c.is_numeric() {
                Some(Token {
                    kind: TokenKind::NUMBER,
                    text: Some(self.consume_while(|c| c.is_numeric() || c == '.' || c == '-')),
                })
            } else if c == '(' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::LPAREM,
                    text: None,
                })
            } else if c == ')' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::RPAREM,
                    text: None,
                })
            } else if c == '[' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::LBRAC,
                    text: None,
                })
            } else if c == ']' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::RBRAC,
                    text: None,
                })
            } else if c == '{' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::LCBRAC,
                    text: None,
                })
            } else if c == '}' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::RCBRAC,
                    text: None,
                })
            } else if c == ':' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::COLON,
                    text: None,
                })
            } else if c == ',' {
                self.chars.next();
                Some(Token {
                    kind: TokenKind::COMMA,
                    text: None,
                })
            } else if c.is_whitespace() {
                self.chars.next();
                continue;
            } else {
                return Some(Token {
                    kind: TokenKind::KEYWORD,
                    text: Some(self.consume_while(|c| c.is_alphabetic())),
                });
            };
        }
        None
    }

    fn consume_while(&mut self, predicate: impl Fn(char) -> bool) -> String {
        let mut result = String::new();

        while let Some(&c) = self.chars.peek() {
            if predicate(c) {
                result.push(c);
                self.chars.next();
            } else {
                break;
            }
        }
        result
    }

    pub fn lex(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(token) = self.next_token() {
            tokens.push(token);
        }

        Ok(tokens)
    }
}
