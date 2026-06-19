//! Brace expansion for glob patterns.

use std::error::Error;
use std::fmt;

/// Errors produced while expanding a glob pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobError {
    /// The pattern was empty.
    EmptyPattern,
    /// A `{` had no matching `}`.
    UnclosedBrace,
    /// A `[` had no matching `]`.
    UnclosedClass,
}

impl fmt::Display for GlobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlobError::EmptyPattern => write!(f, "pattern is empty"),
            GlobError::UnclosedBrace => write!(f, "unclosed brace in pattern"),
            GlobError::UnclosedClass => write!(f, "unclosed character class"),
        }
    }
}

impl Error for GlobError {}

/// Expands brace alternatives such as `src/{main,lib}.rs`.
pub fn expand_braces(pattern: &str) -> Result<Vec<String>, GlobError> {
    if pattern.is_empty() {
        return Err(GlobError::EmptyPattern);
    }
    let mut expanded = Vec::new();
    expand_into(pattern, &mut expanded)?;
    expanded.sort();
    expanded.dedup();
    Ok(expanded)
}

fn expand_into(pattern: &str, out: &mut Vec<String>) -> Result<(), GlobError> {
    let Some(open) = pattern.find('{') else {
        out.push(pattern.to_string());
        return Ok(());
    };
    let close = find_close(pattern, open).ok_or(GlobError::UnclosedBrace)?;
    let prefix = &pattern[..open];
    let body = &pattern[open + 1..close];
    let suffix = &pattern[close + 1..];
    for part in split_commas(body)? {
        let mut next = String::with_capacity(pattern.len() + part.len());
        next.push_str(prefix);
        next.push_str(part);
        next.push_str(suffix);
        expand_into(&next, out)?;
    }
    Ok(())
}

fn find_close(pattern: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, ch) in pattern.char_indices() {
        if index <= open {
            continue;
        }
        match ch {
            '{' => depth += 1,
            '}' if depth == 0 => return Some(index),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn split_commas(body: &str) -> Result<Vec<&str>, GlobError> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                if depth == 0 {
                    return Err(GlobError::UnclosedBrace);
                }
                depth -= 1;
            }
            ',' if depth == 0 => {
                parts.push(&body[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(GlobError::UnclosedBrace);
    }
    parts.push(&body[start..]);
    Ok(parts)
}
