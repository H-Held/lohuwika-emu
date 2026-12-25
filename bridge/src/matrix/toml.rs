// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Strict TOML subset for the chip matrix files (emu#078): comments, bare
//! keys (`A-Z a-z 0-9 _ -`), `[table]`, `[a.b]`, `[[array]]`, basic
//! strings with `\"` and `\\`, decimal integers, `true`, `false` and arrays
//! of these (also over several lines). Anything else is refused, so every
//! accepted file is valid TOML for other readers too.

/// A parsed value. Lines are kept in the [`Table`] entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    Array(Vec<Value>),
    Table(Table),
    /// `[[name]]`: the tables in file order.
    Tables(Vec<Table>),
}

impl Value {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Str(_) => "string",
            Self::Int(_) => "integer",
            Self::Bool(_) => "boolean",
            Self::Array(_) => "array",
            Self::Table(_) => "table",
            Self::Tables(_) => "array of tables",
        }
    }
}

/// Keys in file order. `line`: line of the `[header]` (0: top level).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub line: usize,
    pub entries: Vec<(String, usize, Value)>,
    /// Defined by its own `[header]` (not only as a parent of `[a.b]`).
    explicit: bool,
}

impl Table {
    pub fn get(&self, key: &str) -> Option<(usize, &Value)> {
        self.entries
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, line, value)| (*line, value))
    }

    /// Line of `key`, else the line of the table itself.
    pub fn line_of(&self, key: &str) -> usize {
        self.get(key).map_or(self.line, |(line, _)| line)
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.entries
            .iter_mut()
            .find(|(k, _, _)| k == key)
            .map(|(_, _, value)| value)
    }
}

/// Syntax error: line and reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub line: usize,
    pub reason: String,
}

fn fail<T>(line: usize, reason: impl Into<String>) -> Result<T, SyntaxError> {
    Err(SyntaxError {
        line,
        reason: reason.into(),
    })
}

fn is_bare_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Text before a `#` that is not inside a string.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

/// `[` minus `]` outside strings.
fn bracket_depth(text: &str) -> i64 {
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    for c in text.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            _ => {}
        }
    }
    depth
}

fn parse_key_path(text: &str, line: usize) -> Result<Vec<String>, SyntaxError> {
    let parts: Vec<String> = text.split('.').map(|p| p.trim().to_string()).collect();
    if parts.iter().any(|p| !is_bare_key(p)) {
        return fail(line, format!("invalid table name '{text}'"));
    }
    Ok(parts)
}

/// Parses `text` into the top-level table.
pub fn parse(text: &str) -> Result<Table, SyntaxError> {
    let mut root = Table::default();
    // Path of the current table. A part that names `[[...]]` means its last element.
    let mut current: Vec<String> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        let number = index + 1;
        let mut statement = strip_comment(lines[index]).trim().to_string();
        index += 1;
        if statement.is_empty() {
            continue;
        }
        if let Some(inner) = statement
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            let path = parse_key_path(inner, number)?;
            append_table(&mut root, &path, number)?;
            current = path;
            continue;
        }
        if let Some(inner) = statement
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let path = parse_key_path(inner, number)?;
            define_table(&mut root, &path, number)?;
            current = path;
            continue;
        }
        let Some((key, _)) = statement.split_once('=') else {
            return fail(number, "expected 'key = value'");
        };
        let key = key.trim().to_string();
        if !is_bare_key(&key) {
            return fail(number, format!("invalid key '{key}'"));
        }
        // Arrays over several lines: read on until the brackets close.
        while bracket_depth(&statement) > 0 {
            let Some(next) = lines.get(index) else {
                return fail(number, "array not closed");
            };
            statement.push(' ');
            statement.push_str(strip_comment(next).trim());
            index += 1;
        }
        let value_text = statement
            .split_once('=')
            .map(|(_, value)| value.trim())
            .unwrap_or_default();
        let mut chars = Chars::new(value_text, number);
        let value = chars.value()?;
        chars.skip_space();
        if !chars.at_end() {
            return fail(number, "unexpected text after the value");
        }
        let table = table_at(&mut root, &current, number)?;
        if table.get(&key).is_some() {
            return fail(number, format!("duplicate key '{key}'"));
        }
        table.entries.push((key, number, value));
    }
    Ok(root)
}

/// The table at `path`; the last element of an array of tables.
fn table_at<'t>(
    root: &'t mut Table,
    path: &[String],
    line: usize,
) -> Result<&'t mut Table, SyntaxError> {
    let mut table = root;
    for part in path {
        table = match table.get_mut(part) {
            Some(Value::Table(inner)) => inner,
            Some(Value::Tables(list)) => match list.last_mut() {
                Some(inner) => inner,
                None => return fail(line, format!("'{part}' is empty")),
            },
            Some(_) => return fail(line, format!("'{part}' is not a table")),
            None => return fail(line, format!("table '{part}' not defined")),
        };
    }
    Ok(table)
}

/// Parent tables of `path`, created as implicit tables when missing.
fn parent_of<'t>(
    root: &'t mut Table,
    path: &[String],
    line: usize,
) -> Result<&'t mut Table, SyntaxError> {
    let mut table = root;
    for part in path {
        if table.get(part).is_none() {
            table.entries.push((
                part.clone(),
                line,
                Value::Table(Table {
                    line,
                    ..Table::default()
                }),
            ));
        }
        table = table_at(table, std::slice::from_ref(part), line)?;
    }
    Ok(table)
}

fn define_table(root: &mut Table, path: &[String], line: usize) -> Result<(), SyntaxError> {
    let Some((last, parents)) = path.split_last() else {
        return fail(line, "empty table name");
    };
    let parent = parent_of(root, parents, line)?;
    match parent.get_mut(last) {
        Some(Value::Table(table)) if !table.explicit => {
            table.explicit = true;
            table.line = line;
            Ok(())
        }
        Some(_) => fail(line, format!("duplicate table '{}'", path.join("."))),
        None => {
            parent.entries.push((
                last.clone(),
                line,
                Value::Table(Table {
                    line,
                    entries: Vec::new(),
                    explicit: true,
                }),
            ));
            Ok(())
        }
    }
}

fn append_table(root: &mut Table, path: &[String], line: usize) -> Result<(), SyntaxError> {
    let Some((last, parents)) = path.split_last() else {
        return fail(line, "empty table name");
    };
    let parent = parent_of(root, parents, line)?;
    let table = Table {
        line,
        entries: Vec::new(),
        explicit: true,
    };
    match parent.get_mut(last) {
        Some(Value::Tables(list)) => {
            list.push(table);
            Ok(())
        }
        Some(_) => fail(
            line,
            format!("'{}' is not an array of tables", path.join(".")),
        ),
        None => {
            parent
                .entries
                .push((last.clone(), line, Value::Tables(vec![table])));
            Ok(())
        }
    }
}

/// Cursor over one value text.
struct Chars<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Chars<'a> {
    const fn new(text: &'a str, line: usize) -> Self {
        Self { rest: text, line }
    }

    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    const fn at_end(&self) -> bool {
        self.rest.is_empty()
    }

    fn eat(&mut self, prefix: char) -> bool {
        match self.rest.strip_prefix(prefix) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn value(&mut self) -> Result<Value, SyntaxError> {
        self.skip_space();
        if self.eat('"') {
            return self.string();
        }
        if self.eat('[') {
            return self.array();
        }
        for (word, value) in [("true", true), ("false", false)] {
            if let Some(rest) = self.rest.strip_prefix(word) {
                self.rest = rest;
                return Ok(Value::Bool(value));
            }
        }
        let end = self
            .rest
            .find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '+' || c == '_'))
            .unwrap_or(self.rest.len());
        let number = &self.rest[..end];
        let digits = number.strip_prefix(['-', '+']).unwrap_or(number);
        let valid = !digits.is_empty()
            && digits.chars().all(|c| c.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'));
        if !valid {
            return fail(self.line, "expected a string, integer, boolean or array");
        }
        self.rest = &self.rest[end..];
        number
            .parse::<i64>()
            .map(Value::Int)
            .or_else(|_| fail(self.line, format!("integer '{number}' out of range")))
    }

    fn string(&mut self) -> Result<Value, SyntaxError> {
        let mut out = String::new();
        let mut chars = self.rest.char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.rest = &self.rest[i + 1..];
                    return Ok(Value::Str(out));
                }
                '\\' => match chars.next() {
                    Some((_, '"')) => out.push('"'),
                    Some((_, '\\')) => out.push('\\'),
                    _ => return fail(self.line, "only \\\" and \\\\ escapes are allowed"),
                },
                c if c.is_control() => return fail(self.line, "control character in string"),
                c => out.push(c),
            }
        }
        fail(self.line, "string not closed")
    }

    fn array(&mut self) -> Result<Value, SyntaxError> {
        let mut items = Vec::new();
        loop {
            self.skip_space();
            if self.eat(']') {
                return Ok(Value::Array(items));
            }
            items.push(self.value()?);
            self.skip_space();
            if self.eat(',') {
                continue;
            }
            self.skip_space();
            if self.eat(']') {
                return Ok(Value::Array(items));
            }
            return fail(self.line, "expected ',' or ']' in array");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_parses() {
        let text = "a = 1 # c\nb = \"x # y \\\"q\\\"\"\n[t]\nc = [1, 2,\n  3]\nd = true\n\
                    [[r]]\ne = -4\n[[r]]\ne = 0\n[t.u]\nf = []\ng = +3\n";
        let root = parse(text).unwrap();
        assert_eq!(root.get("a"), Some((1, &Value::Int(1))));
        assert_eq!(
            root.get("b"),
            Some((2, &Value::Str("x # y \"q\"".to_string())))
        );
        let Some((3, Value::Table(t))) = root.get("t") else {
            panic!("t")
        };
        assert_eq!(
            t.get("c"),
            Some((
                4,
                &Value::Array(vec![Value::Int(1), Value::Int(2), Value::Int(3)])
            ))
        );
        assert_eq!(t.get("d"), Some((6, &Value::Bool(true))));
        let Some((_, Value::Table(u))) = t.get("u") else {
            panic!("u")
        };
        assert_eq!(u.line, 11);
        let Some((7, Value::Tables(r))) = root.get("r") else {
            panic!("r")
        };
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].get("e"), Some((10, &Value::Int(0))));
        assert_eq!(r[0].get("e"), Some((8, &Value::Int(-4))));
        assert_eq!(u.get("g"), Some((13, &Value::Int(3))));
    }

    #[test]
    fn outside_the_subset_is_refused() {
        for (text, line, reason) in [
            ("a = 1\na = 2\n", 2, "duplicate key 'a'"),
            ("a = 1.5\n", 1, "unexpected text after the value"),
            (
                "a = 'x'\n",
                1,
                "expected a string, integer, boolean or array",
            ),
            (
                "a = --1\n",
                1,
                "expected a string, integer, boolean or array",
            ),
            (
                "a = +-1\n",
                1,
                "expected a string, integer, boolean or array",
            ),
            (
                "a = 012\n",
                1,
                "expected a string, integer, boolean or array",
            ),
            ("a = \"x\n", 1, "string not closed"),
            ("a = \"\\n\"\n", 1, "only \\\" and \\\\ escapes are allowed"),
            ("a = [1, 2\n", 1, "array not closed"),
            ("a = [1 2]\n", 1, "expected ',' or ']' in array"),
            ("\"k\" = 1\n", 1, "invalid key '\"k\"'"),
            ("a\n", 1, "expected 'key = value'"),
            ("[t]\n[t]\n", 2, "duplicate table 't'"),
            ("[t x]\n", 1, "invalid table name 't x'"),
            ("a = 1\n[[a]]\n", 2, "'a' is not an array of tables"),
            (
                "a = 99999999999999999999\n",
                1,
                "integer '99999999999999999999' out of range",
            ),
        ] {
            assert_eq!(
                parse(text),
                Err(SyntaxError {
                    line,
                    reason: reason.to_string()
                }),
                "{text}"
            );
        }
    }
}
