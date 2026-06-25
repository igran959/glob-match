//! Glob matching for slash-separated paths.
//!
//! Supports `*`, `?`, character classes, `**`, and `{a,b}` braces.

use std::error::Error;
use std::fmt;

/// Errors produced while expanding or matching a pattern.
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

/// Returns true when `path` matches `pattern` after brace expansion.
pub fn matches(pattern: &str, path: &str) -> Result<bool, GlobError> {
    for expanded in expand_braces(pattern)? {
        if matches_path(&expanded, path)? {
            return Ok(true);
        }
    }
    Ok(false)
}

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

/// Matches one already-expanded pattern against a path.
pub fn matches_path(pattern: &str, path: &str) -> Result<bool, GlobError> {
    let pattern_parts: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let path_parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    match_segments(&pattern_parts, &path_parts)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> Result<bool, GlobError> {
    if pattern.is_empty() {
        return Ok(path.is_empty());
    }
    if pattern[0] == "**" {
        if match_segments(&pattern[1..], path)? {
            return Ok(true);
        }
        if path.is_empty() {
            return Ok(false);
        }
        return match_segments(pattern, &path[1..]);
    }
    if path.is_empty() {
        return Ok(false);
    }
    if !match_segment(pattern[0], path[0])? {
        return Ok(false);
    }
    match_segments(&pattern[1..], &path[1..])
}

fn match_segment(pattern: &str, text: &str) -> Result<bool, GlobError> {
    let pattern_chars: Vec<char> = pattern.chars().collect();
    let text_chars: Vec<char> = text.chars().collect();
    match_chars(&pattern_chars, &text_chars)
}

fn match_chars(pattern: &[char], text: &[char]) -> Result<bool, GlobError> {
    if pattern.is_empty() {
        return Ok(text.is_empty());
    }
    match pattern[0] {
        '*' => {
            for index in 0..=text.len() {
                if match_chars(&pattern[1..], &text[index..])? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        '?' => {
            if text.is_empty() {
                Ok(false)
            } else {
                match_chars(&pattern[1..], &text[1..])
            }
        }
        '[' => {
            let (matched, consumed) = match_class(pattern, text)?;
            if !matched {
                return Ok(false);
            }
            match_chars(&pattern[consumed..], &text[1..])
        }
        literal => {
            if text.first() == Some(&literal) {
                match_chars(&pattern[1..], &text[1..])
            } else {
                Ok(false)
            }
        }
    }
}

fn match_class(pattern: &[char], text: &[char]) -> Result<(bool, usize), GlobError> {
    let end = pattern
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, ch)| **ch == ']')
        .map(|(index, _)| index)
        .ok_or(GlobError::UnclosedClass)?;
    if text.is_empty() {
        return Ok((false, end + 1));
    }
    let mut start = 1usize;
    let negated = matches!(pattern[start], '!' | '^');
    if negated {
        start += 1;
    }
    let target = text[0];
    let mut hit = false;
    let mut index = start;
    while index < end {
        if index + 2 < end && pattern[index + 1] == '-' {
            if pattern[index] <= target && target <= pattern[index + 2] {
                hit = true;
            }
            index += 3;
        } else {
            if pattern[index] == target {
                hit = true;
            }
            index += 1;
        }
    }
    Ok((if negated { !hit } else { hit }, end + 1))
}
