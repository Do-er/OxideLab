// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use crate::{BufferOffset, TextRange};

pub fn word_at(source: &str, offset: BufferOffset) -> String {
    let range = word_range(source, offset);
    source[range.start.0..range.end.0].to_string()
}

pub fn word_range(source: &str, offset: BufferOffset) -> TextRange {
    let offset = floor_char_boundary(source, offset.0.min(source.len()));
    let start = source[..offset]
        .char_indices()
        .rev()
        .find(|(_, ch)| !is_word_char(*ch))
        .map(|(index, ch)| index + ch.len_utf8())
        .unwrap_or(0);
    let end = source[offset..]
        .char_indices()
        .find(|(_, ch)| !is_word_char(*ch))
        .map(|(index, _)| offset + index)
        .unwrap_or(source.len());
    TextRange::new(BufferOffset(start), BufferOffset(end))
}

pub fn selection_word_range(source: &str, offset: BufferOffset) -> TextRange {
    let offset = floor_char_boundary(source, offset.0.min(source.len()));
    let range = word_range(source, BufferOffset(offset));
    if !range.is_empty() || offset >= source.len() {
        return range;
    }
    let Some(ch) = source[offset..].chars().next() else {
        return TextRange::caret(BufferOffset(offset));
    };
    if ch.is_whitespace() && ch != '\n' && ch != '\r' {
        let start = source[..offset]
            .char_indices()
            .rev()
            .find(|(_, c)| !(c.is_whitespace() && *c != '\n' && *c != '\r'))
            .map(|(index, c)| index + c.len_utf8())
            .unwrap_or(0);
        let end = source[offset..]
            .char_indices()
            .find(|(_, c)| !(c.is_whitespace() && *c != '\n' && *c != '\r'))
            .map(|(index, _)| offset + index)
            .unwrap_or(source.len());
        return TextRange::new(BufferOffset(start), BufferOffset(end));
    }
    TextRange::new(
        BufferOffset(offset),
        BufferOffset(offset + ch.len_utf8()),
    )
}

fn floor_char_boundary(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while byte > 0 && !text.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

fn is_word_char(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_at_preserves_unicode_boundaries_and_dollar_identifiers() {
        for (source, offset, expected) in [
            ("let 名字 = value", 5, "名字"),
            ("const $value = 1", 8, "$value"),
            ("before\n名字\nend", 8, "名字"),
            ("before\n名字\nend", 6, "before"),
        ] {
            assert_eq!(word_at(source, BufferOffset(offset)), expected, "{source}");
            assert_eq!(
                crate::TextBuffer::new(source).word_at(BufferOffset(offset)),
                expected,
                "{source}"
            );
        }
    }
}
