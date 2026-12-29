//! Counts log levels and finds the most repeated errors.

use std::collections::HashMap;
use std::io::{self, BufRead};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    Info,
    Debug,
}

#[derive(Debug, Default)]
pub struct Summary {
    pub lines: usize,
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub debugs: usize,
    pub other: usize,
    error_messages: HashMap<String, usize>,
}

/// Find the first log level in a line, and the text that comes after it.
pub fn find_level(line: &str) -> Option<(Level, &str)> {
    let mut start = None;
    for (index, character) in line.char_indices() {
        if character.is_alphanumeric() || character == '_' {
            start.get_or_insert(index);
        } else if let Some(begin) = start.take() {
            if let Some(level) = parse_level(&line[begin..index]) {
                return Some((level, &line[index..]));
            }
        }
    }
    let begin = start?;
    parse_level(&line[begin..]).map(|level| (level, ""))
}

fn parse_level(word: &str) -> Option<Level> {
    match word.to_ascii_uppercase().as_str() {
        "ERROR" | "FATAL" | "CRITICAL" => Some(Level::Error),
        "WARN" | "WARNING" => Some(Level::Warning),
        "INFO" => Some(Level::Info),
        "DEBUG" | "TRACE" => Some(Level::Debug),
        _ => None,
    }
}

/// Replace each number with `#`, so "user 12" and "user 99" count as the same.
pub fn normalize(message: &str) -> String {
    let message = message
        .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ']' | ')' | ':' | '-' | '|'))
        .trim_end();
    let mut result = String::with_capacity(message.len());
    let mut in_number = false;
    for character in message.chars() {
        if character.is_ascii_digit() {
            if !in_number {
                result.push('#');
            }
            in_number = true;
        } else {
            result.push(character);
            in_number = false;
        }
    }
    result
}

impl Summary {
    pub fn add_line(&mut self, line: &str) {
        self.lines += 1;
        match find_level(line) {
            Some((Level::Error, message)) => {
                self.errors += 1;
                *self.error_messages.entry(normalize(message)).or_insert(0) += 1;
            }
            Some((Level::Warning, _)) => self.warnings += 1,
            Some((Level::Info, _)) => self.infos += 1,
            Some((Level::Debug, _)) => self.debugs += 1,
            None => self.other += 1,
        }
    }

    /// The most repeated errors first. Equal counts are in A to Z order.
    pub fn top_errors(&self, limit: usize) -> Vec<(&str, usize)> {
        let mut errors: Vec<(&str, usize)> = self
            .error_messages
            .iter()
            .map(|(message, count)| (message.as_str(), *count))
            .collect();
        errors.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        errors.truncate(limit);
        errors
    }
}

/// Read a whole log. Bytes that are not valid UTF-8 are replaced, not refused.
pub fn summarize<R: BufRead>(mut reader: R) -> io::Result<Summary> {
    let mut summary = Summary::default();
    let mut buffer = Vec::new();
    while reader.read_until(b'\n', &mut buffer)? > 0 {
        summary.add_line(String::from_utf8_lossy(&buffer).trim_end());
        buffer.clear();
    }
    Ok(summary)
}
