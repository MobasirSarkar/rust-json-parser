#[derive(Debug, PartialEq, Clone)]

pub enum TokenKind {
    /// `(`
    LPAREM,

    /// `)`
    RPAREM,

    /// `{`
    LCBRAC,

    /// `}`
    RCBRAC,

    /// `[`
    RBRAC,

    /// `]`
    LBRAC,

    /// `:`
    COLON,

    /// `,`
    COMMA,

    /// A json string, like `"foo"`
    QSTRING,

    /// A number like `1.1234` or `123` or `-0.1`
    NUMBER,

    /// `bool` represent true and false
    BOOL,

    /// `null`
    NULL,

    /// End of file
    KEYWORD,
}

pub struct Token {
    pub kind: TokenKind,
    pub text: Option<String>,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.text {
            Some(text) => write!(f, "{}", text),
            None => write!(f, "{:?}", self.kind),
        }
    }
}
