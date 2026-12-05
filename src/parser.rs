use std::collections::{HashMap, VecDeque, hash_map::Entry};
use std::{error::Error, fmt};

use crate::lexer::{Token, TokenType};

#[derive(Debug, PartialEq, Eq)]
pub enum JsonNode {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonNode>),
    Object(HashMap<String, JsonNode>),
}

#[derive(Debug)]
pub enum JsonError {
    EmptyTokensList,
    UnexpectedEOF,
    DuplicateKey(String),
    UnexpectedMultipleValue,
    UnexpectedToken(Token),
    Lexical(String),
    Io(std::io::Error),
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::EmptyTokensList => write!(f, "empty token list"),
            JsonError::UnexpectedEOF => write!(f, "unexpected end of input"),
            JsonError::DuplicateKey(key) => write!(f, "Duplicate object key: {}", key),
            JsonError::UnexpectedMultipleValue => {
                write!(f, "unexpected content after the root JSON value")
            }
            JsonError::UnexpectedToken(token) => {
                write!(f, "unexpected token: {:?}", token.token_type)
            }
            JsonError::Lexical(message) => write!(f, "lexical error: {message}"),
            JsonError::Io(error) => write!(f, "I/O error: {error}"),
        }
    }
}

impl Error for JsonError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            JsonError::Io(error) => Some(error),
            _ => None,
        }
    }
}

pub struct Parser {
    tokens: VecDeque<Token>,
}

impl Parser {
    pub fn create(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens: tokens.into(),
        }
    }

    pub fn parse(&mut self) -> Result<JsonNode, JsonError> {
        let result = self.parse_value()?;

        if !self.tokens.is_empty() {
            return Err(JsonError::UnexpectedMultipleValue);
        }

        Ok(result)
    }

    fn parse_value(&mut self) -> Result<JsonNode, JsonError> {
        let token_type = self.peek().ok_or(JsonError::EmptyTokensList)?.token_type;

        match token_type {
            TokenType::LeftBrace => self.parse_object(),
            TokenType::LeftBracket => self.parse_array(),
            _ => self.parse_primary(),
        }
    }

    fn parse_object(&mut self) -> Result<JsonNode, JsonError> {
        let mut token = self.advance().ok_or(JsonError::UnexpectedEOF)?;

        if token.token_type != TokenType::LeftBrace {
            return Err(JsonError::UnexpectedToken(token));
        }

        if self.peek().ok_or(JsonError::UnexpectedEOF)?.token_type == TokenType::RightBrace {
            self.advance();
            return Ok(JsonNode::Object(HashMap::new()));
        }

        let mut object_fields: HashMap<String, JsonNode> = HashMap::new();

        loop {
            let (name, value) = self.parse_pair()?;
            match object_fields.entry(name) {
                Entry::Vacant(entry) => {
                    entry.insert(value);
                }
                Entry::Occupied(entry) => {
                    return Err(JsonError::DuplicateKey(entry.key().clone()));
                }
            }

            token = self.advance().ok_or(JsonError::UnexpectedEOF)?;

            match token.token_type {
                TokenType::RightBrace => break,
                TokenType::Comma => {}
                _ => return Err(JsonError::UnexpectedToken(token)),
            }
        }

        Ok(JsonNode::Object(object_fields))
    }

    fn parse_pair(&mut self) -> Result<(String, JsonNode), JsonError> {
        let mut token = self.advance().ok_or(JsonError::UnexpectedEOF)?;
        if token.token_type != TokenType::String {
            return Err(JsonError::UnexpectedToken(token));
        }

        let name = token.value.take().ok_or(JsonError::UnexpectedEOF)?;

        token = self.advance().ok_or(JsonError::UnexpectedEOF)?;
        if token.token_type != TokenType::Colon {
            return Err(JsonError::UnexpectedToken(token));
        }

        let value = self.parse_value()?;

        Ok((name, value))
    }

    fn parse_array(&mut self) -> Result<JsonNode, JsonError> {
        let mut token = self.advance().ok_or(JsonError::UnexpectedEOF)?;

        if token.token_type != TokenType::LeftBracket {
            return Err(JsonError::UnexpectedToken(token));
        }

        let next_token_type = self.peek().ok_or(JsonError::UnexpectedEOF)?.token_type;

        if next_token_type == TokenType::RightBracket {
            self.advance();
            return Ok(JsonNode::Array(Vec::new()));
        }

        let mut json_array_values: Vec<JsonNode> = Vec::new();

        loop {
            let value = self.parse_value()?;
            json_array_values.push(value);

            token = self.advance().ok_or(JsonError::UnexpectedEOF)?;

            match token.token_type {
                TokenType::RightBracket => break,
                TokenType::Comma => {}
                _ => return Err(JsonError::UnexpectedToken(token)),
            }
        }

        Ok(JsonNode::Array(json_array_values))
    }

    fn parse_primary(&mut self) -> Result<JsonNode, JsonError> {
        let token = self.advance().ok_or(JsonError::UnexpectedEOF)?;

        let result = match token.token_type {
            TokenType::Null => JsonNode::Null,
            TokenType::True => JsonNode::Bool(true),
            TokenType::False => JsonNode::Bool(false),
            TokenType::Number => JsonNode::Number(token.value.ok_or(JsonError::UnexpectedEOF)?),
            TokenType::String => JsonNode::String(token.value.ok_or(JsonError::UnexpectedEOF)?),
            _ => return Err(JsonError::UnexpectedToken(token)),
        };

        Ok(result)
    }

    fn advance(&mut self) -> Option<Token> {
        self.tokens.pop_front()
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.front()
    }
}

#[cfg(test)]
mod tests {
    use super::{JsonError, JsonNode, Parser};
    use crate::lexer::Lexer;
    use std::collections::HashMap;

    fn parse_input(input: &str) -> Result<JsonNode, ()> {
        let mut lexer = Lexer::create(input);
        let tokens = lexer.tokenize().map_err(|_| ())?;
        Parser::create(tokens).parse().map_err(|_| ())
    }

    fn object(entries: Vec<(&str, JsonNode)>) -> JsonNode {
        JsonNode::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect::<HashMap<_, _>>(),
        )
    }

    #[test]
    fn parses_all_scalar_values() {
        let cases = [
            ("null", JsonNode::Null),
            ("true", JsonNode::Bool(true)),
            ("false", JsonNode::Bool(false)),
            ("-12.5e+3", JsonNode::Number("-12.5e+3".to_owned())),
            (r#""hello""#, JsonNode::String("hello".to_owned())),
            (r#""Ж \uD83D\uDE00""#, JsonNode::String("Ж 😀".to_owned())),
        ];

        for (input, expected) in cases {
            assert_eq!(parse_input(input).unwrap(), expected, "input: {input}");
        }
    }

    #[test]
    fn parses_empty_objects_and_arrays() {
        assert_eq!(parse_input("{}").unwrap(), JsonNode::Object(HashMap::new()));
        assert_eq!(parse_input("[]").unwrap(), JsonNode::Array(Vec::new()));
    }

    #[test]
    fn parses_objects_with_each_value_kind() {
        let expected = object(vec![
            ("null", JsonNode::Null),
            ("bool", JsonNode::Bool(true)),
            ("number", JsonNode::Number("42".to_owned())),
            ("string", JsonNode::String("value".to_owned())),
            (
                "array",
                JsonNode::Array(vec![JsonNode::Bool(false), JsonNode::Null]),
            ),
            (
                "object",
                object(vec![("nested", JsonNode::Number("1".to_owned()))]),
            ),
        ]);

        assert_eq!(
            parse_input(
                r#"{"null":null,"bool":true,"number":42,"string":"value","array":[false,null],"object":{"nested":1}}"#
            )
            .unwrap(),
            expected
        );
    }

    #[test]
    fn parses_nested_and_mixed_arrays() {
        let expected = JsonNode::Array(vec![
            JsonNode::Number("1".to_owned()),
            JsonNode::String("два".to_owned()),
            JsonNode::Bool(true),
            JsonNode::Null,
            JsonNode::Array(vec![JsonNode::Number("3.5".to_owned())]),
            object(vec![("k", JsonNode::String("v".to_owned()))]),
        ]);

        assert_eq!(
            parse_input(r#"[1,"два",true,null,[3.5],{"k":"v"}]"#).unwrap(),
            expected
        );
    }

    #[test]
    fn rejects_empty_input() {
        let mut parser = Parser::create(Vec::new());
        assert!(matches!(parser.parse(), Err(JsonError::EmptyTokensList)));
        assert!(parse_input("").is_err());
        assert!(parse_input(" \t\r\n").is_err());
    }

    #[test]
    fn rejects_incomplete_and_malformed_structures() {
        let cases = [
            "{",
            "[",
            r#"{"a""#,
            r#"{"a":}"#,
            r#"{1:2}"#,
            r#"{"a":1,}"#,
            "[1,]",
            "[,1]",
            "[1 2]",
            ":",
        ];

        for input in cases {
            assert!(
                parse_input(input).is_err(),
                "input should be rejected: {input}"
            );
        }
    }

    #[test]
    fn rejects_tokens_after_the_root_value() {
        assert!(parse_input("null false").is_err());
        assert!(parse_input("{}[]").is_err());
    }
}
