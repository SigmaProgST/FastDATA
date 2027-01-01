//! Finds `#[derive(Model)]` structs by reading Rust source files.
//!
//! A model missed here would look deleted to the migrator, so anything that
//! cannot be understood is an error instead of being skipped.
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use crate::{Column, ColumnType, Result, Table};

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Text(String),
    Punct(char),
}

/// Returns the schema of every model found in `paths` (files or folders).
pub fn discover_models(paths: &[PathBuf]) -> Result<Vec<Table>> {
    let mut files = BTreeSet::new();
    for path in paths {
        if !path.exists() {
            return Err(format!("la ruta de modelos '{}' no existe", path.display()).into());
        }
        collect(path, &mut files)?;
    }

    let mut tables: Vec<Table> = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file)?;
        let found = parse(&tokenize(&source)).map_err(|e| format!("{}: {e}", file.display()))?;
        for table in found {
            if tables.iter().any(|t| t.name == table.name) {
                return Err(format!("hay dos modelos para la tabla '{}'", table.name).into());
            }
            tables.push(table);
        }
    }
    if tables.is_empty() {
        return Err("no se encontró ningún #[derive(Model)] en las rutas de [models]".into());
    }
    Ok(tables)
}

fn collect(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    if path.is_file() {
        // Canonical paths avoid reading a file twice when entries overlap.
        files.insert(path.canonicalize()?);
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let child = entry.path();
        if child.is_dir() {
            if name != "target" && !name.starts_with('.') {
                collect(&child, files)?;
            }
        } else if child.extension().is_some_and(|e| e == "rs") {
            collect(&child, files)?;
        }
    }
    Ok(())
}

/// Splits source code into tokens, dropping comments and literal contents
/// that could be mistaken for code.
fn tokenize(source: &str) -> Vec<Token> {
    let c: Vec<char> = source.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '/' && at(i + 1) == '/' {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && at(i + 1) == '*' {
            let mut depth = 1;
            i += 2;
            while i < c.len() && depth > 0 {
                if c[i] == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if ch == '"' {
            let mut text = String::new();
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' {
                    i += 1;
                }
                text.push(at(i));
                i += 1;
            }
            i += 1;
            out.push(Token::Text(text));
        } else if ch == '\'' {
            if at(i + 1) == '\\' {
                // Escaped char literal.
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
            } else if at(i + 2) == '\'' {
                i += 3;
            } else {
                i += 1; // lifetime
            }
        } else if is_word(ch) {
            let start = i;
            while i < c.len() && is_word(c[i]) {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            let hashes = (i..c.len()).take_while(|&j| c[j] == '#').count();
            if (word == "r" || word == "br") && at(i + hashes) == '"' {
                // Raw string: ends at a quote followed by the same number of '#'.
                i += hashes + 1;
                let start = i;
                while i < c.len() && !(c[i] == '"' && (1..=hashes).all(|k| at(i + k) == '#')) {
                    i += 1;
                }
                out.push(Token::Text(c[start..i.min(c.len())].iter().collect()));
                i += hashes + 1;
            } else if word == "r" && hashes == 1 {
                i += 1; // raw identifier: `r#type` is the word `type`
            } else {
                out.push(Token::Word(word));
            }
        } else {
            if !ch.is_whitespace() {
                out.push(Token::Punct(ch));
            }
            i += 1;
        }
    }
    out
}

fn is(token: Option<&Token>, punct: char) -> bool {
    token == Some(&Token::Punct(punct))
}

fn word(token: Option<&Token>) -> Option<&str> {
    match token {
        Some(Token::Word(w)) => Some(w),
        _ => None,
    }
}

/// Index just past the bracket that closes the one opened at `start`.
fn skip_group(t: &[Token], start: usize) -> usize {
    let mut depth = 0;
    for (i, token) in t.iter().enumerate().skip(start) {
        match token {
            Token::Punct('(' | '[' | '{') => depth += 1,
            Token::Punct(')' | ']' | '}') => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    t.len()
}

/// Reads the attributes starting at `i`, returning their contents and the next index.
fn attributes(t: &[Token], mut i: usize) -> (Vec<&[Token]>, usize) {
    let mut found = Vec::new();
    while is(t.get(i), '#') && is(t.get(i + 1), '[') {
        let end = skip_group(t, i + 1);
        found.push(&t[i + 2..end.saturating_sub(1).max(i + 2)]);
        i = end;
    }
    (found, i)
}

fn skip_visibility(t: &[Token], mut i: usize) -> usize {
    if word(t.get(i)) == Some("pub") {
        i += 1;
        if is(t.get(i), '(') {
            i = skip_group(t, i);
        }
    }
    i
}

fn mentions(attr: &[Token], name: &str) -> bool {
    attr.iter().any(|t| word(Some(t)) == Some(name))
}

fn parse(t: &[Token]) -> Result<Vec<Table>> {
    let mut tables = Vec::new();
    let mut i = 0;
    while i < t.len() {
        // `macro_rules!` bodies are templates, not real models.
        if word(t.get(i)) == Some("macro_rules") {
            i = skip_group(t, i + 3);
            continue;
        }
        let (attrs, next) = attributes(t, i);
        if attrs.is_empty() {
            i += 1;
            continue;
        }
        i = next;

        // Test-only code must not create tables.
        let test_only = attrs
            .iter()
            .any(|a| word(a.first()) == Some("cfg") && mentions(a, "test") && !mentions(a, "not"));
        if test_only {
            while i < t.len() && !is(t.get(i), '{') && !is(t.get(i), ';') {
                i += 1;
            }
            i = if is(t.get(i), '{') {
                skip_group(t, i)
            } else {
                i + 1
            };
            continue;
        }
        if attrs
            .iter()
            .any(|a| word(a.first()) == Some("cfg_attr") && mentions(a, "Model"))
        {
            return Err("derive(Model) dentro de cfg_attr no está soportado".into());
        }
        let is_model = attrs
            .iter()
            .any(|a| word(a.first()) == Some("derive") && mentions(a, "Model"));
        if !is_model {
            continue;
        }

        i = skip_visibility(t, i);
        let name = match (word(t.get(i)), word(t.get(i + 1))) {
            (Some("struct"), Some(name)) if is(t.get(i + 2), '{') => name,
            _ => return Err("derive(Model) requiere un struct con campos y sin genéricos".into()),
        };
        let custom = attrs.iter().find_map(|a| match a {
            [Token::Word(w), Token::Punct('='), Token::Text(v)] if w == "table_name" => {
                Some(v.clone())
            }
            _ => None,
        });
        let end = skip_group(t, i + 2);
        let columns =
            fields(&t[i + 3..end.saturating_sub(1)]).map_err(|e| format!("{name}: {e}"))?;
        tables.push(Table {
            name: custom.unwrap_or_else(|| name.to_lowercase()),
            columns,
        });
        i = end;
    }
    Ok(tables)
}

fn fields(t: &[Token]) -> Result<Vec<Column>> {
    let mut columns: Vec<Column> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let (attrs, next) = attributes(t, i);
        i = skip_visibility(t, next);
        let Some(name) = word(t.get(i)) else {
            return Err("campo no reconocido".into());
        };
        if !is(t.get(i + 1), ':') {
            return Err(format!("campo '{name}' no reconocido").into());
        }
        i += 2;

        // The type ends at the first comma outside `<...>`.
        let mut kind = String::new();
        let mut depth = 0;
        while i < t.len() && !(depth == 0 && is(t.get(i), ',')) {
            match &t[i] {
                Token::Word(w) => kind.push_str(w),
                Token::Punct(p) => {
                    depth += match p {
                        '<' => 1,
                        '>' => -1,
                        _ => 0,
                    };
                    kind.push(*p);
                }
                Token::Text(_) => {}
            }
            i += 1;
        }
        i += 1;

        let has = |a: &str| attrs.iter().any(|x| word(x.first()) == Some(a));
        let inner = kind
            .split_once('<')
            .filter(|(path, _)| path.rsplit(':').next() == Some("Option"))
            .and_then(|(_, rest)| rest.strip_suffix('>'));
        let col_type = match inner.unwrap_or(&kind) {
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                ColumnType::Int
            }
            "String" => ColumnType::Text,
            "bool" => ColumnType::Bool,
            "f32" | "f64" => ColumnType::Float,
            "Vec<u8>" => ColumnType::Blob,
            "Value" => ColumnType::Any,
            other => return Err(format!("campo '{name}': tipo no soportado '{other}'").into()),
        };
        let column = Column {
            name: name.to_string(),
            col_type,
            is_pk: has("pk"),
            is_nullable: inner.is_some(),
            is_unique: has("unique"),
            autoincrement: has("autoincrement"),
        };
        if column.is_pk && (column.is_nullable || columns.iter().any(|c| c.is_pk)) {
            return Err("solo se admite una pk y no puede ser Option".into());
        }
        if column.autoincrement && !(column.is_pk && column.col_type == ColumnType::Int) {
            return Err("autoincrement requiere #[pk] y un entero".into());
        }
        columns.push(column);
    }
    Ok(columns)
}
