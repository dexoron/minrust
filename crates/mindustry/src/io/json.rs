//! Dependency-free JSON values and parser for headless IO.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

pub struct JsonIO;

impl JsonIO {
    pub fn parse(input: &str) -> Result<JsonValue, String> {
        let mut parser = Parser {
            input: input.as_bytes(),
            position: 0,
        };
        let value = parser.value()?;
        parser.whitespace();
        if parser.position != parser.input.len() {
            return Err(parser.error("trailing characters"));
        }
        Ok(value)
    }

    pub fn stringify(value: &JsonValue) -> String {
        let mut output = String::new();
        write_value(value, &mut output);
        output
    }
}

struct Parser<'a> {
    input: &'a [u8],
    position: usize,
}

impl<'a> Parser<'a> {
    fn error(&self, message: &str) -> String {
        format!("JSON at byte {}: {message}", self.position)
    }

    fn whitespace(&mut self) {
        while self
            .input
            .get(self.position)
            .is_some_and(|b| b" \t\r\n".contains(b))
        {
            self.position += 1;
        }
    }

    fn value(&mut self) -> Result<JsonValue, String> {
        self.whitespace();
        match self.input.get(self.position).copied() {
            Some(b'n') => self.literal(b"null", JsonValue::Null),
            Some(b't') => self.literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.literal(b"false", JsonValue::Bool(false)),
            Some(b'"') => self.string().map(JsonValue::String),
            Some(b'[') => self.array(),
            Some(b'{') => self.object(),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn literal(&mut self, expected: &[u8], value: JsonValue) -> Result<JsonValue, String> {
        if self
            .input
            .get(self.position..self.position + expected.len())
            == Some(expected)
        {
            self.position += expected.len();
            Ok(value)
        } else {
            Err(self.error("invalid literal"))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.position += 1;
        let mut result = String::new();
        loop {
            let byte = *self
                .input
                .get(self.position)
                .ok_or_else(|| self.error("unterminated string"))?;
            self.position += 1;
            match byte {
                b'"' => return Ok(result),
                b'\\' => {
                    let escape = *self
                        .input
                        .get(self.position)
                        .ok_or_else(|| self.error("unterminated escape"))?;
                    self.position += 1;
                    match escape {
                        b'"' => result.push('"'),
                        b'\\' => result.push('\\'),
                        b'/' => result.push('/'),
                        b'b' => result.push('\u{0008}'),
                        b'f' => result.push('\u{000c}'),
                        b'n' => result.push('\n'),
                        b'r' => result.push('\r'),
                        b't' => result.push('\t'),
                        b'u' => result.push(self.unicode_escape()?),
                        _ => return Err(self.error("invalid escape")),
                    }
                }
                0..=0x1f => return Err(self.error("control character in string")),
                _ => {
                    let start = self.position - 1;
                    let text = std::str::from_utf8(&self.input[start..])
                        .map_err(|_| self.error("invalid UTF-8"))?;
                    let character = text
                        .chars()
                        .next()
                        .ok_or_else(|| self.error("invalid UTF-8"))?;
                    result.push(character);
                    self.position = start + character.len_utf8();
                }
            }
        }
    }

    fn unicode_escape(&mut self) -> Result<char, String> {
        let end = self.position + 4;
        let bytes = self
            .input
            .get(self.position..end)
            .ok_or_else(|| self.error("short unicode escape"))?;
        let digits = std::str::from_utf8(bytes).unwrap();
        let code =
            u16::from_str_radix(digits, 16).map_err(|_| self.error("invalid unicode escape"))?;
        self.position = end;
        char::from_u32(code as u32).ok_or_else(|| self.error("invalid unicode code point"))
    }

    fn number(&mut self) -> Result<JsonValue, String> {
        let start = self.position;
        if self.input.get(self.position) == Some(&b'-') {
            self.position += 1;
        }
        match self.input.get(self.position) {
            Some(b'0') => self.position += 1,
            Some(b'1'..=b'9') => {
                while self
                    .input
                    .get(self.position)
                    .is_some_and(|b| b.is_ascii_digit())
                {
                    self.position += 1;
                }
            }
            _ => return Err(self.error("invalid number")),
        }
        if self.input.get(self.position) == Some(&b'.') {
            self.position += 1;
            let before = self.position;
            while self
                .input
                .get(self.position)
                .is_some_and(|b| b.is_ascii_digit())
            {
                self.position += 1;
            }
            if before == self.position {
                return Err(self.error("invalid number fraction"));
            }
        }
        if self
            .input
            .get(self.position)
            .is_some_and(|b| *b == b'e' || *b == b'E')
        {
            self.position += 1;
            if self
                .input
                .get(self.position)
                .is_some_and(|b| *b == b'+' || *b == b'-')
            {
                self.position += 1;
            }
            let before = self.position;
            while self
                .input
                .get(self.position)
                .is_some_and(|b| b.is_ascii_digit())
            {
                self.position += 1;
            }
            if before == self.position {
                return Err(self.error("invalid number exponent"));
            }
        }
        let text = std::str::from_utf8(&self.input[start..self.position]).unwrap();
        text.parse::<f64>()
            .map(JsonValue::Number)
            .map_err(|_| self.error("invalid number"))
    }

    fn array(&mut self) -> Result<JsonValue, String> {
        self.position += 1;
        self.whitespace();
        let mut values = Vec::new();
        if self.input.get(self.position) == Some(&b']') {
            self.position += 1;
            return Ok(JsonValue::Array(values));
        }
        loop {
            values.push(self.value()?);
            self.whitespace();
            match self.input.get(self.position) {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b']') => {
                    self.position += 1;
                    return Ok(JsonValue::Array(values));
                }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }

    fn object(&mut self) -> Result<JsonValue, String> {
        self.position += 1;
        self.whitespace();
        let mut values = BTreeMap::new();
        if self.input.get(self.position) == Some(&b'}') {
            self.position += 1;
            return Ok(JsonValue::Object(values));
        }
        loop {
            self.whitespace();
            if self.input.get(self.position) != Some(&b'"') {
                return Err(self.error("expected object key"));
            }
            let key = self.string()?;
            self.whitespace();
            if self.input.get(self.position) != Some(&b':') {
                return Err(self.error("expected ':'"));
            }
            self.position += 1;
            let value = self.value()?;
            if values.insert(key, value).is_some() {
                return Err(self.error("duplicate object key"));
            }
            self.whitespace();
            match self.input.get(self.position) {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b'}') => {
                    self.position += 1;
                    return Ok(JsonValue::Object(values));
                }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }
}

fn write_value(value: &JsonValue, output: &mut String) {
    match value {
        JsonValue::Null => output.push_str("null"),
        JsonValue::Bool(v) => output.push_str(if *v { "true" } else { "false" }),
        JsonValue::Number(v) => output.push_str(&v.to_string()),
        JsonValue::String(v) => write_string(v, output),
        JsonValue::Array(values) => {
            output.push('[');
            for (i, value) in values.iter().enumerate() {
                if i > 0 {
                    output.push(',');
                }
                write_value(value, output);
            }
            output.push(']');
        }
        JsonValue::Object(values) => {
            output.push('{');
            for (i, (key, value)) in values.iter().enumerate() {
                if i > 0 {
                    output.push(',');
                }
                write_string(key, output);
                output.push(':');
                write_value(value, output);
            }
            output.push('}');
        }
    }
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for ch in value.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c.is_control() => output.push_str(&format!("\\u{:04x}", c as u32)),
            c => output.push(c),
        }
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_stringifies_nested_values() {
        let value =
            JsonIO::parse(r#"{"name":"a\nvalue","items":[1,true,null],"unicode":"Ж"}"#).unwrap();
        assert_eq!(JsonIO::parse(&JsonIO::stringify(&value)), Ok(value));
    }

    #[test]
    fn rejects_duplicate_keys_and_trailing_input() {
        assert!(JsonIO::parse(r#"{"a":1,"a":2}"#).is_err());
        assert!(JsonIO::parse("true false").is_err());
    }
}
