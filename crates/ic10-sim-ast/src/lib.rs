use std::range::Range;

/* ---------- */

/// Comment character.
const COMMENT_CHAR: char = '#';
/// Hexadecimal constant prefix.
const HEX_CONSTANT_PREFIX: char = '$';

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
            return tokens;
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

    if !whitespace {
        span.end = s.len();
        tokens.push(Token::new(&s[span.into_range()], span));
    }

    tokens
}

/* ---------- */

/// Enumeration of valid token type represented by their string and their span in some program's line.
#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    /// A label.
    Label { value: &'a str, span: Span },
    /// A numerical constant.
    ///
    /// Its value can hold a f64 value.
    Constant { value: f64, span: Span },
    /// A comment.
    Comment { span: Span },
    /// Some unknown token.
    Unknown { value: &'a str, span: Span },
    // TODO: register
    // TODO: device
    // TODO: identifier?
    // TODO: isntruction
}

impl<'a> Token<'a> {
    fn new(value: &'a str, span: Span) -> Self {
        match value {
            _ if value.ends_with(':') => {
                let value = &value[..value.len() - 1];
                Self::Label { value, span }
            }
            _ if value.starts_with(HEX_CONSTANT_PREFIX) => {
                let hex_value = &value[1..];
                let Ok(hex_value) = u64::from_str_radix(hex_value, 16) else {
                    // TODO: log some error?
                    return Self::Unknown { value, span };
                };

                Self::Constant {
                    value: hex_value as f64,
                    span,
                }
            }
            _ if value.chars().all(|c| c.is_ascii_digit() || c == '.') => {
                let Ok(value) = value.parse::<f64>() else {
                    // TODO: log some error?
                    return Self::Unknown { value, span };
                };

                Self::Constant { value, span }
            }
            _ if value.starts_with(COMMENT_CHAR) => {
                // TODO: warn log expliciting that this is most likely a fluke in the parsing fn that should have detected the comment character?
                Self::Comment { span }
            }
            _ => Self::Unknown { value, span },
        }
    }

    #[inline(always)]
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

    mod constant {
        use super::*;

        #[test]
        fn decimal() {
            const EXP: &[Token] = &[
                Token::Unknown {
                    value: "test",
                    span: Span { start: 0, end: 4 },
                },
                Token::Constant {
                    value: 1.23,
                    span: Span { start: 5, end: 9 },
                },
            ];
            const INPUT: &str = "test 1.23";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }

        #[test]
        fn hex() {
            const EXP: &[Token] = &[
                Token::Unknown {
                    value: "test",
                    span: Span { start: 0, end: 4 },
                },
                Token::Constant {
                    value: 291.,
                    span: Span { start: 5, end: 9 },
                },
            ];
            const INPUT: &str = "test $123";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }
    }

    mod label {
        use super::*;

        #[test]
        fn label() {
            const EXP: &[Token] = &[Token::Label {
                value: "test",
                span: Span { start: 0, end: 5 },
            }];
            const INPUT: &str = "test:";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }

        #[test]
        fn not_a_label() {
            const EXP: &[Token] = &[Token::Unknown {
                value: "test",
                span: Span { start: 0, end: 4 },
            }];
            const INPUT: &str = "test";

            let res = parse_tokens(INPUT);
            assert_eq!(res, EXP);
        }
    }
}
