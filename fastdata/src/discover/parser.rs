//! Reads `#[derive(Model)]` structs out of a token stream.
use super::lexer::Token;
use crate::{Column, ColumnType, Result, Table};

/// Checks whether an optional token matches a specific punctuation character.
/// - `token`: Token reference to inspect.
/// - `punct`: Expected punctuation character.
/// - Returns: `bool` (`true` if `token` is `Some(&Token::Punct(punct))`).
/// - Panics/Errors: None.
fn is(token: Option<&Token>, punct: char) -> bool {
    token == Some(&Token::Punct(punct))
}

/// Extracts the inner string slice if the optional token is a `Token::Word`.
/// - `token`: Token reference to inspect.
/// - Returns: `Option<&str>` (`Some(word)` for `Token::Word`, otherwise `None`).
/// - Panics/Errors: None.
fn word(token: Option<&Token>) -> Option<&str> {
    match token {
        Some(Token::Word(w)) => Some(w),
        _ => None,
    }
}

/// Finds the index immediately after the closing bracket matching the opening delimiter at `start`.
/// - `t`: Full token slice.
/// - `start`: Index of the opening `(`, `[`, or `{` token.
/// - Returns: `usize` (index just past the matching closing delimiter, or `t.len()` if unclosed).
/// - Panics/Errors: None.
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

/// Collects consecutive `#[...]` attribute token slices starting at `i`.
/// - `t`: Full token slice.
/// - `i`: Starting index to scan for attributes.
/// - Returns: `(Vec<&[Token]>, usize)` (inner token slices for each attribute and the index after the last attribute).
/// - Panics/Errors: None.
fn attributes(t: &[Token], mut i: usize) -> (Vec<&[Token]>, usize) {
    let mut found = Vec::new();
    while is(t.get(i), '#') && is(t.get(i + 1), '[') {
        let end = skip_group(t, i + 1);
        found.push(&t[i + 2..end.saturating_sub(1).max(i + 2)]);
        i = end;
    }
    (found, i)
}

/// Advances past a `pub` or `pub(...)` visibility modifier if present at `i`.
/// - `t`: Full token slice.
/// - `i`: Index where a visibility modifier may begin.
/// - Returns: `usize` (index of the first token after visibility).
/// - Panics/Errors: None.
fn skip_visibility(t: &[Token], mut i: usize) -> usize {
    if word(t.get(i)) == Some("pub") {
        i += 1;
        if is(t.get(i), '(') {
            i = skip_group(t, i);
        }
    }
    i
}

/// Checks whether an attribute token slice contains a specific identifier word.
/// - `attr`: Token slice representing the contents inside `#[...]`.
/// - `name`: Word to search for.
/// - Returns: `bool` (`true` if any token matches `Token::Word(name)`).
/// - Panics/Errors: None.
fn mentions(attr: &[Token], name: &str) -> bool {
    attr.iter().any(|t| word(Some(t)) == Some(name))
}

/// Parses all non-test `#[derive(Model)]` structs from a token stream into `Table` schemas.
/// - `t`: Tokenized Rust source code.
/// - Returns: `Result<Vec<Table>>` (list of parsed table definitions, skipping `macro_rules!` and `#[cfg(test)]` items).
/// - Panics/Errors: Returns `Err` if `Model` is used inside `cfg_attr`, if a model is not a named braced struct without generics, or if field parsing fails.
pub(super) fn parse(t: &[Token]) -> Result<Vec<Table>> {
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

/// Parses the fields inside a model struct body into validated `Column` definitions.
/// - `t`: Token slice containing the struct fields between `{` and `}`.
/// - Returns: `Result<Vec<Column>>` (ordered column schemas with type and constraint flags).
/// - Panics/Errors: Returns `Err` for unrecognized fields, unsupported types, multiple or nullable primary keys, or invalid `autoincrement` attributes.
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
