use std::range::Range;

/* ---------- */

/// Comment character.
const COMMENT_CHAR: char = '#';

/* ---------- */

/// Parse token of a line.
///
/// Once a `#` character is found, the rest of the string is considered a token.
pub fn parse_tokens<'a>(s: &'a str) -> Vec<Token<'a>> {
    if s.is_empty() {
        return Vec::new();
    }

    let mut whitespace = s.char_indices().take(1).all(|(_, c)| c.is_whitespace());
    let str_indices = s.char_indices();
    let mut span = Span::default();
    let mut tokens = Vec::new();

    for (pos, c) in str_indices {
        // We need to cut the parsing even in a middle of a token.
        if c == COMMENT_CHAR {
            if !whitespace && pos != 0 {
                span.end = pos;
                tokens.push(Token::new(&s[span.into_range()], span));
            }

            span.start = pos;
            span.end = s.len();
            tokens.push(Token::new_comment(span));
            break;
        }

        if whitespace && !c.is_whitespace() {
            span.start = pos;
            whitespace = !whitespace;
        } else if !whitespace && c.is_whitespace() {
            span.end = pos;
            tokens.push(Token::new(&s[span.into_range()], span));
            whitespace = !whitespace;
            span = Span::default();
        }
    }

    tokens
}

/* ---------- */

#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Comment { span: Span },
    Unknown { value: &'a str, span: Span },
}

impl<'a> Token<'a> {
    fn new(value: &'a str, span: Span) -> Self {
        match value {
            // NOTE: Comment created by this method wil return as `Unknown` lexemes.
            // Since comment should stop parsing and return the end of the line as a comment, the method `new_comment` should be used instead
            _ => Self::Unknown { value, span },
        }
    }

    fn new_comment(span: Span) -> Self {
        Self::Comment { span }
    }
}

/* ---------- */

/// Span of a token in a string.
///
/// The range is exclusive.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    /// Consumes `self` and returns a [`Range`].
    fn into_range(self) -> Range<usize> {
        Range {
            start: self.start,
            end: self.end,
        }
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ {}, {} }}", self.start, self.end)
    }
}

/* ---------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(test)]
    mod comment {
        use super::*;

        #[test]
        fn start_of_a_line() {
            const EXP: &[Token] = &[Token::Comment {
                span: Span { start: 0, end: 11 },
            }];
            const INPUT: &str = "# A comment";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }

        #[test]
        fn preceded_by_whitespaces() {
            const EXP: &[Token] = &[Token::Comment {
                span: Span { start: 1, end: 12 },
            }];
            const INPUT: &str = " # A comment";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }

        #[test]
        fn comment_in_a_middle_of_a_token() {
            const EXP: &[Token] = &[
                Token::Unknown {
                    value: "test",
                    span: Span { start: 0, end: 4 },
                },
                Token::Comment {
                    span: Span { start: 4, end: 15 },
                },
            ];
            const INPUT: &str = "test# A comment";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }
    }
}
