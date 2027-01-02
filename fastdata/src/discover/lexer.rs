//! Turns Rust source text into the few tokens model discovery needs.

/// Lightweight lexical token produced when scanning Rust source files.
#[derive(Debug, PartialEq)]
pub(super) enum Token {
    Word(String),
    Text(String),
    Punct(char),
}

/// Splits Rust source code into tokens, stripping comments and character literals while preserving strings.
/// - `source`: Raw contents of a `.rs` file.
/// - Returns: `Vec<Token>` (ordered sequence of words, string literals, and punctuation tokens).
/// - Panics/Errors: None.
pub(super) fn tokenize(source: &str) -> Vec<Token> {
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
