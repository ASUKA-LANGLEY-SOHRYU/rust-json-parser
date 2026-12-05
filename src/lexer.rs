use std::{char, iter::Peekable, str::CharIndices};

pub struct Lexer<'a> {
    source_iterator: Peekable<CharIndices<'a>>,
    source: &'a str,
    position: usize,
    line: u32,
    column: u32,
}

#[derive(Debug, Clone)]
#[expect(dead_code)]
pub struct Token {
    pub token_type: TokenType,
    pub value: Option<String>,
    line: u32,
    column: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TokenType {
    String,
    Number,
    True,
    False,
    Null,

    LeftBrace,    // {
    RightBrace,   // }
    LeftBracket,  // [
    RightBracket, // ]

    Comma,
    Colon,

    Error,
    EOF,
}

impl<'a> Lexer<'a> {
    pub fn create(source: &'a str) -> Lexer<'a> {
        Lexer {
            source_iterator: source.char_indices().peekable(),
            source,
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut result: Vec<Token> = Vec::new();

        loop {
            let token = self.next_token();
            if token.token_type == TokenType::Error {
                return Err(token.value.unwrap_or("Unexpected token".to_owned()));
            }

            if token.token_type == TokenType::EOF {
                return Ok(result);
            }

            result.push(token);
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_to_token();

        let Some(next_char) = self.next() else {
            return self.new_token(TokenType::EOF);
        };

        match next_char {
            '{' => self.new_token(TokenType::LeftBrace),
            '}' => self.new_token(TokenType::RightBrace),
            '[' => self.new_token(TokenType::LeftBracket),
            ']' => self.new_token(TokenType::RightBracket),
            ',' => self.new_token(TokenType::Comma),
            ':' => self.new_token(TokenType::Colon),
            '"' => self.handle_string(),
            't' | 'f' | 'n' => self.handle_bool_or_null(next_char),
            '-' | '0'..='9' => self.handle_number(next_char),
            _ => self.new_token_with_value(TokenType::Error, "Unexpected character"),
        }
    }

    fn skip_to_token(&mut self) {
        while self
            .peek()
            .is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
        {
            self.next();
        }
    }

    fn skip(&mut self, n: usize) -> bool {
        for _ in 0..n {
            match self.next() {
                Some(_) => {}
                None => return false,
            }
        }

        true
    }

    fn next(&mut self) -> Option<char> {
        let next = self.source_iterator.next();
        match next {
            Some((pos, c)) => {
                if c == '\n' {
                    self.line += 1;
                    self.column = 1;
                    self.position = pos;
                } else {
                    self.column += 1;
                    self.position = pos;
                }
                Some(c)
            }
            None => None,
        }
    }

    fn peek(&mut self) -> Option<&char> {
        self.source_iterator.peek().map(|(_, c)| c)
    }

    fn handle_string(&mut self) -> Token {
        let mut start_position = self.position;
        let mut value_for_escape = String::new();

        loop {
            let Some(next_char) = self.next() else {
                return self.new_token_with_value(TokenType::Error, "Unterminated string");
            };

            match next_char {
                '"' => break,
                c if c <= '\u{1F}' => {
                    return self
                        .new_token_with_value(TokenType::Error, "Unescaped control character");
                }
                '\\' => {
                    value_for_escape.push_str(
                        match self.source.get((start_position + 1)..self.position) {
                            Some(v) => v,
                            None => return self.new_token(TokenType::Error),
                        },
                    );

                    let char = match self.handle_escape_sequence() {
                        Some(c) => c,
                        None => {
                            return self
                                .new_token_with_value(TokenType::Error, "Wrong escape sequence");
                        }
                    };
                    start_position = self.position;
                    value_for_escape.push(char);
                }
                _ => continue,
            }
        }

        let value = if !value_for_escape.is_empty() {
            value_for_escape.push_str(
                self.source
                    .get((start_position + 1)..self.position)
                    .expect("wtf"),
            );
            value_for_escape
        } else {
            self.source
                .get((start_position + 1)..self.position)
                .expect("wtf")
                .to_owned()
        };

        self.new_token_with_value(TokenType::String, &value)
    }

    fn handle_escape_sequence(&mut self) -> Option<char> {
        let next_char = self.next()?;

        match next_char {
            '"' => Some('"'),
            '\\' => Some('\\'),
            '/' => Some('/'),
            'n' => Some('\n'),
            'b' => Some('\u{8}'),
            'f' => Some('\u{C}'),
            'r' => Some('\r'),
            't' => Some('\t'),
            'u' => self.handle_escaped_symbol(),
            _ => None,
        }
    }

    fn handle_escaped_symbol(&mut self) -> Option<char> {
        let start_position = self.position + 1;
        let end_position = self.position + 5;
        let hex = self.source.get(start_position..end_position)?;
        let code = u16::from_str_radix(hex, 16).ok()?;

        self.skip(4);

        if (0xD800..=0xDBFF).contains(&code) && self.expect("\\u") {
            let low_offset = 6;
            let low = self
                .source
                .get((start_position + low_offset)..(end_position + low_offset))?;
            let low_code = u16::from_str_radix(low, 16).ok()?;
            self.skip(4);

            return combine_surrogates(code, low_code);
        }

        char::from_u32(code as u32)
    }

    fn handle_number(&mut self, first: char) -> Token {
        let start_position = self.position;
        let success = match first {
            '-' => self.handle_negative(),
            '0' => self.handle_zero(),
            '1'..='9' => self.handle_digits(),
            _ => unreachable!(),
        };

        if !success {
            return self.new_token_with_value(TokenType::Error, "Wrong number literal");
        }

        let value = self
            .source
            .get(start_position..(self.position + 1))
            .expect("wtf");

        self.new_token_with_value(TokenType::Number, value)
    }

    fn handle_negative(&mut self) -> bool {
        let next_char = match self.next() {
            Some(c) => c,
            None => return false,
        };

        match next_char {
            '0' => self.handle_zero(),
            '1'..='9' => self.handle_digits(),
            _ => false,
        }
    }

    fn handle_zero(&mut self) -> bool {
        let next_char = match self.peek() {
            Some(c) => c,
            None => return true,
        };

        match next_char {
            '.' => {
                self.next();
                self.handle_fraction(false)
            }
            'e' | 'E' => {
                self.next();
                self.handle_exponent()
            }
            c => check_correct_end_of_number(*c),
        }
    }

    fn handle_digits(&mut self) -> bool {
        let next_char = match self.peek() {
            Some(c) => c,
            None => return true,
        };

        match next_char {
            '0'..='9' => {
                self.next();
                self.handle_digits()
            }
            '.' => {
                self.next();
                self.handle_fraction(false)
            }
            'e' | 'E' => {
                self.next();
                self.handle_exponent()
            }
            c => check_correct_end_of_number(*c),
        }
    }

    fn handle_fraction(&mut self, is_endable: bool) -> bool {
        let next_char = match self.peek() {
            Some(c) => c,
            None => return is_endable,
        };

        match next_char {
            '0'..='9' => {
                self.next();
                self.handle_fraction(true)
            }
            'e' | 'E' => {
                self.next();
                if !is_endable {
                    return false;
                }
                self.handle_exponent()
            }
            c => check_correct_end_of_number(*c),
        }
    }

    fn handle_exponent(&mut self) -> bool {
        let next_char = match self.peek() {
            Some(c) => c,
            None => return false,
        };

        match next_char {
            '+' => {
                self.next();
                self.handle_exponent_digits(true)
            }
            '-' => {
                self.next();
                self.handle_exponent_digits(true)
            }
            '0'..='9' => {
                self.next();
                self.handle_exponent_digits(false)
            }
            _ => false,
        }
    }

    fn handle_exponent_digits(&mut self, is_sign: bool) -> bool {
        let next_char = match self.peek() {
            Some(c) => c,
            None => return !is_sign,
        };

        match next_char {
            '0'..='9' => {
                self.next();
                self.handle_exponent_digits(false)
            }
            c => {
                if is_sign {
                    return false;
                }

                check_correct_end_of_number(*c)
            }
        }
    }

    fn handle_bool_or_null(&mut self, first: char) -> Token {
        if first == 't' && self.expect("rue") {
            return self.new_token(TokenType::True);
        } else if first == 'f' && self.expect("alse") {
            return self.new_token(TokenType::False);
        } else if first == 'n' && self.expect("ull") {
            return self.new_token(TokenType::Null);
        }

        self.new_token_with_value(TokenType::Error, "Unexpected character")
    }

    fn expect(&mut self, value: &str) -> bool {
        for expected_char in value.chars() {
            let actual_char = match self.peek() {
                Some(c) => *c,
                None => return false,
            };

            if actual_char != expected_char {
                return false;
            }

            self.next();
        }

        true
    }

    fn new_token_with_value(&self, token_type: TokenType, value: &str) -> Token {
        Token {
            token_type,
            value: Some(value.to_owned()),
            line: self.line,
            column: self.column,
        }
    }

    fn new_token(&self, token_type: TokenType) -> Token {
        Token {
            token_type,
            value: None,
            line: self.line,
            column: self.column,
        }
    }
}

fn combine_surrogates(high: u16, low: u16) -> Option<char> {
    if !(0xD800..=0xDBFF).contains(&high) || !(0xDC00..=0xDFFF).contains(&low) {
        return None;
    }

    let code = 0x10000 + ((u32::from(high) - 0xD800) << 10) + (u32::from(low) - 0xDC00);

    char::from_u32(code)
}

fn check_correct_end_of_number(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | ',' | ']' | '}')
}

#[cfg(test)]
mod tests {
    use super::{Lexer, TokenType};

    fn lex_all(input: &str) -> Vec<(TokenType, Option<String>)> {
        let mut lexer = Lexer::create(input);
        let mut tokens = Vec::new();

        loop {
            let token = lexer.next_token();
            let is_eof = token.token_type == TokenType::EOF;
            tokens.push((token.token_type, token.value));
            if is_eof {
                return tokens;
            }
        }
    }

    fn lex_one_string(input: &str) -> (TokenType, Option<String>) {
        let mut lexer = Lexer::create(input);
        let token = lexer.next_token();
        (token.token_type, token.value)
    }

    fn lex_one_number(input: &str) -> (TokenType, Option<String>) {
        let mut lexer = Lexer::create(input);
        let token = lexer.next_token();
        (token.token_type, token.value)
    }

    #[test]
    fn accepts_valid_json_numbers() {
        let cases = [
            "0",
            "-0",
            "1",
            "-12",
            "1234567890",
            "0.0",
            "-12.34",
            "1e2",
            "1E2",
            "1e+2",
            "1e-2",
            "-12.34E+56",
        ];

        for input in cases {
            let (token_type, value) = lex_one_number(input);
            assert_eq!(token_type, TokenType::Number, "input: {input}");
            assert_eq!(value.as_deref(), Some(input), "input: {input}");
        }
    }

    #[test]
    fn accepts_number_before_json_delimiter() {
        for input in ["1,", "1]", "1}", "1 "] {
            let (token_type, value) = lex_one_number(input);
            assert_eq!(token_type, TokenType::Number, "input: {input}");
            assert_eq!(value.as_deref(), Some("1"), "input: {input}");
        }
    }

    #[test]
    fn rejects_invalid_json_numbers() {
        let cases = [
            "-", "01", "-01", "1.", ".1", "1e", "1e+", "1e-", "1x", "1.2x", "1e2x",
        ];

        for input in cases {
            let (token_type, _) = lex_one_number(input);
            assert_eq!(token_type, TokenType::Error, "input: {input}");
        }
    }

    #[test]
    fn decodes_all_simple_json_escapes() {
        let cases = [
            (r#""\"""#, "\""),
            (r#""\\""#, "\\"),
            (r#""\/""#, "/"),
            (r#""\b""#, "\u{8}"),
            (r#""\f""#, "\u{C}"),
            (r#""\n""#, "\n"),
            (r#""\r""#, "\r"),
            (r#""\t""#, "\t"),
        ];

        for (input, expected) in cases {
            let (token_type, value) = lex_one_string(input);
            assert_eq!(token_type, TokenType::String, "input: {input:?}");
            assert_eq!(value.as_deref(), Some(expected), "input: {input:?}");
        }
    }

    #[test]
    fn decodes_unicode_escapes_and_surrogate_pairs() {
        let cases = [
            (r#""\u0000""#, "\0"),
            (r#""\u0041""#, "A"),
            (r#""\u0416""#, "Ж"),
            (r#""\uD7FF""#, "\u{D7FF}"),
            (r#""\uE000""#, "\u{E000}"),
            (r#""\uFFFF""#, "\u{FFFF}"),
            (r#""\uD83D\uDE00""#, "😀"),
            (r#""\uD800\uDC00""#, "\u{10000}"),
            (r#""\uDBFF\uDFFF""#, "\u{10FFFF}"),
        ];

        for (input, expected) in cases {
            let (token_type, value) = lex_one_string(input);
            assert_eq!(token_type, TokenType::String, "input: {input:?}");
            assert_eq!(value.as_deref(), Some(expected), "input: {input:?}");
        }
    }

    #[test]
    fn rejects_invalid_json_string_escapes() {
        let cases = [
            r#""\q""#,           // unknown escape
            r#""\"#,             // trailing backslash
            r#""\u""#,           // missing hex digits
            r#""\u12""#,         // too few hex digits
            r#""\u12G4""#,       // non-hex digit
            r#""\uD800""#,       // unpaired high surrogate
            r#""\uDBFF\u0041""#, // high surrogate followed by non-low surrogate
            r#""\uDC00""#,       // unpaired low surrogate
            r#""\uD800\uD800""#, // two high surrogates
            r#""\uD800\uDE0""#,  // incomplete low surrogate
        ];

        for input in cases {
            let (token_type, _) = lex_one_string(input);
            assert_eq!(token_type, TokenType::Error, "input: {input:?}");
        }
    }

    #[test]
    fn rejects_unescaped_control_characters_in_strings() {
        for control in ['\0', '\u{1}', '\t', '\n', '\r', '\u{1F}'] {
            let input = format!("\"before{control}after\"");
            let (token_type, _) = lex_one_string(&input);
            assert_eq!(token_type, TokenType::Error, "control: {control:?}");
        }
    }

    #[test]
    fn preserves_unicode_and_combines_escapes_with_surrounding_text() {
        let input = r#""Привет, \u041Cир! \uD83D\uDE00""#;
        let (token_type, value) = lex_one_string(input);

        assert_eq!(token_type, TokenType::String);
        assert_eq!(value.as_deref(), Some("Привет, Мир! 😀"));
    }

    #[test]
    fn handles_unicode_before_and_after_simple_escape() {
        let input = r#""Ж\nмир""#;
        let (token_type, value) = lex_one_string(input);

        assert_eq!(token_type, TokenType::String);
        assert_eq!(value.as_deref(), Some("Ж\nмир"));
    }

    #[test]
    fn rejects_unterminated_strings() {
        for input in [r#"""#, r#""text"#] {
            let (token_type, _) = lex_one_string(input);
            assert_eq!(token_type, TokenType::Error, "input: {input:?}");
        }
    }

    #[test]
    fn lexes_json_structural_tokens() {
        assert_eq!(
            lex_all(r#"{}[],: "#),
            vec![
                (TokenType::LeftBrace, None),
                (TokenType::RightBrace, None),
                (TokenType::LeftBracket, None),
                (TokenType::RightBracket, None),
                (TokenType::Comma, None),
                (TokenType::Colon, None),
                (TokenType::EOF, None),
            ]
        );
    }

    #[test]
    fn lexes_literals_and_a_mixed_json_token_stream() {
        assert_eq!(
            lex_all(r#"{"ok":[true,false,null,-0,1.2e+3]}"#),
            vec![
                (TokenType::LeftBrace, None),
                (TokenType::String, Some("ok".to_owned())),
                (TokenType::Colon, None),
                (TokenType::LeftBracket, None),
                (TokenType::True, None),
                (TokenType::Comma, None),
                (TokenType::False, None),
                (TokenType::Comma, None),
                (TokenType::Null, None),
                (TokenType::Comma, None),
                (TokenType::Number, Some("-0".to_owned())),
                (TokenType::Comma, None),
                (TokenType::Number, Some("1.2e+3".to_owned())),
                (TokenType::RightBracket, None),
                (TokenType::RightBrace, None),
                (TokenType::EOF, None),
            ]
        );
    }

    #[test]
    fn accepts_json_whitespace_between_tokens() {
        assert_eq!(
            lex_all(" \t\r\nnull "),
            vec![(TokenType::Null, None), (TokenType::EOF, None),]
        );
    }

    #[test]
    fn rejects_non_json_whitespace() {
        // JSON permits only space, tab, line feed, and carriage return as whitespace.
        for whitespace in ['\u{000B}', '\u{000C}', '\u{00A0}', '\u{2003}'] {
            let input = format!("{whitespace}null");
            let (token_type, _) = {
                let mut lexer = Lexer::create(&input);
                let token = lexer.next_token();
                (token.token_type, token.value)
            };
            assert_eq!(token_type, TokenType::Error, "whitespace: {whitespace:?}");
        }
    }

    #[test]
    fn rejects_incomplete_literals() {
        for input in ["t", "tr", "tru", "f", "fa", "fals", "n", "nu", "nul"] {
            let tokens = lex_all(input);
            assert_eq!(tokens[0].0, TokenType::Error, "input: {input}");
        }
    }

    #[test]
    fn eof_is_returned_repeatedly_after_input_ends() {
        let mut lexer = Lexer::create("");
        assert_eq!(lexer.next_token().token_type, TokenType::EOF);
        assert_eq!(lexer.next_token().token_type, TokenType::EOF);

        let mut lexer = Lexer::create("null");
        assert_eq!(lexer.next_token().token_type, TokenType::Null);
        assert_eq!(lexer.next_token().token_type, TokenType::EOF);
        assert_eq!(lexer.next_token().token_type, TokenType::EOF);
    }
}
