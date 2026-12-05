use std::path::Path;

use crate::{JsonError, JsonNode, lexer::Lexer, parser::Parser};

/// High-level JSON parser that accepts either source text or a file path.
pub struct JsonParser {
    source: String,
}

impl JsonParser {
    /// Creates a parser from JSON source text.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
        }
    }

    /// Reads a UTF-8 JSON file and creates a parser for its contents.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, JsonError> {
        let source = std::fs::read_to_string(path).map_err(JsonError::Io)?;
        Ok(Self { source })
    }

    /// Parses the source into a JSON tree.
    pub fn parse(&self) -> Result<JsonNode, JsonError> {
        let mut lexer = Lexer::create(&self.source);
        let tokens = lexer.tokenize().map_err(JsonError::Lexical)?;
        Parser::create(tokens).parse()
    }

    /// Parses JSON source text directly into a JSON tree.
    pub fn parse_str(source: &str) -> Result<JsonNode, JsonError> {
        Self::new(source).parse()
    }

    /// Reads a UTF-8 JSON file and parses it into a JSON tree.
    pub fn parse_file(path: impl AsRef<Path>) -> Result<JsonNode, JsonError> {
        Self::from_file(path)?.parse()
    }
}
