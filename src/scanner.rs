use crate::bufreader::*;
use std::num::ParseFloatError;
use std::str::FromStr;
use std::collections::HashMap;
use std::sync::LazyLock;
use thiserror::Error;

static KEYWORDS: LazyLock<HashMap<&str, TokenType>> = std::sync::LazyLock::new(|| std::collections::HashMap::from([
    ("Algorithm", TokenType::Algorithm),
    ("Real"     , TokenType::Real),
    ("Integer"  , TokenType::Integer),
    ("Boolean"  , TokenType::Boolean),
    ("Variables", TokenType::Variables),
    ("Constants", TokenType::Constants),
    ("Begin"    , TokenType::Begin),
    ("End"      , TokenType::End),
    ("Write"    , TokenType::Write),
    ("Read"     , TokenType::Read),
    ("If"       , TokenType::If),
    ("Then"     , TokenType::Then),
    ("ElseIf"   , TokenType::ElseIf),
    ("Else"     , TokenType::Else),
    ("EndIf"    , TokenType::EndIf),
    ("While"    , TokenType::While),
    ("Do"       , TokenType::Do),
    ("EndWhile" , TokenType::EndWhile),
    ("or"       , TokenType::Or),
    ("and"      , TokenType::And),
    ("not"      , TokenType::Not),
    ("div"      , TokenType::IntDiv),
    ("mod"      , TokenType::Mod),
    ("True"     , TokenType::Bool(true)),
    ("False"    , TokenType::Bool(false)),
]));


#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // one character
    Comma, Colon, 
    Eql, Greater, Less, 
    Add, Sub, Div, Mul,
    LeftParen, RightParen,

    // two characters
    Assign, GreaterEql, LessEql, NotEql,

    // literals
    Identifier(String), String(String), Float(f64), Int(i64), Bool(bool),

    // types 
    Real, Integer, Boolean,

    // keywords
    Algorithm, Constants, Variables, 
    Begin, End, Write, Read, 
    If, Then, ElseIf, EndIf, Else, 
    While, Do, EndWhile,
    Or, And, Not, IntDiv, Mod,

    Eof,
}

impl TokenType {
    pub fn single(c: char) -> Option<Self> {
        match c {
            ',' => Some(Self::Comma),
            '=' => Some(Self::Eql),
            '+' => Some(Self::Add),
            '-' => Some(Self::Sub),
            '*' => Some(Self::Mul),
            '/' => Some(Self::Div),
            '(' => Some(Self::LeftParen),
            ')' => Some(Self::RightParen),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub kind: TokenType,
    pub line: usize,
    pub column: usize
}

#[derive(Error, Debug)]
pub enum ScannerError {
    #[error("Invalid token {token:?} ({line}:{column})")]
    UnexpectedToken {
        token: char,
        line: usize,
        column: usize,
    },
    #[error("Unterminated string ({line}:{column})")]
    UnterminatedString {
        line: usize,
        column: usize,
    },
    #[error("Invalid number ({line}:{column})")]
    InvalidNumber {
        line: usize,
        column: usize,
    },
}

type Result<T> = std::result::Result<T, ScannerError>;

pub struct Scanner<'a> {
    source: BufferReader<'a, u8>,
    start: usize,
    line: usize,
    line_start: usize,
    column: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source: BufferReader::new(source.as_bytes()), start: 0, column: 0, line: 1, line_start: 0 }
    }

    pub fn scan(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        while !self.source.is_eof() {
            self.start = self.source.cursor;

            if let Some(token) = self.get_token()? {
                tokens.push(token);
            }
        }

        tokens.push(Token { kind: TokenType::Eof, line: self.line, column: self.column });
        Ok(tokens)
    }

    fn get_token(&mut self) -> Result<Option<Token>> {
        let c = *self.source.read()
            .expect("get_token requires checking eof first"); // this should not panic unless something unexpected
                                                              // happens
        self.column = self.start - self.line_start + 1;
        
        match c as char {

            // one character tokens
            ',' | '=' | '+' | '-' | '*' | '(' | ')' => {
                return Ok(Some(Token { 
                    kind: TokenType::single(c as char).expect("match arm should only include safe single character tokens"), 
                    line: self.line, column: self.column 
                }))
            },

            '\n' => {
                self.line += 1;
                self.line_start = self.source.cursor;
                return Ok(None)
            }

            // two character tokens
            // comments
            '/' => {
                return if self.source.matches('/' as u8) {
                    if self.source.skip_until('\n' as u8) {
                        self.source.cursor -= 1;
                    }
                    Ok(None)
                } else {
                    Ok(Some(Token { 
                        kind: TokenType::single(c as char).expect("match arm should only include safe single character tokens"), 
                        line: self.line, column: self.column 
                    }))
                };
            }

            ':' => {
                return if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::Assign, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Colon, line: self.line, column: self.column }))
                }
            }

            '<' => {
                return if self.source.matches('>' as u8) {
                    Ok(Some(Token { kind: TokenType::NotEql, line: self.line, column: self.column }))
                } else if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::LessEql, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Less, line: self.line, column: self.column }))
                }
            }

            '>' => {
                return if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::GreaterEql, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Greater, line: self.line, column: self.column }))
                }
            }

            // strings
            '"' => {
                if !self.source.skip_until('"' as u8) {
                    return Err(ScannerError::UnterminatedString { line: self.line, column: self.column });
                }

                let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
                let end = chars.len() - 2;

                let content = String::from_iter(chars.skip(1).take(end));
                
                return Ok(Some(Token { 
                    kind: TokenType::String(content), 
                    line: self.line, 
                    column: self.column 
                }))
            }

            // non effective
            ' ' | '\r' | '\t' => return Ok(None),

            _ => {}
        };

        if is_digit(c as char) {
            let mut is_float = false;

            while is_digit(*self.source.peek().unwrap_or(&0) as char) { self.source.read(); }

            if self.source.matches('.' as u8) {
                is_float = true;
                while is_digit(*self.source.peek().unwrap_or(&0) as char) { self.source.read(); }
            }
            
            let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
            let content = String::from_iter(chars);

            return if is_float {
                let num = f64::from_str(&content).map_err(|e| ScannerError::InvalidNumber { line: self.line, column: self.column })?;
                Ok(Some(Token { kind: TokenType::Float(num), line: self.line, column: self.column }))
            } else {
                let num = i64::from_str(&content).map_err(|e| ScannerError::InvalidNumber { line: self.line, column: self.column })?;
                Ok(Some(Token { kind: TokenType::Int(num), line: self.line, column: self.column }))
            }
        }
    
        if is_alpha(c as char) {
            while is_alpha_num(*self.source.peek().unwrap_or(&0) as char) { self.source.read(); }

            let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
            let content = String::from_iter(chars);

            return if let Some(keyword) = KEYWORDS.get(&content.as_str()) {
                // clone doesn't allocate in this case
                Ok(Some(Token { kind: keyword.clone(), line: self.line, column: self.column })) 
            } else {
                Ok(Some(Token { kind: TokenType::Identifier(content), line: self.line, column: self.column })) 
            }
        }

        Err(ScannerError::UnexpectedToken { token: c as char, line: self.line, column: self.column })
    }
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

fn is_alpha(c: char) -> bool {
    (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c == '_')
}

fn is_alpha_num(c: char) -> bool {
    is_digit(c) || is_alpha(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(source: &str) -> Vec<Token> {
        Scanner::new(source)
            .scan()
            .unwrap_or_else(|error| panic!("expected {source:?} to scan, got {error:?}"))
    }

    fn kinds(source: &str) -> Vec<TokenType> {
        scan(source).into_iter().map(|token| token.kind).collect()
    }

    fn scan_error(source: &str) -> ScannerError {
        match Scanner::new(source).scan() {
            Ok(tokens) => panic!("expected {source:?} to fail, got {tokens:?}"),
            Err(error) => error,
        }
    }

    fn token(kind: TokenType, line: usize, column: usize) -> Token {
        Token { kind, line, column }
    }

    #[test]
    fn empty_source_yields_only_eof() {
        let tokens = scan("");

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenType::Eof);
    }

    #[test]
    fn whitespace_only_source_yields_only_eof() {
        let tokens = scan(" \t\r\n  ");

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenType::Eof);
    }

    #[test]
    fn single_character_tokens() {
        assert_eq!(
            kinds(", : = > < + - * / ( )"),
            vec![
                TokenType::Comma,
                TokenType::Colon,
                TokenType::Eql,
                TokenType::Greater,
                TokenType::Less,
                TokenType::Add,
                TokenType::Sub,
                TokenType::Mul,
                TokenType::Div,
                TokenType::LeftParen,
                TokenType::RightParen,
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn two_character_tokens() {
        assert_eq!(
            kinds(":= <> <= >="),
            vec![
                TokenType::Assign,
                TokenType::NotEql,
                TokenType::LessEql,
                TokenType::GreaterEql,
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn tokens_do_not_require_whitespace() {
        assert_eq!(
            kinds("x:=1"),
            vec![
                TokenType::Identifier("x".to_string()),
                TokenType::Assign,
                TokenType::Int(1),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn keywords_are_recognized() {
        assert_eq!(
            kinds(
                "Algorithm Real Integer Boolean Variables Constants Begin End \
                 Write Read If Then ElseIf Else EndIf While Do EndWhile \
                 or and not div mod True False"
            ),
            vec![
                TokenType::Algorithm,
                TokenType::Real,
                TokenType::Integer,
                TokenType::Boolean,
                TokenType::Variables,
                TokenType::Constants,
                TokenType::Begin,
                TokenType::End,
                TokenType::Write,
                TokenType::Read,
                TokenType::If,
                TokenType::Then,
                TokenType::ElseIf,
                TokenType::Else,
                TokenType::EndIf,
                TokenType::While,
                TokenType::Do,
                TokenType::EndWhile,
                TokenType::Or,
                TokenType::And,
                TokenType::Not,
                TokenType::IntDiv,
                TokenType::Mod,
                TokenType::Bool(true),
                TokenType::Bool(false),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn keywords_are_case_sensitive() {
        assert_eq!(
            kinds("algorithm integer Integer true True"),
            vec![
                TokenType::Identifier("algorithm".to_string()),
                TokenType::Identifier("integer".to_string()),
                TokenType::Integer,
                TokenType::Identifier("true".to_string()),
                TokenType::Bool(true),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn identifiers_allow_letters_digits_and_underscores() {
        assert_eq!(
            kinds("foo _bar a1 _"),
            vec![
                TokenType::Identifier("foo".to_string()),
                TokenType::Identifier("_bar".to_string()),
                TokenType::Identifier("a1".to_string()),
                TokenType::Identifier("_".to_string()),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn integers_are_parsed() {
        assert_eq!(
            kinds("0 42 007 9223372036854775807"),
            vec![
                TokenType::Int(0),
                TokenType::Int(42),
                TokenType::Int(7),
                TokenType::Int(i64::MAX),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn floats_are_parsed() {
        assert_eq!(
            kinds("3.14 0.5 10.0"),
            vec![
                TokenType::Float(3.14),
                TokenType::Float(0.5),
                TokenType::Float(10.0),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn integer_overflow_is_reported() {
        match scan_error("9223372036854775808") {
            ScannerError::InvalidNumber { line, column } => {
                assert_eq!((line, column), (1, 1));
            }
            other => panic!("expected InvalidNumber, got {other:?}"),
        }
    }

    #[test]
    fn unexpected_characters_are_reported() {
        match scan_error("@") {
            ScannerError::UnexpectedToken {
                token,
                line,
                column,
            } => {
                assert_eq!(token, '@');
                assert_eq!((line, column), (1, 1));
            }
            other => panic!("expected UnexpectedToken, got {other:?}"),
        }
    }

    #[test]
    fn unterminated_string_is_reported() {
        match scan_error("x := \"abc") {
            ScannerError::UnterminatedString { line, column } => {
                assert_eq!((line, column), (1, 6));
            }
            other => panic!("expected UnterminatedString, got {other:?}"),
        }
    }

    #[test]
    fn strings_are_parsed() {
        let tokens = scan("\"hello\" \"\" \"a b\" \"// x\"");

        assert_eq!(
            tokens[..4],
            [
                token(TokenType::String("hello".to_string()), 1, 1),
                token(TokenType::String(String::new()), 1, 9),
                token(TokenType::String("a b".to_string()), 1, 12),
                token(TokenType::String("// x".to_string()), 1, 18),
            ]
        );
        assert_eq!(tokens.last().unwrap().kind, TokenType::Eof);
    }

    #[test]
    fn comments_do_not_emit_tokens() {
        assert_eq!(
            kinds("x := 1 // trailing comment"),
            vec![
                TokenType::Identifier("x".to_string()),
                TokenType::Assign,
                TokenType::Int(1),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn comment_at_eof_without_newline_emits_no_extra_token() {
        assert_eq!(kinds("// trailing comment"), vec![TokenType::Eof]);
        assert_eq!(kinds("//"), vec![TokenType::Eof]);
        assert_eq!(
            kinds("Begin\n// trailing comment"),
            vec![TokenType::Begin, TokenType::Eof]
        );
    }

    #[test]
    fn comments_preserve_line_and_column_tracking() {
        let tokens = scan("// first\n// second\nx := 1");

        assert_eq!(
            tokens[..3],
            [
                token(TokenType::Identifier("x".to_string()), 3, 1),
                token(TokenType::Assign, 3, 3),
                token(TokenType::Int(1), 3, 6),
            ]
        );
        assert_eq!(tokens.last().unwrap().kind, TokenType::Eof);
    }

    #[test]
    fn comment_handles_windows_line_endings() {
        let tokens = scan("// comment\r\nx");

        assert_eq!(tokens[0], token(TokenType::Identifier("x".to_string()), 2, 1));
    }

    #[test]
    fn division_is_not_mistaken_for_a_comment() {
        assert_eq!(
            kinds("6 / 2 // 4 / 3"),
            vec![
                TokenType::Int(6),
                TokenType::Div,
                TokenType::Int(2),
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn line_and_column_tracking_across_lines() {
        let tokens = scan("a\nbb\n  c");

        assert_eq!(
            tokens[..3],
            [
                token(TokenType::Identifier("a".to_string()), 1, 1),
                token(TokenType::Identifier("bb".to_string()), 2, 1),
                token(TokenType::Identifier("c".to_string()), 3, 3),
            ]
        );
        assert_eq!(tokens.last().unwrap().kind, TokenType::Eof);
    }

    #[test]
    fn tabs_advance_the_column() {
        let tokens = scan("\tx");

        assert_eq!(tokens[0], token(TokenType::Identifier("x".to_string()), 1, 2));
    }

    #[test]
    fn eof_line_advances_past_trailing_newline() {
        let tokens = scan("x\n");

        assert_eq!(tokens.last().unwrap().kind, TokenType::Eof);
        assert_eq!(tokens.last().unwrap().line, 2);
    }

    #[test]
    fn scans_a_small_program() {
        let source = "\
Algorithm Demo
Variables
    x : Integer
Begin
    x := 10
    If x > 0 Then
        Write(\"positive\")
    EndIf
End
";

        assert_eq!(
            kinds(source),
            vec![
                TokenType::Algorithm,
                TokenType::Identifier("Demo".to_string()),
                TokenType::Variables,
                TokenType::Identifier("x".to_string()),
                TokenType::Colon,
                TokenType::Integer,
                TokenType::Begin,
                TokenType::Identifier("x".to_string()),
                TokenType::Assign,
                TokenType::Int(10),
                TokenType::If,
                TokenType::Identifier("x".to_string()),
                TokenType::Greater,
                TokenType::Int(0),
                TokenType::Then,
                TokenType::Write,
                TokenType::LeftParen,
                TokenType::String("positive".to_string()),
                TokenType::RightParen,
                TokenType::EndIf,
                TokenType::End,
                TokenType::Eof,
            ]
        );
    }

    #[test]
    fn single_character_constructor() {
        assert_eq!(TokenType::single(','), Some(TokenType::Comma));
        assert_eq!(TokenType::single('='), Some(TokenType::Eql));
        assert_eq!(TokenType::single('+'), Some(TokenType::Add));
        assert_eq!(TokenType::single('-'), Some(TokenType::Sub));
        assert_eq!(TokenType::single('*'), Some(TokenType::Mul));
        assert_eq!(TokenType::single('/'), Some(TokenType::Div));
        assert_eq!(TokenType::single('('), Some(TokenType::LeftParen));
        assert_eq!(TokenType::single(')'), Some(TokenType::RightParen));
        assert_eq!(TokenType::single('%'), None);
        assert_eq!(TokenType::single('@'), None);
    }
}
