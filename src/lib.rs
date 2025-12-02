use crate::{
    lexer::Lexer,
    parser::{JSONValue, Parser},
};

pub mod lexer;
pub mod parser;
pub mod token;

pub struct JsonParser<'a> {
    pub parser: Parser<'a>,
}

impl<'a> JsonParser<'a> {
    // Create a new JsonParser instance with the given input string.
    pub fn new(input: &'a str) -> Self {
        let lexer = Lexer::new(input);
        let parser = Parser::new(lexer);

        Self { parser }
    }

    // parse the JSON input to a JSONValue
    pub fn parse(&mut self) -> Result<JSONValue, String> {
        self.parser.parse()
    }

    // parse the json input to a JSONValue
    pub fn from(input: &'a str) -> Result<JSONValue, String> {
        let mut parser = JsonParser::new(input);

        parser.parse()
    }
}
