// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Parser for MF2 messages, following `spec/message.abnf` of LDML 48.2.

use core::fmt;
use core::ops::Range;
use utf8_iter::ErrorReportingUtf8Chars;
use writeable::{LengthHint, Writeable};

/// A part of a message.
///
/// The events from an [`Event::ExpressionStart`] to the next [`Event::ExpressionEnd`]
/// describe one expression.
#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(crate) enum Event<'a> {
    /// The `.input` keyword. The expression that follows holds the declared variable.
    InputDeclaration,
    /// `.local $name =`. The expression that follows holds the value of the variable.
    LocalDeclaration(&'a str),
    /// A variable that `.match` selects on.
    Selector(&'a str),
    /// A key of a variant that is a literal.
    LiteralKey(Literal<'a>),
    /// The `*` key of a variant.
    CatchAllKey,
    /// The `{{` after the keys of a variant. The events of its pattern follow.
    VariantPattern,
    /// Text to output verbatim.
    Text(&'a str),
    /// The `{` that opens an expression.
    ExpressionStart,
    /// The operand of the expression.
    Operand(Value<'a>),
    /// The function of the expression, without its options.
    Function(Identifier<'a>),
    /// An option of the expression's function.
    OptionPair {
        name: Identifier<'a>,
        value: Value<'a>,
    },
    /// An attribute of the expression.
    Attribute {
        name: Identifier<'a>,
        value: Option<Literal<'a>>,
    },
    /// The `}` that closes an expression.
    ExpressionEnd,
}

/// The name of a function, option or attribute. Neither part contains bidi marks.
#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(crate) struct Identifier<'a> {
    pub(crate) namespace: Option<&'a str>,
    pub(crate) name: &'a str,
}

/// A literal or a variable.
#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(crate) enum Value<'a> {
    Literal(Literal<'a>),
    /// The name of a variable, without `$` and bidi marks.
    Variable(&'a str),
}

/// The value of a literal.
///
/// Quoted and unquoted literals with the same value are not distinguished.
/// The value is written with [`Writeable`], because an escape sequence makes it
/// differ from the source.
// Equality would compare the source, not the value, so it exists only for tests.
#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(crate) struct Literal<'a> {
    /// The source of an unquoted literal, or of a quoted literal between its `|`.
    /// Every backslash in it starts an escape sequence that the parser has checked.
    raw: &'a str,
}

impl Writeable for Literal<'_> {
    fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
        let mut rest = self.raw;
        while let Some((unescaped, escape)) = rest.split_once('\\') {
            sink.write_str(unescaped)?;
            // The escaped character stands for itself. Taking it here also keeps the
            // second backslash of `\\` from being read as the start of an escape.
            let mut chars = escape.chars();
            match chars.next() {
                Some(escaped) => sink.write_char(escaped)?,
                None => debug_assert!(false, "{:?} ends with a backslash", self.raw),
            }
            rest = chars.as_str();
        }
        sink.write_str(rest)
    }

    fn writeable_length_hint(&self) -> LengthHint {
        // An escape sequence is two bytes of the source and one byte of the value.
        LengthHint::between(self.raw.len().div_ceil(2), self.raw.len())
    }

    fn writeable_borrow(&self) -> Option<&str> {
        (!self.raw.contains('\\')).then_some(self.raw)
    }
}

writeable::impl_display_with_writeable!(Literal<'_>);

/// An error found while parsing a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ParseError {
    /// Byte offset of the offending input, or the source length for [`ParseErrorKind::Eof`].
    pub(crate) offset: usize,
    pub(crate) kind: ParseErrorKind,
}

/// The kind of a [`ParseError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseErrorKind {
    /// A character that is not allowed at this position.
    UnexpectedChar(char),
    /// A byte sequence that is not valid UTF-8.
    InvalidUtf8,
    /// The message ended before it was complete.
    Eof,
    /// Parsing reached syntax outside the supported subset.
    /// The remaining input has not been validated.
    Unsupported,
}

/// Yields the events of a message, each with the byte range of the source it came from.
///
/// The source does not need to be validated as UTF-8 beforehand: the parser validates
/// every byte it reads.
///
/// Events are yielded as the message is read, so an error invalidates the whole message,
/// including events yielded before it. Consumers must iterate to completion to validate
/// the message. After an error or the last event, `next` returns `None`.
pub(crate) struct Parser<'a> {
    source: &'a [u8],
    /// The unread end of `source`.
    rest: &'a [u8],
    section: Section,
    /// `None` outside of declarations and expressions.
    state: Option<State>,
}

/// The part of the message that the parser is in.
#[derive(Clone, Copy)]
enum Section {
    Start,
    /// The pattern of a simple message.
    SimplePattern,
    /// Before the body of a complex message.
    Declarations,
    QuotedPattern,
    /// After a selector.
    Selectors,
    /// After a key.
    Keys,
    VariantPattern,
    /// After the pattern of a variant.
    Variants,
    /// After the body of a complex message, or after an error.
    End,
}

/// Where the parser is in a declaration or expression, named after the last event it yielded.
#[derive(Clone, Copy)]
enum State {
    InputDeclaration,
    LocalDeclaration,
    /// After the `{` of an input declaration.
    InputExpressionStart,
    ExpressionStart,
    Operand,
    /// After a function or one of its options.
    Function,
    Attribute,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self {
            source,
            rest: source,
            section: Section::Start,
            state: None,
        }
    }

    /// Byte offset of the next unread byte.
    fn offset(&self) -> usize {
        self.source.len() - self.rest.len()
    }

    /// Decodes the next character, which stays unread until `Peek::consume` is called.
    fn peek(&mut self) -> Result<Option<Peek<'_, 'a>>, ParseError> {
        let mut chars = ErrorReportingUtf8Chars::new(self.rest);
        match chars.next() {
            None => Ok(None),
            Some(Ok(c)) => Ok(Some(Peek {
                c,
                rest: chars.as_slice(),
                parser: self,
            })),
            Some(Err(_)) => Err(self.invalid_utf8()),
        }
    }

    fn unexpected(&self, c: char) -> ParseError {
        ParseError {
            offset: self.offset(),
            kind: ParseErrorKind::UnexpectedChar(c),
        }
    }

    fn invalid_utf8(&self) -> ParseError {
        ParseError {
            offset: self.offset(),
            kind: ParseErrorKind::InvalidUtf8,
        }
    }

    fn eof(&self) -> ParseError {
        ParseError {
            offset: self.offset(),
            kind: ParseErrorKind::Eof,
        }
    }

    fn unsupported(&self) -> ParseError {
        ParseError {
            offset: self.offset(),
            kind: ParseErrorKind::Unsupported,
        }
    }

    /// Consumes the next character, which must be `expected`.
    fn expect_char(&mut self, expected: char) -> Result<(), ParseError> {
        match self.peek()? {
            Some(p) if p.c == expected => {
                p.consume();
                Ok(())
            }
            Some(p) => Err(p.unexpected()),
            None => Err(self.eof()),
        }
    }

    /// The error for the next character not being allowed, or for being at the end.
    fn unexpected_next(&mut self) -> ParseError {
        match self.peek() {
            Ok(Some(p)) => p.unexpected(),
            Ok(None) => self.eof(),
            Err(e) => e,
        }
    }

    fn next_event(&mut self) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        let Some(state) = self.state else {
            return match self.section {
                Section::Start => self.parse_message_start(),
                Section::Declarations => self.parse_declaration_or_body(),
                Section::SimplePattern | Section::QuotedPattern | Section::VariantPattern => {
                    self.parse_pattern_part()
                }
                Section::Selectors => self.parse_selector_or_key().map(Some),
                Section::Keys => self.parse_key_or_pattern().map(Some),
                Section::Variants => self.parse_variant_or_end(),
                Section::End => self.parse_message_end(),
            };
        };
        match state {
            State::InputDeclaration => {
                self.parse_declaration_expression(State::InputExpressionStart)
            }
            State::LocalDeclaration => self.parse_declaration_expression(State::ExpressionStart),
            State::InputExpressionStart => self.parse_input_variable(),
            State::ExpressionStart => self.parse_expression_start(),
            State::Operand | State::Function | State::Attribute => self.parse_expression_part(),
        }
        .map(Some)
    }

    // message         = simple-message / complex-message
    // simple-message  = o [simple-start pattern]
    // complex-message = o *(declaration o) complex-body o
    // simple-start-char excludes `.`, so a first non-whitespace `.` or `{{`
    // can only begin a complex-message.
    fn parse_message_start(&mut self) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        let start = self.rest;
        self.skip_o()?;
        if self.rest.starts_with(b".") || self.rest.starts_with(b"{{") {
            self.section = Section::Declarations;
            self.parse_declaration_or_body()
        } else {
            // The whitespace is part of the text of a simple message.
            self.rest = start;
            self.section = Section::SimplePattern;
            self.parse_pattern_part()
        }
    }

    // declaration       = input-declaration / local-declaration
    // input-declaration = input o variable-expression
    // complex-body      = quoted-pattern / matcher
    // quoted-pattern    = "{{" pattern "}}"
    // matcher           = match-statement s variant *(o variant)
    // match-statement   = match 1*(s selector)
    fn parse_declaration_or_body(
        &mut self,
    ) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        self.skip_o()?;
        let start = self.offset();
        let event = if let Some(rest) = self.rest.strip_prefix(b"{{") {
            self.rest = rest;
            self.section = Section::QuotedPattern;
            return self.parse_pattern_part();
        } else if let Some(rest) = self.rest.strip_prefix(b".input") {
            self.rest = rest;
            self.state = Some(State::InputDeclaration);
            Event::InputDeclaration
        } else if let Some(rest) = self.rest.strip_prefix(b".local") {
            self.rest = rest;
            self.parse_local_declaration()?
        } else if let Some(rest) = self.rest.strip_prefix(b".match") {
            self.rest = rest;
            self.expect_s()?;
            return self.parse_selector().map(Some);
        } else {
            return Err(self.unexpected_next());
        };
        Ok(Some((event, start..self.offset())))
    }

    // local-declaration = local s variable o "=" o expression
    // The keyword has been consumed. The expression is yielded as separate events.
    fn parse_local_declaration(&mut self) -> Result<Event<'a>, ParseError> {
        self.expect_s()?;
        self.expect_char('$')?;
        let name = self.parse_name()?;
        self.skip_o()?;
        self.expect_char('=')?;
        self.state = Some(State::LocalDeclaration);
        Ok(Event::LocalDeclaration(name))
    }

    // The `o "{"` before the expression of a declaration.
    fn parse_declaration_expression(
        &mut self,
        next: State,
    ) -> Result<(Event<'a>, Range<usize>), ParseError> {
        self.skip_o()?;
        let start = self.offset();
        self.expect_char('{')?;
        self.state = Some(next);
        Ok((Event::ExpressionStart, start..self.offset()))
    }

    // The `o variable` after the "{" of an input-declaration.
    fn parse_input_variable(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        self.skip_o()?;
        let start = self.offset();
        self.expect_char('$')?;
        let name = self.parse_name()?;
        self.state = Some(State::Operand);
        Ok((Event::Operand(Value::Variable(name)), start..self.offset()))
    }

    // selector = variable
    fn parse_selector(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        let start = self.offset();
        self.expect_char('$')?;
        let name = self.parse_name()?;
        self.section = Section::Selectors;
        Ok((Event::Selector(name), start..self.offset()))
    }

    // The `s selector` or `s key` after a selector.
    fn parse_selector_or_key(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        self.expect_s()?;
        match self.peek()? {
            Some(p) if p.c == '$' => self.parse_selector(),
            _ => self.parse_key(),
        }
    }

    // key = literal / "*"
    fn parse_key(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        let start = self.offset();
        let event = match self.peek()? {
            Some(p) if p.c == '*' => {
                p.consume();
                Event::CatchAllKey
            }
            _ => Event::LiteralKey(self.parse_literal()?),
        };
        self.section = Section::Keys;
        Ok((event, start..self.offset()))
    }

    // variant = key *(s key) o quoted-pattern
    // The `s key`, or the `o "{{"` of the quoted-pattern, after a key.
    fn parse_key_or_pattern(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        let saw_ws = self.skip_o()?;
        let start = self.offset();
        if let Some(rest) = self.rest.strip_prefix(b"{{") {
            self.rest = rest;
            self.section = Section::VariantPattern;
            Ok((Event::VariantPattern, start..self.offset()))
        } else if saw_ws {
            self.parse_key()
        } else {
            Err(self.unexpected_next())
        }
    }

    // The `o variant` after a variant, or the `o` after the last one.
    fn parse_variant_or_end(&mut self) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        self.skip_o()?;
        if self.rest.is_empty() {
            return Ok(None);
        }
        self.parse_key().map(Some)
    }

    // The `o` after the body of a complex-message.
    fn parse_message_end(&mut self) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        self.skip_o()?;
        match self.peek()? {
            Some(p) => Err(p.unexpected()),
            None => Ok(None),
        }
    }

    // pattern = *(text-char / escaped-char / placeholder)
    // One run of text-char, one escaped-char, or the "{" of a placeholder.
    fn parse_pattern_part(&mut self) -> Result<Option<(Event<'a>, Range<usize>)>, ParseError> {
        let quoted = !matches!(self.section, Section::SimplePattern);
        let start = self.offset();
        let event = match self.rest {
            [] if quoted => return Err(self.eof()),
            [] => return Ok(None),
            [b'}', b'}', rest @ ..] if quoted => {
                self.rest = rest;
                return if matches!(self.section, Section::VariantPattern) {
                    self.section = Section::Variants;
                    self.parse_variant_or_end()
                } else {
                    self.section = Section::End;
                    self.parse_message_end()
                };
            }
            [b'\\', rest @ ..] => {
                self.rest = rest;
                Event::Text(self.parse_escaped_char()?)
            }
            [b'{', rest @ ..] => {
                self.rest = rest;
                self.state = Some(State::ExpressionStart);
                Event::ExpressionStart
            }
            [b @ (b'}' | b'\0'), ..] => return Err(self.unexpected(char::from(*b))),
            _ => self.parse_text()?,
        };
        Ok(Some((event, start..self.offset())))
    }

    // A run of text-char.
    fn parse_text(&mut self) -> Result<Event<'a>, ParseError> {
        let start = self.offset();
        // The bytes that end a run are ASCII, and UTF-8 never uses ASCII bytes inside
        // a multi-byte character, so the end of the run can be found without decoding.
        let len = self
            .rest
            .iter()
            .position(|&b| matches!(b, b'\\' | b'{' | b'}' | b'\0'))
            .unwrap_or(self.rest.len());
        let (run, rest) = self.rest.split_at_checked(len).unwrap_or_else(|| {
            debug_assert!(false, "a run of {len} bytes with {} left", self.rest.len());
            // Consuming everything guarantees that parsing still terminates.
            (self.rest, &[])
        });
        self.rest = rest;
        let text = core::str::from_utf8(run).map_err(|e| ParseError {
            offset: start + e.valid_up_to(),
            kind: ParseErrorKind::InvalidUtf8,
        })?;
        Ok(Event::Text(text))
    }

    // escaped-char = backslash ( backslash / "{" / "|" / "}" )
    // The backslash has been consumed. Returns the escaped character.
    fn parse_escaped_char(&mut self) -> Result<&'static str, ParseError> {
        let Some(p) = self.peek()? else {
            return Err(self.eof());
        };
        let escaped = match p.c {
            '\\' => "\\",
            '{' => "{",
            '|' => "|",
            '}' => "}",
            _ => return Err(p.unexpected()),
        };
        p.consume();
        Ok(escaped)
    }

    // literal-expression  = "{" o literal [s function] *(s attribute) o "}"
    // variable-expression = "{" o variable [s function] *(s attribute) o "}"
    // function-expression = "{" o function *(s attribute) o "}"
    // The `o literal`, `o variable` or `o function` after the "{".
    fn parse_expression_start(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        let in_pattern = !matches!(self.section, Section::Declarations);
        self.skip_o()?;
        let start = self.offset();
        let event = match self.peek()? {
            Some(p) if p.c == ':' => {
                p.consume();
                self.parse_function()?
            }
            // The start of markup, which only a pattern can contain.
            Some(p) if in_pattern && matches!(p.c, '#' | '/') => return Err(self.unsupported()),
            _ => {
                let operand = self.parse_value()?;
                self.state = Some(State::Operand);
                Event::Operand(operand)
            }
        };
        Ok((event, start..self.offset()))
    }

    // What can follow in an expression:
    // after an operand,             [s function] *(s attribute) o "}"
    // after a function or option,   *(s option) *(s attribute) o "}"
    // after an attribute,           *(s attribute) o "}"
    fn parse_expression_part(&mut self) -> Result<(Event<'a>, Range<usize>), ParseError> {
        let state = self.state;
        // s = *bidi ws o, so bidi marks alone do not separate the parts.
        let saw_ws = self.skip_o()?;
        let start = self.offset();
        let Some(p) = self.peek()? else {
            return Err(self.eof());
        };
        let event = match (p.c, state) {
            ('}', _) => {
                p.consume();
                self.state = None;
                Event::ExpressionEnd
            }
            (':', Some(State::Operand)) if saw_ws => {
                p.consume();
                self.parse_function()?
            }
            ('@', _) if saw_ws => {
                p.consume();
                self.parse_attribute()?
            }
            (_, Some(State::Function)) if saw_ws => self.parse_option()?,
            _ => return Err(p.unexpected()),
        };
        Ok((event, start..self.offset()))
    }

    // function = ":" identifier *(s option)
    // The ":" has been consumed. The options are yielded as separate events.
    fn parse_function(&mut self) -> Result<Event<'a>, ParseError> {
        let name = self.parse_identifier()?;
        self.state = Some(State::Function);
        Ok(Event::Function(name))
    }

    // option = identifier o "=" o (literal / variable)
    fn parse_option(&mut self) -> Result<Event<'a>, ParseError> {
        let name = self.parse_identifier()?;
        self.skip_o()?;
        self.expect_char('=')?;
        self.skip_o()?;
        let value = self.parse_value()?;
        Ok(Event::OptionPair { name, value })
    }

    // attribute = "@" identifier [o "=" o literal]
    // The "@" has been consumed.
    fn parse_attribute(&mut self) -> Result<Event<'a>, ParseError> {
        let name = self.parse_identifier()?;
        // Without a "=", the whitespace after the identifier is not part of the
        // attribute: it may be the `s` that the next attribute requires.
        let after_name = self.rest;
        self.skip_o()?;
        let value = match self.peek()? {
            Some(p) if p.c == '=' => {
                p.consume();
                self.skip_o()?;
                Some(self.parse_literal()?)
            }
            _ => {
                self.rest = after_name;
                None
            }
        };
        self.state = Some(State::Attribute);
        Ok(Event::Attribute { name, value })
    }

    // identifier = [namespace ":"] name
    // namespace  = name
    fn parse_identifier(&mut self) -> Result<Identifier<'a>, ParseError> {
        let name = self.parse_name()?;
        match self.peek()? {
            Some(p) if p.c == ':' => {
                p.consume();
                Ok(Identifier {
                    namespace: Some(name),
                    name: self.parse_name()?,
                })
            }
            _ => Ok(Identifier {
                namespace: None,
                name,
            }),
        }
    }

    // literal / variable
    fn parse_value(&mut self) -> Result<Value<'a>, ParseError> {
        match self.peek()? {
            Some(p) if p.c == '$' => {
                p.consume();
                Ok(Value::Variable(self.parse_name()?))
            }
            _ => Ok(Value::Literal(self.parse_literal()?)),
        }
    }

    // literal = quoted-literal / unquoted-literal
    fn parse_literal(&mut self) -> Result<Literal<'a>, ParseError> {
        match self.peek()? {
            Some(p) if p.c == '|' => {
                p.consume();
                self.parse_quoted_literal()
            }
            _ => self.parse_unquoted_literal(),
        }
    }

    // quoted-literal = "|" *(quoted-char / escaped-char) "|"
    // The opening "|" has been consumed.
    fn parse_quoted_literal(&mut self) -> Result<Literal<'a>, ParseError> {
        let start = self.rest;
        let len = loop {
            let len = start.len() - self.rest.len();
            let Some(p) = self.peek()? else {
                return Err(self.eof());
            };
            match p.c {
                '|' => {
                    p.consume();
                    break len;
                }
                '\\' => {
                    p.consume();
                    self.parse_escaped_char()?;
                }
                '\0' => return Err(p.unexpected()),
                _ => p.consume(),
            }
        };
        Ok(Literal {
            raw: Self::decoded(start, len),
        })
    }

    // unquoted-literal = 1*name-char
    fn parse_unquoted_literal(&mut self) -> Result<Literal<'a>, ParseError> {
        let start = self.rest;
        match self.peek()? {
            Some(p) if is_name_char(p.c) => p.consume(),
            Some(p) => return Err(p.unexpected()),
            None => return Err(self.eof()),
        }
        while let Some(p) = self.peek()?.filter(|p| is_name_char(p.c)) {
            p.consume();
        }
        Ok(Literal {
            raw: Self::decoded(start, start.len() - self.rest.len()),
        })
    }

    // name = [bidi] name-start *name-char [bidi]
    // Returns the name without the bidi marks.
    fn parse_name(&mut self) -> Result<&'a str, ParseError> {
        if let Some(p) = self.peek()?.filter(|p| is_bidi(p.c)) {
            p.consume();
        }
        let start = self.rest;
        match self.peek()? {
            Some(p) if is_name_start(p.c) => p.consume(),
            Some(p) => return Err(p.unexpected()),
            None => return Err(self.eof()),
        }
        while let Some(p) = self.peek()?.filter(|p| is_name_char(p.c)) {
            p.consume();
        }
        let name = Self::decoded(start, start.len() - self.rest.len());
        if let Some(p) = self.peek()?.filter(|p| is_bidi(p.c)) {
            p.consume();
        }
        Ok(name)
    }

    /// The first `len` bytes of `input` as text. They must be whole characters
    /// that `peek` has decoded.
    fn decoded(input: &'a [u8], len: usize) -> &'a str {
        input
            .get(..len)
            .and_then(|bytes| core::str::from_utf8(bytes).ok())
            .unwrap_or_else(|| {
                debug_assert!(false, "{len} bytes of {input:?} are not decoded characters");
                ""
            })
    }

    // s = *bidi ws o
    fn expect_s(&mut self) -> Result<(), ParseError> {
        if self.skip_o()? {
            Ok(())
        } else {
            Err(self.unexpected_next())
        }
    }

    // o = *(ws / bidi)
    // Returns whether any ws was skipped.
    fn skip_o(&mut self) -> Result<bool, ParseError> {
        let mut saw_ws = false;
        while let Some(p) = self.peek()? {
            if is_ws(p.c) {
                saw_ws = true;
            } else if !is_bidi(p.c) {
                break;
            }
            p.consume();
        }
        Ok(saw_ws)
    }
}

/// A decoded character that the parser has not consumed yet.
struct Peek<'p, 'a> {
    parser: &'p mut Parser<'a>,
    c: char,
    /// The input after `c`.
    rest: &'a [u8],
}

impl Peek<'_, '_> {
    /// Advances the parser past the character.
    fn consume(self) {
        self.parser.rest = self.rest;
    }

    /// The error for the character not being allowed at this position.
    fn unexpected(self) -> ParseError {
        self.parser.unexpected(self.c)
    }
}

impl<'a> Iterator for Parser<'a> {
    type Item = Result<(Event<'a>, Range<usize>), ParseError>;

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.next_event().transpose();
        if let Some(Err(_)) = result {
            self.rest = &[];
            self.section = Section::End;
            self.state = None;
        }
        result
    }
}

// ws = SP / HTAB / CR / LF / %x3000
fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n' | '\u{3000}')
}

// bidi = %x061C / %x200E / %x200F / %x2066-2069
fn is_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2066}'..='\u{2069}'
    )
}

// name-start
fn is_name_start(c: char) -> bool {
    match c {
        'a'..='z'
        | 'A'..='Z'
        | '+'
        | '_'
        | '\u{A1}'..='\u{61B}'
        | '\u{61D}'..='\u{167F}'
        | '\u{1681}'..='\u{1FFF}'
        | '\u{200B}'..='\u{200D}'
        | '\u{2010}'..='\u{2027}'
        | '\u{2030}'..='\u{205E}'
        | '\u{2060}'..='\u{2065}'
        | '\u{206A}'..='\u{2FFF}'
        | '\u{3001}'..='\u{D7FF}'
        | '\u{E000}'..='\u{FDCF}'
        | '\u{FDF0}'..='\u{FFFD}' => true,
        // %x10000-1FFFD through %x100000-10FFFD: every supplementary plane
        // except its last two code points, which are noncharacters.
        '\u{10000}'.. => u32::from(c) & 0xFFFF < 0xFFFE,
        _ => false,
    }
}

// name-char = name-start / DIGIT / "-" / "."
fn is_name_char(c: char) -> bool {
    is_name_start(c) || matches!(c, '0'..='9' | '-' | '.')
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::*;
    use ParseErrorKind::*;
    use writeable::assert_writeable_eq;

    type Events<'a> = Vec<(Event<'a>, Range<usize>)>;

    fn parse(source: &str) -> Result<Events<'_>, ParseError> {
        Parser::new(source.as_bytes()).collect()
    }

    fn error(offset: usize, kind: ParseErrorKind) -> Result<Events<'static>, ParseError> {
        Err(ParseError { offset, kind })
    }

    fn var(name: &str) -> Event<'_> {
        Operand(Value::Variable(name))
    }

    fn lit(raw: &str) -> Event<'_> {
        Operand(literal(raw))
    }

    fn literal(raw: &str) -> Value<'_> {
        Value::Literal(Literal { raw })
    }

    /// An identifier written as `name` or `namespace:name`.
    fn id(identifier: &str) -> Identifier<'_> {
        match identifier.split_once(':') {
            Some((namespace, name)) => Identifier {
                namespace: Some(namespace),
                name,
            },
            None => Identifier {
                namespace: None,
                name: identifier,
            },
        }
    }

    fn function(name: &str) -> Event<'_> {
        Function(id(name))
    }

    fn option<'a>(name: &'a str, value: Value<'a>) -> Event<'a> {
        let name = id(name);
        OptionPair { name, value }
    }

    fn attribute<'a>(name: &'a str, value: Option<&'a str>) -> Event<'a> {
        let name = id(name);
        let value = value.map(|raw| Literal { raw });
        Attribute { name, value }
    }

    /// The events of a message that is a single expression without whitespace,
    /// whose operand is `len` bytes long in the source.
    fn expression(operand: Event<'_>, len: usize) -> Events<'_> {
        vec![
            (ExpressionStart, 0..1),
            (operand, 1..len + 1),
            (ExpressionEnd, len + 1..len + 2),
        ]
    }

    /// The events of a message that is a single expression,
    /// with the given parts between the `{` and the `}` at offset `close`.
    fn expression_of(parts: Events<'_>, close: usize) -> Events<'_> {
        let mut events = vec![(ExpressionStart, 0..1)];
        events.extend(parts);
        events.push((ExpressionEnd, close..close + 1));
        events
    }

    /// The events of an expression without whitespace that has only an operand.
    fn expr(operand: Event<'_>, span: Range<usize>) -> Events<'_> {
        vec![
            (ExpressionStart, span.start..span.start + 1),
            (operand, span.start + 1..span.end - 1),
            (ExpressionEnd, span.end - 1..span.end),
        ]
    }

    fn input(offset: usize) -> Events<'static> {
        vec![(InputDeclaration, offset..offset + 6)]
    }

    fn local(name: &str, span: Range<usize>) -> Events<'_> {
        vec![(LocalDeclaration(name), span)]
    }

    fn key(raw: &str) -> Event<'_> {
        LiteralKey(Literal { raw })
    }

    fn text(text: &str, span: Range<usize>) -> Events<'_> {
        vec![(Text(text), span)]
    }

    #[test]
    fn empty_message() {
        assert_eq!(parse(""), Ok(vec![]));
    }

    #[test]
    fn text_and_variable() {
        assert_eq!(
            parse("Hello {$name}!"),
            Ok(vec![
                (Text("Hello "), 0..6),
                (ExpressionStart, 6..7),
                (var("name"), 7..12),
                (ExpressionEnd, 12..13),
                (Text("!"), 13..14),
            ])
        );
    }

    #[test]
    fn adjacent_expressions() {
        assert_eq!(
            parse("{$a}{|b|}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("a"), 1..3),
                (ExpressionEnd, 3..4),
                (ExpressionStart, 4..5),
                (lit("b"), 5..8),
                (ExpressionEnd, 8..9),
            ])
        );
    }

    #[test]
    fn escapes_are_separate_text_events() {
        assert_eq!(
            parse("a\\\\b\\{c\\|d\\}"),
            Ok(vec![
                (Text("a"), 0..1),
                (Text("\\"), 1..3),
                (Text("b"), 3..4),
                (Text("{"), 4..6),
                (Text("c"), 6..7),
                (Text("|"), 7..9),
                (Text("d"), 9..10),
                (Text("}"), 10..12),
            ])
        );
    }

    #[test]
    fn invalid_escape() {
        assert_eq!(parse("\\a"), error(1, UnexpectedChar('a')));
    }

    #[test]
    fn trailing_backslash() {
        assert_eq!(parse("ab\\"), error(3, Eof));
    }

    #[test]
    fn pipe_in_text_is_text() {
        assert_eq!(parse("a|b|"), Ok(vec![(Text("a|b|"), 0..4)]));
    }

    #[test]
    fn non_ascii_text_and_name() {
        assert_eq!(
            parse("こんにちは {$名前}"),
            Ok(vec![
                (Text("こんにちは "), 0..16),
                (ExpressionStart, 16..17),
                (var("名前"), 17..24),
                (ExpressionEnd, 24..25),
            ])
        );
    }

    #[test]
    fn whitespace_and_bidi_inside_braces() {
        assert_eq!(
            parse("{ \u{2066}$x\u{2069}\t}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 5..10),
                (ExpressionEnd, 11..12),
            ])
        );
        assert_eq!(
            parse("{\u{3000}|a|\r\n}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (lit("a"), 4..7),
                (ExpressionEnd, 9..10),
            ])
        );
    }

    #[test]
    fn bidi_marks_around_name() {
        assert_eq!(
            parse("{$\u{200E}x\u{200F}}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 1..9),
                (ExpressionEnd, 9..10),
            ])
        );
    }

    #[test]
    fn multiple_bidi_marks_after_name() {
        // The name takes one mark; the rest is whitespace before the `}`.
        assert_eq!(
            parse("{$x\u{200E}\u{200F}\u{2069}}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 1..6),
                (ExpressionEnd, 12..13),
            ])
        );
    }

    #[test]
    fn two_bidi_marks_after_dollar() {
        assert_eq!(
            parse("{$\u{200E}\u{200E}x}"),
            error(5, UnexpectedChar('\u{200E}'))
        );
    }

    #[test]
    fn leading_and_trailing_whitespace_is_text() {
        assert_eq!(
            parse("  hello\u{3000}"),
            Ok(vec![(Text("  hello\u{3000}"), 0..10)])
        );
    }

    #[test]
    fn whitespace_only_message() {
        assert_eq!(parse(" \t"), Ok(vec![(Text(" \t"), 0..2)]));
    }

    #[test]
    fn quoted_pattern_keeps_only_inner_whitespace() {
        assert_eq!(
            parse("\t\u{200E}{{ a\n}}\u{2069} "),
            Ok(vec![(Text(" a\n"), 6..9)])
        );
    }

    #[test]
    fn escapes_in_quoted_pattern() {
        assert_eq!(parse("{{\\}}}"), Ok(vec![(Text("}"), 2..4)]));
    }

    #[test]
    fn unclosed_quoted_pattern() {
        assert_eq!(parse("{{a"), error(3, Eof));
        assert_eq!(parse("{{{$x}"), error(6, Eof));
        assert_eq!(parse("{{a}b}}"), error(3, UnexpectedChar('}')));
        assert_eq!(parse("{{a}\u{200E}}"), error(3, UnexpectedChar('}')));
    }

    #[test]
    fn quoted_pattern_inside_quoted_pattern() {
        assert_eq!(parse("{{a{{b}}}}"), error(4, UnexpectedChar('{')));
    }

    #[test]
    fn content_after_quoted_pattern() {
        assert_eq!(parse("{{}}{{}}"), error(4, UnexpectedChar('{')));
        assert_eq!(parse("{{}} .input {$x}"), error(5, UnexpectedChar('.')));
    }

    #[test]
    fn input_declaration_with_function_and_attribute() {
        assert_eq!(
            parse(".input { $x :f k=v @a } {{}}"),
            Ok(vec![
                (InputDeclaration, 0..6),
                (ExpressionStart, 7..8),
                (var("x"), 9..11),
                (function("f"), 12..14),
                (option("k", literal("v")), 15..18),
                (attribute("a", None), 19..21),
                (ExpressionEnd, 22..23),
            ])
        );
    }

    #[test]
    fn input_declaration_requires_variable() {
        assert_eq!(parse(".input {42} {{}}"), error(8, UnexpectedChar('4')));
        assert_eq!(parse(".input {:f} {{}}"), error(8, UnexpectedChar(':')));
        assert_eq!(parse(".input {} {{}}"), error(8, UnexpectedChar('}')));
        assert_eq!(parse(".input $x {{}}"), error(7, UnexpectedChar('$')));
        assert_eq!(parse(".input {{}}"), error(8, UnexpectedChar('{')));
    }

    #[test]
    fn local_declaration_with_function_expression() {
        assert_eq!(
            parse(".local $x\u{200F}={:f}{{}}"),
            Ok(vec![
                (LocalDeclaration("x"), 0..13),
                (ExpressionStart, 13..14),
                (function("f"), 14..16),
                (ExpressionEnd, 16..17),
            ])
        );
    }

    #[test]
    fn local_declaration_requires_whitespace() {
        assert_eq!(parse(".local$x={1}{{}}"), error(6, UnexpectedChar('$')));
        assert_eq!(
            parse(".local\u{200E}$x={1}{{}}"),
            error(9, UnexpectedChar('$'))
        );
    }

    #[test]
    fn incomplete_declarations() {
        for source in [
            ".input",
            ".input {",
            ".input {$x",
            ".local",
            ".local ",
            ".local $",
            ".local $x",
            ".local $x =",
            ".local $x = {",
            ".local $x = {1",
            ".local $x = {1} ",
        ] {
            assert_eq!(parse(source), error(source.len(), Eof), "{source:?}");
        }
    }

    #[test]
    fn declaration_followed_by_pattern_without_quotes() {
        assert_eq!(parse(".input {$x} a"), error(12, UnexpectedChar('a')));
        assert_eq!(parse(".input {$x} {a}"), error(12, UnexpectedChar('{')));
    }

    #[test]
    fn unknown_keywords() {
        assert_eq!(parse(".Input {$x} {{}}"), error(0, UnexpectedChar('.')));
        assert_eq!(parse(".inputs {$x} {{}}"), error(6, UnexpectedChar('s')));
        assert_eq!(
            parse(".input {$x} .foo {{}}"),
            error(12, UnexpectedChar('.'))
        );
    }

    #[test]
    fn selectors_and_keys() {
        assert_eq!(
            parse(".match $\u{200E}x\u{200F} $名 |a b| 名{{}}"),
            Ok(vec![
                (Selector("x"), 7..15),
                (Selector("名"), 16..20),
                (key("a b"), 21..26),
                (key("名"), 27..30),
                (VariantPattern, 30..32),
            ])
        );
    }

    #[test]
    fn two_variants_differ_from_two_keys() {
        assert_eq!(
            parse(".match $x 1 {{}}*{{a}}"),
            Ok(vec![
                (Selector("x"), 7..9),
                (key("1"), 10..11),
                (VariantPattern, 12..14),
                (CatchAllKey, 16..17),
                (VariantPattern, 17..19),
                (Text("a"), 19..20),
            ])
        );
        assert_eq!(
            parse(".match $x 1 *{{a}}"),
            Ok(vec![
                (Selector("x"), 7..9),
                (key("1"), 10..11),
                (CatchAllKey, 12..13),
                (VariantPattern, 13..15),
                (Text("a"), 15..16),
            ])
        );
    }

    #[test]
    fn quoted_star_is_a_literal_key() {
        assert_eq!(
            parse(".match $x |*|{{}}"),
            Ok(vec![
                (Selector("x"), 7..9),
                (key("*"), 10..13),
                (VariantPattern, 13..15),
            ])
        );
    }

    #[test]
    fn matcher_requires_whitespace() {
        assert_eq!(parse(".matcher $x * {{}}"), error(6, UnexpectedChar('e')));
        assert_eq!(
            parse(".match\u{200E}$x * {{}}"),
            error(9, UnexpectedChar('$'))
        );
        assert_eq!(
            parse(".match $x |a|\u{200E}* {{}}"),
            error(16, UnexpectedChar('*'))
        );
    }

    #[test]
    fn incomplete_matchers() {
        for source in [
            ".match",
            ".match ",
            ".match $",
            ".match $x",
            ".match $x ",
            ".match $x *",
            ".match $x * ",
            ".match $x * {{",
            ".match $x * {{}} a",
            ".match $x * {{}} a ",
        ] {
            assert_eq!(parse(source), error(source.len(), Eof), "{source:?}");
        }
    }

    #[test]
    fn variant_without_key() {
        assert_eq!(parse(".match $x {{a}}"), error(10, UnexpectedChar('{')));
        assert_eq!(
            parse(".match $x * {{a}} {{b}}"),
            error(18, UnexpectedChar('{'))
        );
    }

    #[test]
    fn variant_pattern_without_quotes() {
        assert_eq!(parse(".match $x * {a}"), error(12, UnexpectedChar('{')));
    }

    #[test]
    fn declaration_after_matcher() {
        // `.local` is a key here.
        assert_eq!(
            parse(".match $x * {{a}} .local $y = {1} {{}}"),
            error(25, UnexpectedChar('$'))
        );
    }

    #[test]
    fn dot_after_first_char_is_text() {
        assert_eq!(parse("a.b"), Ok(vec![(Text("a.b"), 0..3)]));
        assert_eq!(
            parse("{$x}."),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 1..3),
                (ExpressionEnd, 3..4),
                (Text("."), 4..5),
            ])
        );
    }

    #[test]
    fn double_brace_after_start() {
        assert_eq!(parse("x {{"), error(3, UnexpectedChar('{')));
    }

    #[test]
    fn unclosed_expression() {
        assert_eq!(parse("hi {"), error(4, Eof));
        assert_eq!(parse("{$x"), error(3, Eof));
        assert_eq!(parse("{|a|"), error(4, Eof));
        assert_eq!(parse("{42 "), error(4, Eof));
        assert_eq!(parse("{:f"), error(3, Eof));
        assert_eq!(parse("{$x :f k=v"), error(10, Eof));
        assert_eq!(parse("{$x @a "), error(7, Eof));
    }

    #[test]
    fn stray_close_brace() {
        assert_eq!(parse("a}b"), error(1, UnexpectedChar('}')));
    }

    #[test]
    fn empty_expression() {
        assert_eq!(parse("{}"), error(1, UnexpectedChar('}')));
        assert_eq!(parse("{ }"), error(2, UnexpectedChar('}')));
    }

    #[test]
    fn invalid_names() {
        assert_eq!(parse("{$}"), error(2, UnexpectedChar('}')));
        assert_eq!(parse("{$ x}"), error(2, UnexpectedChar(' ')));
        assert_eq!(parse("{$x!}"), error(3, UnexpectedChar('!')));
        assert_eq!(parse("{^}"), error(1, UnexpectedChar('^')));
    }

    #[test]
    fn name_start_boundaries() {
        for name in ["+", "_", "\u{A1}", "\u{10FFFD}"] {
            let source = format!("{{${name}}}");
            assert_eq!(
                parse(&source),
                Ok(expression(var(name), name.len() + 1)),
                "{source:?}"
            );
        }
        for c in ['1', '-', '.', '\u{A0}', '\u{2028}', '\u{FDD0}', '\u{1FFFE}'] {
            let source = format!("{{${c}}}");
            assert_eq!(parse(&source), error(2, UnexpectedChar(c)), "{source:?}");
        }
    }

    #[test]
    fn name_char_continuation() {
        assert_eq!(parse("{$a1.-}"), Ok(expression(var("a1.-"), 5)));
        assert_eq!(parse("{$a\u{FFFE}}"), error(3, UnexpectedChar('\u{FFFE}')));
    }

    #[test]
    fn quoted_literal() {
        assert_eq!(parse("{|hi|}"), Ok(expression(lit("hi"), 4)));
    }

    #[test]
    fn empty_quoted_literal() {
        assert_eq!(parse("{||}"), Ok(expression(lit(""), 2)));
    }

    #[test]
    fn quoted_literal_keeps_syntax_characters_and_whitespace() {
        assert_eq!(
            parse("{|a {b}\n$c :d @e|}"),
            Ok(expression(lit("a {b}\n$c :d @e"), 16))
        );
    }

    #[test]
    fn non_ascii_quoted_literal() {
        assert_eq!(parse("{|名前|}"), Ok(expression(lit("名前"), 8)));
    }

    #[test]
    fn quoted_literal_keeps_bidi_marks() {
        // Unlike around a name, bidi marks inside the `|` are part of the value.
        assert_eq!(
            parse("{|\u{200E}a\u{200F}|}"),
            Ok(expression(lit("\u{200E}a\u{200F}"), 9))
        );
    }

    #[test]
    fn quoted_literal_with_escapes_keeps_its_source() {
        assert_eq!(
            parse("{|a\\\\b\\|c\\{d\\}|}"),
            Ok(expression(lit("a\\\\b\\|c\\{d\\}"), 14))
        );
    }

    #[test]
    fn literal_value_drops_escaping_backslashes() {
        assert_writeable_eq!(
            Literal {
                raw: "a\\\\b\\|c\\{d\\}"
            },
            "a\\b|c{d}"
        );
        assert_writeable_eq!(Literal { raw: "\\\\\\\\" }, "\\\\");
        assert_writeable_eq!(Literal { raw: "\\|" }, "|");
    }

    #[test]
    fn literal_value_with_multi_byte_text_and_escapes() {
        assert_writeable_eq!(Literal { raw: "名前\\|a" }, "名前|a");
        assert_writeable_eq!(Literal { raw: "\\{名\\}" }, "{名}");
    }

    #[test]
    fn parsed_literal_has_unescaped_value() {
        let mut parser = Parser::new(b"{|a\\|b|}");
        assert_eq!(parser.next(), Some(Ok((ExpressionStart, 0..1))));
        let Some(Ok((Operand(Value::Literal(literal)), span))) = parser.next() else {
            panic!("expected a literal operand");
        };
        assert_eq!(span, 1..7);
        assert_writeable_eq!(literal, "a|b");
    }

    #[test]
    fn literal_value_is_borrowed_without_escapes() {
        assert_eq!(Literal { raw: "a {b}" }.writeable_borrow(), Some("a {b}"));
        assert_eq!(Literal { raw: "" }.writeable_borrow(), Some(""));
        assert_eq!(Literal { raw: "a\\|b" }.writeable_borrow(), None);
    }

    #[test]
    fn invalid_escape_in_quoted_literal() {
        assert_eq!(parse("{|a\\x|}"), error(4, UnexpectedChar('x')));
    }

    #[test]
    fn unclosed_quoted_literal() {
        assert_eq!(parse("{|a"), error(3, Eof));
        assert_eq!(parse("{|a\\"), error(4, Eof));
        // The escaped `|` does not close the literal.
        assert_eq!(parse("{|a\\|}"), error(6, Eof));
    }

    #[test]
    fn nul_in_quoted_literal() {
        assert_eq!(parse("{|a\0|}"), error(3, UnexpectedChar('\0')));
    }

    #[test]
    fn unquoted_literals() {
        for raw in ["42", "-1.5", "a.b-c", "+", "0E-1", "名前", "\u{B7}"] {
            let source = format!("{{{raw}}}");
            assert_eq!(
                parse(&source),
                Ok(expression(lit(raw), raw.len())),
                "{source:?}"
            );
        }
    }

    #[test]
    fn unquoted_literal_ends_at_first_other_char() {
        assert_eq!(parse("{4 2}"), error(3, UnexpectedChar('2')));
        assert_eq!(parse("{42|x|}"), error(3, UnexpectedChar('|')));
        assert_eq!(parse("{a$b}"), error(2, UnexpectedChar('$')));
        assert_eq!(parse("{|a|b}"), error(4, UnexpectedChar('b')));
    }

    #[test]
    fn nul_in_text() {
        assert_eq!(parse("a\0b"), error(1, UnexpectedChar('\0')));
    }

    #[test]
    fn invalid_utf8() {
        for (source, offset) in [
            // Not a UTF-8 byte, in text.
            (&b"a\xFFb"[..], 1),
            // A character cut off by the end of the message.
            (b"ab\xE3\x81", 2),
            // An overlong encoding of `/`.
            (b"\xC0\xAF", 0),
            // An encoded surrogate.
            (b"\xED\xA0\x80", 0),
            // In leading whitespace, inside an expression, in a name and after a backslash.
            (b" \xFF", 1),
            (b"{\xFF$x}", 1),
            (b"{$x\xFF}", 3),
            (b"\\\xFF", 1),
            // In a quoted literal, after a backslash in it, and in an unquoted literal.
            (b"{|a\xFF|}", 3),
            (b"{|\\\xFF|}", 3),
            (b"{4\xFF}", 2),
            // In an identifier, in an option value and after an attribute.
            (b"{:f\xFF}", 3),
            (b"{:f k=\xFF}", 6),
            (b"{$x @a \xFF}", 7),
            // After a keyword, in a quoted pattern and after it.
            (b".local\xFF", 6),
            (b"{{a\xFF}}", 3),
            (b"{{}}\xFF", 4),
            // After `.match`, a selector, a key and a variant.
            (b".match\xFF", 6),
            (b".match $x \xFF", 10),
            (b".match $x *\xFF", 11),
            (b".match $x *{{}}\xFF", 15),
        ] {
            assert_eq!(
                Parser::new(source).collect::<Result<Events, _>>(),
                error(offset, InvalidUtf8),
                "{source:?}"
            );
        }
    }

    #[test]
    fn function_after_quoted_literal() {
        assert_eq!(
            parse("{|a| :f}"),
            Ok(expression_of(
                vec![(lit("a"), 1..4), (function("f"), 5..7)],
                7
            ))
        );
    }

    #[test]
    fn bidi_marks_in_identifier() {
        assert_eq!(
            parse("{:\u{200E}ns\u{200F}:\u{200E}f\u{200F}}"),
            Ok(expression_of(vec![(function("ns:f"), 1..18)], 18))
        );
    }

    #[test]
    fn non_ascii_identifiers() {
        assert_eq!(
            parse("{:名前 キー=値}"),
            Ok(expression_of(
                vec![
                    (function("名前"), 1..8),
                    (option("キー", literal("値")), 9..19)
                ],
                19
            ))
        );
    }

    #[test]
    fn invalid_identifiers() {
        assert_eq!(parse("{:}"), error(2, UnexpectedChar('}')));
        assert_eq!(parse("{: f}"), error(2, UnexpectedChar(' ')));
        assert_eq!(parse("{:1}"), error(2, UnexpectedChar('1')));
        assert_eq!(parse("{::f}"), error(2, UnexpectedChar(':')));
        assert_eq!(parse("{:f:}"), error(4, UnexpectedChar('}')));
        assert_eq!(parse("{:f::g}"), error(4, UnexpectedChar(':')));
        assert_eq!(parse("{:a:b:c}"), error(5, UnexpectedChar(':')));
    }

    #[test]
    fn second_function() {
        assert_eq!(parse("{:f :g}"), error(4, UnexpectedChar(':')));
        assert_eq!(parse("{$x :f :g}"), error(7, UnexpectedChar(':')));
    }

    #[test]
    fn option_with_quoted_literal_or_variable() {
        let options = vec![
            (function("f"), 1..3),
            (option("a", literal("b c")), 4..11),
            (option("d", Value::Variable("x")), 12..16),
        ];
        assert_eq!(parse("{:f a=|b c| d=$x}"), Ok(expression_of(options, 16)));
    }

    #[test]
    fn whitespace_and_bidi_around_option_equals() {
        assert_eq!(
            parse("{:f k \u{200E}=\t v}"),
            Ok(expression_of(
                vec![(function("f"), 1..3), (option("k", literal("v")), 4..13)],
                13
            ))
        );
    }

    #[test]
    fn option_requires_whitespace() {
        assert_eq!(parse("{:f k=|a|l=w}"), error(9, UnexpectedChar('l')));
        assert_eq!(parse("{:f\u{200E}k=v}"), error(6, UnexpectedChar('k')));
    }

    #[test]
    fn option_without_equals_or_value() {
        assert_eq!(parse("{:f k}"), error(5, UnexpectedChar('}')));
        assert_eq!(parse("{:f k v}"), error(6, UnexpectedChar('v')));
        assert_eq!(parse("{:f k=}"), error(6, UnexpectedChar('}')));
        assert_eq!(parse("{:f k"), error(5, Eof));
        assert_eq!(parse("{:f k="), error(6, Eof));
    }

    #[test]
    fn option_without_function() {
        assert_eq!(parse("{$x k=v}"), error(4, UnexpectedChar('k')));
        assert_eq!(parse("{42 k=v}"), error(4, UnexpectedChar('k')));
    }

    #[test]
    fn whitespace_and_bidi_around_attribute_equals() {
        assert_eq!(
            parse("{$x @a \u{200E}=\t 1}"),
            Ok(expression_of(
                vec![(var("x"), 1..3), (attribute("a", Some("1")), 4..14)],
                14
            ))
        );
    }

    #[test]
    fn whitespace_after_attribute_without_value_is_not_in_its_span() {
        assert_eq!(
            parse("{$x @a \u{200E}}"),
            Ok(expression_of(
                vec![(var("x"), 1..3), (attribute("a", None), 4..6)],
                10
            ))
        );
    }

    #[test]
    fn attributes_after_function_and_option() {
        let parts = vec![
            (var("x"), 1..3),
            (function("f"), 4..6),
            (option("k", literal("v")), 7..10),
            (attribute("a", None), 11..13),
            (attribute("ns:b", Some("1")), 14..21),
        ];
        assert_eq!(
            parse("{$x :f k=v @a @ns:b=1}"),
            Ok(expression_of(parts, 21))
        );
    }

    #[test]
    fn duplicate_attributes_are_yielded() {
        let parts = vec![
            (function("f"), 1..3),
            (attribute("a", None), 4..6),
            (attribute("a", Some("1")), 7..11),
        ];
        assert_eq!(parse("{:f @a @a=1}"), Ok(expression_of(parts, 11)));
    }

    #[test]
    fn attribute_value_must_be_a_literal() {
        assert_eq!(parse("{$x @a=$y}"), error(7, UnexpectedChar('$')));
        assert_eq!(parse("{$x @a=@b}"), error(7, UnexpectedChar('@')));
        assert_eq!(parse("{$x @a=}"), error(7, UnexpectedChar('}')));
        assert_eq!(parse("{$x @a="), error(7, Eof));
    }

    #[test]
    fn attribute_requires_whitespace() {
        assert_eq!(parse("{$x@a}"), error(3, UnexpectedChar('@')));
        assert_eq!(parse("{:f@a}"), error(3, UnexpectedChar('@')));
        assert_eq!(parse("{$x @a@b}"), error(6, UnexpectedChar('@')));
        assert_eq!(parse("{$x @a=1@b}"), error(8, UnexpectedChar('@')));
    }

    #[test]
    fn only_attributes_after_an_attribute() {
        assert_eq!(parse("{:f @a k=v}"), error(7, UnexpectedChar('k')));
        assert_eq!(parse("{$x @a :f}"), error(7, UnexpectedChar(':')));
    }

    #[test]
    fn attribute_without_operand_or_function() {
        assert_eq!(parse("{@a}"), error(1, UnexpectedChar('@')));
        assert_eq!(parse("{ @a }"), error(2, UnexpectedChar('@')));
    }

    #[test]
    fn markup_is_unsupported() {
        for (source, offset) in [
            ("{#b}", 1),
            ("{/b}", 1),
            ("{ #b}", 2),
            ("{{{#b}}}", 3),
            (".match $x *{{{#b}}}", 14),
        ] {
            assert_eq!(parse(source), error(offset, Unsupported), "{source:?}");
        }
    }

    #[test]
    fn markup_in_declaration() {
        assert_eq!(parse(".input {#b} {{}}"), error(8, UnexpectedChar('#')));
        assert_eq!(
            parse(".local $x = {#b} {{}}"),
            error(13, UnexpectedChar('#'))
        );
    }

    #[test]
    fn bidi_only_is_not_required_whitespace() {
        assert_eq!(parse("{$x:fn}"), error(3, UnexpectedChar(':')));
        assert_eq!(parse("{$x\u{200E}:fn}"), error(6, UnexpectedChar(':')));
        assert_eq!(parse("{$x\u{200E}@a}"), error(6, UnexpectedChar('@')));
        assert_eq!(parse("{|a|\u{200E}:fn}"), error(7, UnexpectedChar(':')));
    }

    #[test]
    fn error_after_valid_prefix() {
        let mut parser = Parser::new(b"Hello {$name} }");
        assert_eq!(parser.next(), Some(Ok((Text("Hello "), 0..6))));
        assert_eq!(parser.next(), Some(Ok((ExpressionStart, 6..7))));
        assert_eq!(parser.next(), Some(Ok((var("name"), 7..12))));
        assert_eq!(parser.next(), Some(Ok((ExpressionEnd, 12..13))));
        assert_eq!(parser.next(), Some(Ok((Text(" "), 13..14))));
        assert_eq!(
            parser.next(),
            Some(Err(ParseError {
                offset: 14,
                kind: UnexpectedChar('}')
            }))
        );
        assert_eq!(parser.next(), None);
        assert_eq!(parser.next(), None);
    }

    #[test]
    fn error_inside_expression() {
        let mut parser = Parser::new(b"{$x !}");
        assert_eq!(parser.next(), Some(Ok((ExpressionStart, 0..1))));
        assert_eq!(parser.next(), Some(Ok((var("x"), 1..3))));
        assert_eq!(
            parser.next(),
            Some(Err(ParseError {
                offset: 4,
                kind: UnexpectedChar('!')
            }))
        );
        assert_eq!(parser.next(), None);
        assert_eq!(parser.next(), None);
    }

    #[test]
    fn unclosed_quoted_pattern_is_reported_once() {
        let mut parser = Parser::new(b"{{");
        assert_eq!(
            parser.next(),
            Some(Err(ParseError {
                offset: 2,
                kind: Eof
            }))
        );
        assert_eq!(parser.next(), None);
        assert_eq!(parser.next(), None);
    }

    #[test]
    fn none_after_end() {
        for source in [&b"a"[..], b"{{a}} "] {
            let mut parser = Parser::new(source);
            assert!(parser.next().is_some());
            assert_eq!(parser.next(), None);
            assert_eq!(parser.next(), None);
        }
    }

    // Fixtures from unicode-org/message-format-wg at tag LDML48.2,
    // commit 7f142fb4f1f5ea6ab1eb34ce2b87e918ca9fd331, test/tests/syntax.json and bidi.json.
    // Only fixtures within the supported subset are included.
    #[test]
    fn conformance_valid() {
        assert_eq!(parse(""), Ok(vec![]));
        assert_eq!(parse("a"), Ok(vec![(Text("a"), 0..1)]));
        assert_eq!(parse("hello"), Ok(vec![(Text("hello"), 0..5)]));
        assert_eq!(parse("\\\\"), Ok(vec![(Text("\\"), 0..2)]));
        assert_eq!(
            parse("\u{A} hello\u{9}"),
            Ok(vec![(Text("\n hello\t"), 0..8)])
        );
        assert_eq!(
            parse("hello {world}"),
            Ok(vec![
                (Text("hello "), 0..6),
                (ExpressionStart, 6..7),
                (lit("world"), 7..12),
                (ExpressionEnd, 12..13),
            ])
        );
        assert_eq!(
            parse("hello {|world|}"),
            Ok(vec![
                (Text("hello "), 0..6),
                (ExpressionStart, 6..7),
                (lit("world"), 7..14),
                (ExpressionEnd, 14..15),
            ])
        );
        assert_eq!(
            parse("hello {$place}"),
            Ok(vec![
                (Text("hello "), 0..6),
                (ExpressionStart, 6..7),
                (var("place"), 7..13),
                (ExpressionEnd, 13..14),
            ])
        );
        assert_eq!(
            parse("hello {$place-.}"),
            Ok(vec![
                (Text("hello "), 0..6),
                (ExpressionStart, 6..7),
                (var("place-."), 7..15),
                (ExpressionEnd, 15..16),
            ])
        );
        assert_eq!(parse("{$x}"), Ok(expression(var("x"), 2)));
        assert_eq!(
            parse("{ $x}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 2..4),
                (ExpressionEnd, 4..5),
            ])
        );
        assert_eq!(
            parse("{$x }"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("x"), 1..3),
                (ExpressionEnd, 4..5),
            ])
        );
        for raw in ["a", "0", "-0", "11", "0.12", "0e1", "0E-1", "+", "-", "🥔"] {
            let source = format!("{{{raw}}}");
            assert_eq!(
                parse(&source),
                Ok(expression(lit(raw), raw.len())),
                "{source:?}"
            );
        }
        assert_eq!(
            parse("hello { world\t\n}"),
            Ok(vec![
                (Text("hello "), 0..6),
                (ExpressionStart, 6..7),
                (lit("world"), 8..13),
                (ExpressionEnd, 15..16),
            ])
        );
        assert_eq!(parse("{||}"), Ok(expression(lit(""), 2)));
        assert_eq!(parse("{|a|}"), Ok(expression(lit("a"), 3)));
        assert_eq!(parse("{|\\\\|}"), Ok(expression(lit("\\\\"), 4)));
        assert_eq!(
            parse("{|a\\\\\\{\\|\\}|}"),
            Ok(expression(lit("a\\\\\\{\\|\\}"), 11))
        );
        assert_eq!(
            parse("{$one} and {$two}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (var("one"), 1..5),
                (ExpressionEnd, 5..6),
                (Text(" and "), 6..11),
                (ExpressionStart, 11..12),
                (var("two"), 12..16),
                (ExpressionEnd, 16..17),
            ])
        );
        assert_eq!(
            parse("  \u{61C} Hello world!"),
            Ok(vec![(Text("  \u{61C} Hello world!"), 0..17)])
        );
        assert_eq!(
            parse("{\u{200E} hello \u{200F}}"),
            Ok(vec![
                (ExpressionStart, 0..1),
                (lit("hello"), 5..10),
                (ExpressionEnd, 14..15),
            ])
        );
    }

    // Fixtures from unicode-org/message-format-wg at tag LDML48.2,
    // commit 7f142fb4f1f5ea6ab1eb34ce2b87e918ca9fd331, test/tests/syntax.json and bidi.json.
    #[test]
    fn conformance_valid_expressions() {
        #[rustfmt::skip]
        let fixtures = [
            ("{a :f}", vec![(lit("a"), 1..2), (function("f"), 3..5)], 5),
            ("{a :u:f}", vec![(lit("a"), 1..2), (function("u:f"), 3..7)], 7),
            ("{$x :f}", vec![(var("x"), 1..3), (function("f"), 4..6)], 6),
            ("{$x :u:f}", vec![(var("x"), 1..3), (function("u:f"), 4..8)], 8),
            ("{:u:f}", vec![(function("u:f"), 1..5)], 5),
            ("{:f}", vec![(function("f"), 1..3)], 3),
            ("{ :f}", vec![(function("f"), 2..4)], 4),
            ("{:f }", vec![(function("f"), 1..3)], 4),
            ("{a @c}", vec![(lit("a"), 1..2), (attribute("c", None), 3..5)], 5),
            ("{$x @c}", vec![(var("x"), 1..3), (attribute("c", None), 4..6)], 6),
            ("{:f @c}", vec![(function("f"), 1..3), (attribute("c", None), 4..6)], 6),
            ("{:f k=v}", vec![(function("f"), 1..3), (option("k", literal("v")), 4..7)], 7),
            ("{:f k =v}", vec![(function("f"), 1..3), (option("k", literal("v")), 4..8)], 8),
            ("{:f k= v}", vec![(function("f"), 1..3), (option("k", literal("v")), 4..8)], 8),
            ("{:f k = v}", vec![(function("f"), 1..3), (option("k", literal("v")), 4..9)], 9),
            ("{a @c=d}", vec![(lit("a"), 1..2), (attribute("c", Some("d")), 3..7)], 7),
            ("{a @c =d}", vec![(lit("a"), 1..2), (attribute("c", Some("d")), 3..8)], 8),
            ("{a @c= d}", vec![(lit("a"), 1..2), (attribute("c", Some("d")), 3..8)], 8),
            ("{a @c = d}", vec![(lit("a"), 1..2), (attribute("c", Some("d")), 3..9)], 9),
            (
                "{42 @foo=|bar|}",
                vec![(lit("42"), 1..3), (attribute("foo", Some("bar")), 4..14)],
                14,
            ),
            (
                "{42 @foo @bar=13}",
                vec![
                    (lit("42"), 1..3),
                    (attribute("foo", None), 4..8),
                    (attribute("bar", Some("13")), 9..16),
                ],
                16,
            ),
            (
                "{1 \u{200E} :number \u{200F}}",
                vec![(lit("1"), 1..2), (function("number"), 7..14)],
                18,
            ),
            (
                "{1 :number minimumFractionDigits\u{200F}=\u{200E}1 }",
                vec![
                    (lit("1"), 1..2),
                    (function("number"), 3..10),
                    (option("minimumFractionDigits", literal("1")), 11..40),
                ],
                41,
            ),
            (
                "{1 :number @locale\u{200F}=\u{200E}en }",
                vec![
                    (lit("1"), 1..2),
                    (function("number"), 3..10),
                    (attribute("locale", Some("en")), 11..27),
                ],
                28,
            ),
        ];
        for (source, parts, close) in fixtures {
            assert_eq!(parse(source), Ok(expression_of(parts, close)), "{source:?}");
        }
    }

    // Fixtures from test/tests/syntax.json and bidi.json at the same commit.
    // Those about the normalization of names are left out: the parser does not normalize.
    #[test]
    fn conformance_valid_declarations_and_quoted_patterns() {
        #[rustfmt::skip]
        let fixtures = [
            ("{{}}", vec![]),
            (".input{$x}{{}}", vec![input(0), expr(var("x"), 6..10)]),
            ("\t.input{$x}{{}}\n", vec![input(1), expr(var("x"), 7..11)]),
            (
                ".input{$x}.input{$y}{{}}",
                vec![
                    input(0), expr(var("x"), 6..10), input(10), expr(var("y"), 16..20),
                ],
            ),
            (
                ".input{$x} .input{$y}{{}}",
                vec![
                    input(0), expr(var("x"), 6..10), input(11), expr(var("y"), 17..21),
                ],
            ),
            ("  {{}}  ", vec![]),
            (
                ".local $x ={a}.input{$y}{{}}",
                vec![
                    local("x", 0..11), expr(lit("a"), 11..14), input(14), expr(var("y"), 20..24),
                ],
            ),
            (".input {$x}{{}}", vec![input(0), expr(var("x"), 7..11)]),
            (".local $x ={a}{{}}", vec![local("x", 0..11), expr(lit("a"), 11..14)]),
            (".local $x= {a}{{}}", vec![local("x", 0..10), expr(lit("a"), 11..14)]),
            (".local $x = {a}{{}}", vec![local("x", 0..11), expr(lit("a"), 12..15)]),
            ("{{.input {$x}}}", vec![text(".input ", 2..9), expr(var("x"), 9..13)]),
            ("{{ .local $x = {$y}}}", vec![text(" .local $x = ", 2..15), expr(var("y"), 15..19)]),
            (
                ".local $foo = {bar} {{bar {$foo}}}",
                vec![
                    local("foo", 0..13), expr(lit("bar"), 14..19), text("bar ", 22..26),
                    expr(var("foo"), 26..32),
                ],
            ),
            (
                ".local $foo = {|bar|} {{bar {$foo}}}",
                vec![
                    local("foo", 0..13), expr(lit("bar"), 14..21), text("bar ", 24..28),
                    expr(var("foo"), 28..34),
                ],
            ),
            (
                ".local $foo = {$bar} {{bar {$foo}}}",
                vec![
                    local("foo", 0..13), expr(var("bar"), 14..20), text("bar ", 23..27),
                    expr(var("foo"), 27..33),
                ],
            ),
            (
                ".local $foo = {$baz} .local $bar = {$foo} {{bar {$bar}}}",
                vec![
                    local("foo", 0..13), expr(var("baz"), 14..20), local("bar", 21..34),
                    expr(var("foo"), 35..41), text("bar ", 44..48), expr(var("bar"), 48..54),
                ],
            ),
            (
                ".input {$foo} {{bar {$foo}}}",
                vec![
                    input(0), expr(var("foo"), 7..13), text("bar ", 16..20),
                    expr(var("foo"), 20..26),
                ],
            ),
            (
                ".input {$foo} .local $bar = {$foo} {{bar {$bar}}}",
                vec![
                    input(0), expr(var("foo"), 7..13), local("bar", 14..27),
                    expr(var("foo"), 28..34), text("bar ", 37..41), expr(var("bar"), 41..47),
                ],
            ),
            (
                ".local $x = {42} .local $y = {$x} {{{$x} {$y}}}",
                vec![
                    local("x", 0..11), expr(lit("42"), 12..16), local("y", 17..28),
                    expr(var("x"), 29..33), expr(var("x"), 36..40), text(" ", 40..41),
                    expr(var("y"), 41..45),
                ],
            ),
            ("{{trailing whitespace}} \n", vec![text("trailing whitespace", 2..21)]),
            (
                "\u{200E} .local $x = {1} {{ {$x}}}",
                vec![
                    local("x", 4..15), expr(lit("1"), 16..19), text(" ", 22..23),
                    expr(var("x"), 23..27),
                ],
            ),
            (
                ".local $x = {1} \u{200F} {{ {$x}}}",
                vec![
                    local("x", 0..11), expr(lit("1"), 12..15), text(" ", 22..23),
                    expr(var("x"), 23..27),
                ],
            ),
            (
                ".local $x = {1} {{ {$x}}} \u{2066}",
                vec![
                    local("x", 0..11), expr(lit("1"), 12..15), text(" ", 18..19),
                    expr(var("x"), 19..23),
                ],
            ),
            (
                ".input \u{2067} {$x :number} {{hello}}",
                vec![
                    input(0),
                    vec![
                        (ExpressionStart, 11..12), (var("x"), 12..14),
                        (function("number"), 15..22), (ExpressionEnd, 22..23),
                    ],
                    text("hello", 26..31),
                ],
            ),
            (
                ".local $x \u{2068} = \u{2069} {1} {{hello}}",
                vec![
                    local("x", 0..15), expr(lit("1"), 20..23), text("hello", 26..31),
                ],
            ),
            (
                ".local \u{2067} $x = {1} {{hello}}",
                vec![
                    local("x", 0..15), expr(lit("1"), 16..19), text("hello", 22..27),
                ],
            ),
            (
                ".local\u{2067} $x = {1} {{hello}}",
                vec![
                    local("x", 0..14), expr(lit("1"), 15..18), text("hello", 21..26),
                ],
            ),
            ("\u{2067} {{hello}}", vec![text("hello", 6..11)]),
            (
                ".local $x = {1} {{ {\u{200E} $x \u{200F}} }}",
                vec![
                    local("x", 0..11), expr(lit("1"), 12..15), text(" ", 18..19),
                    vec![(ExpressionStart, 19..20), (var("x"), 24..26), (ExpressionEnd, 30..31)],
                    text(" ", 31..32),
                ],
            ),
            (
                ".local $\u{61C}foo = {1} {{ {$\u{61C}foo} }}",
                vec![
                    local("foo", 0..15), expr(lit("1"), 16..19), text(" ", 22..23),
                    expr(var("foo"), 23..31), text(" ", 31..32),
                ],
            ),
            (
                ".local $\u{200E}foo\u{200F} = {3} {{{$\u{200E}foo\u{200F}}}}",
                vec![
                    local("foo", 0..19), expr(lit("3"), 20..23), expr(var("foo"), 26..38),
                ],
            ),
            (
                ".local $foo = {4} {{{$\u{200E}foo\u{200F}}}}",
                vec![
                    local("foo", 0..13), expr(lit("4"), 14..17), expr(var("foo"), 20..32),
                ],
            ),
            (
                ".local $\u{200E}foo\u{200F} = {5} {{{$foo}}}",
                vec![
                    local("foo", 0..19), expr(lit("5"), 20..23), expr(var("foo"), 26..32),
                ],
            ),
        ];
        for (source, parts) in fixtures {
            let expected: Events = parts.into_iter().flatten().collect();
            assert_eq!(parse(source), Ok(expected), "{source:?}");
        }
    }

    // Fixtures from test/tests/syntax.json and bidi.json at the same commit.
    #[test]
    fn conformance_valid_matchers() {
        #[rustfmt::skip]
        let fixtures = [
            (
                ".local $a={a :f}.match $a a{{}}*{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16), (Selector("a"), 23..25),
                    (key("a"), 26..27), (VariantPattern, 27..29), (CatchAllKey, 31..32),
                    (VariantPattern, 32..34),
                ],
            ),
            (
                ".local $a={a :f}.local $b={b :f}.match $a $b a b{{}}* *{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16),
                    (LocalDeclaration("b"), 16..26), (ExpressionStart, 26..27), (lit("b"), 27..28),
                    (function("f"), 29..31), (ExpressionEnd, 31..32), (Selector("a"), 39..41),
                    (Selector("b"), 42..44), (key("a"), 45..46), (key("b"), 47..48),
                    (VariantPattern, 48..50), (CatchAllKey, 52..53), (CatchAllKey, 54..55),
                    (VariantPattern, 55..57),
                ],
            ),
            (
                ".local $a={a :f}.match $a a{{}}b{{}}*{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16), (Selector("a"), 23..25),
                    (key("a"), 26..27), (VariantPattern, 27..29), (key("b"), 31..32),
                    (VariantPattern, 32..34), (CatchAllKey, 36..37), (VariantPattern, 37..39),
                ],
            ),
            (
                ".local $a={a :f}.match $a a {{}}*{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16), (Selector("a"), 23..25),
                    (key("a"), 26..27), (VariantPattern, 28..30), (CatchAllKey, 32..33),
                    (VariantPattern, 33..35),
                ],
            ),
            (
                ".local $a={a :f}.local $b={b :f}.match $a $b a b {{}}* *{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16),
                    (LocalDeclaration("b"), 16..26), (ExpressionStart, 26..27), (lit("b"), 27..28),
                    (function("f"), 29..31), (ExpressionEnd, 31..32), (Selector("a"), 39..41),
                    (Selector("b"), 42..44), (key("a"), 45..46), (key("b"), 47..48),
                    (VariantPattern, 49..51), (CatchAllKey, 53..54), (CatchAllKey, 55..56),
                    (VariantPattern, 56..58),
                ],
            ),
            (
                ".local $a={a :f}.match $a *{{}}",
                vec![
                    (LocalDeclaration("a"), 0..10), (ExpressionStart, 10..11), (lit("a"), 11..12),
                    (function("f"), 13..15), (ExpressionEnd, 15..16), (Selector("a"), 23..25),
                    (CatchAllKey, 26..27), (VariantPattern, 27..29),
                ],
            ),
            (
                ".local $x = {1 :number}\n.match $x\n1 {{one}}\n\u{61C} * {{other}}",
                vec![
                    (LocalDeclaration("x"), 0..11), (ExpressionStart, 12..13), (lit("1"), 13..14),
                    (function("number"), 15..22), (ExpressionEnd, 22..23), (Selector("x"), 31..33),
                    (key("1"), 34..35), (VariantPattern, 36..38), (Text("one"), 38..41),
                    (CatchAllKey, 47..48), (VariantPattern, 49..51), (Text("other"), 51..56),
                ],
            ),
            (
                ".local $x = {1 :number}.match $x \u{61C}1 {{one}}* {{other}}",
                vec![
                    (LocalDeclaration("x"), 0..11), (ExpressionStart, 12..13), (lit("1"), 13..14),
                    (function("number"), 15..22), (ExpressionEnd, 22..23), (Selector("x"), 30..32),
                    (key("1"), 35..36), (VariantPattern, 37..39), (Text("one"), 39..42),
                    (CatchAllKey, 44..45), (VariantPattern, 46..48), (Text("other"), 48..53),
                ],
            ),
            (
                ".local $x = {1 :number} .local $y = {$x :number}.match $x $y\n1 \u{200E} 1 {{one}}* * {{other}}",
                vec![
                    (LocalDeclaration("x"), 0..11), (ExpressionStart, 12..13), (lit("1"), 13..14),
                    (function("number"), 15..22), (ExpressionEnd, 22..23),
                    (LocalDeclaration("y"), 24..35), (ExpressionStart, 36..37), (var("x"), 37..39),
                    (function("number"), 40..47), (ExpressionEnd, 47..48), (Selector("x"), 55..57),
                    (Selector("y"), 58..60), (key("1"), 61..62), (key("1"), 67..68),
                    (VariantPattern, 69..71), (Text("one"), 71..74), (CatchAllKey, 76..77),
                    (CatchAllKey, 78..79), (VariantPattern, 80..82), (Text("other"), 82..87),
                ],
            ),
            (
                ".local $x = {1 :number} .local $y = {$x :number}.match $x $y\n1\u{200E} 1 {{one}}* * {{other}}",
                vec![
                    (LocalDeclaration("x"), 0..11), (ExpressionStart, 12..13), (lit("1"), 13..14),
                    (function("number"), 15..22), (ExpressionEnd, 22..23),
                    (LocalDeclaration("y"), 24..35), (ExpressionStart, 36..37), (var("x"), 37..39),
                    (function("number"), 40..47), (ExpressionEnd, 47..48), (Selector("x"), 55..57),
                    (Selector("y"), 58..60), (key("1"), 61..62), (key("1"), 66..67),
                    (VariantPattern, 68..70), (Text("one"), 70..73), (CatchAllKey, 75..76),
                    (CatchAllKey, 77..78), (VariantPattern, 79..81), (Text("other"), 81..86),
                ],
            ),
        ];
        for (source, expected) in fixtures {
            assert_eq!(parse(source), Ok(expected), "{source:?}");
        }
    }

    // Fixtures from test/tests/data-model-errors.json at the same commit.
    #[test]
    fn invalid_matchers_are_not_a_syntax_error() {
        for source in [
            ".input {$foo :x} .match $foo * * {{foo}}",
            ".input {$foo :x} .input {$bar :x} .match $foo $bar * {{foo}}",
            ".input {$foo :x} .match $foo 1 {{_}}",
            ".input {$foo :x} .match $foo other {{_}}",
            ".input {$foo :x} .input {$bar :x} .match $foo $bar * 1 {{_}} 1 * {{_}}",
            ".input {$foo} .match $foo one {{one}} * {{other}}",
            ".local $foo = {$bar} .match $foo one {{one}} * {{other}}",
            ".input {$bar} .local $foo = {$bar} .match $foo one {{one}} * {{other}}",
            ".input {$var :string} .match $var * {{The first default}} * {{The second default}}",
            ".input {$x :string} .input {$y :string} .match $x $y * foo {{The first foo variant}} bar * {{The bar variant}} * |foo| {{The second foo variant}} * * {{The default variant}}",
            ".local $star = {star :string} .match $star |*| {{Literal star}} * {{The default}}",
        ] {
            assert!(parse(source).is_ok(), "{source:?}");
        }
    }

    // Fixtures from test/tests/data-model-errors.json at the same commit.
    #[test]
    fn duplicate_declarations_are_not_a_syntax_error() {
        for source in [
            ".input {$foo} .input {$foo} {{_}}",
            ".input {$foo} .local $foo = {42} {{_}}",
            ".local $foo = {42} .input {$foo} {{_}}",
            ".local $foo = {:unknown} .local $foo = {42} {{_}}",
            ".local $foo = {$bar} .local $bar = {42} {{_}}",
            ".local $foo = {$foo} {{_}}",
            ".local $foo = {$bar} .local $bar = {$baz} {{_}}",
            ".local $foo = {$bar :func} .local $bar = {$baz} {{_}}",
            ".local $foo = {42 :func opt=$foo} {{_}}",
            ".local $foo = {42 :func opt=$bar} .local $bar = {42} {{_}}",
        ] {
            assert!(parse(source).is_ok(), "{source:?}");
        }
    }

    // A fixture from test/tests/data-model-errors.json at the same commit.
    // Duplicate option names are for the data model to reject.
    #[test]
    fn duplicate_option_names_are_not_a_syntax_error() {
        assert_eq!(
            parse("bad {:placeholder option=x option=x}"),
            Ok(vec![
                (Text("bad "), 0..4),
                (ExpressionStart, 4..5),
                (function("placeholder"), 5..17),
                (option("option", literal("x")), 18..26),
                (option("option", literal("x")), 27..35),
                (ExpressionEnd, 35..36),
            ])
        );
    }

    // Fixtures from unicode-org/message-format-wg at tag LDML48.2,
    // commit 7f142fb4f1f5ea6ab1eb34ce2b87e918ca9fd331, test/tests/syntax-errors.json.
    // Only fixtures whose error lies within the supported subset are included,
    // so each one is diagnosed as a syntax error rather than `Unsupported`.
    #[test]
    fn conformance_syntax_errors() {
        for (source, offset, kind) in [
            ("{", 1, Eof),
            ("}", 0, UnexpectedChar('}')),
            ("{}", 1, UnexpectedChar('}')),
            ("{|foo| #markup}", 7, UnexpectedChar('#')),
            ("empty { } placeholder", 8, UnexpectedChar('}')),
            ("missing space {42:func}", 17, UnexpectedChar(':')),
            ("missing space {|foo|:func}", 20, UnexpectedChar(':')),
            ("missing space {|foo|@bar}", 20, UnexpectedChar('@')),
            ("missing space {+reserved@bar}", 24, UnexpectedChar('@')),
            ("missing space {&private@bar}", 15, UnexpectedChar('&')),
            ("bad {\\u0000placeholder}", 5, UnexpectedChar('\\')),
            ("bad {$placeholder option}", 18, UnexpectedChar('o')),
            ("no {placeholder end", 16, UnexpectedChar('e')),
            ("no {$placeholder end", 17, UnexpectedChar('e')),
            ("no {|placeholder| end", 18, UnexpectedChar('e')),
            ("no {|literal} end", 17, Eof),
            ("no {|literal or placeholder end", 31, Eof),
            ("{^}", 1, UnexpectedChar('^')),
            ("{!}", 1, UnexpectedChar('!')),
            ("{%}", 1, UnexpectedChar('%')),
            ("{*}", 1, UnexpectedChar('*')),
            ("{<}", 1, UnexpectedChar('<')),
            ("{>}", 1, UnexpectedChar('>')),
            ("{?}", 1, UnexpectedChar('?')),
            ("{~}", 1, UnexpectedChar('~')),
            ("{&}", 1, UnexpectedChar('&')),
            ("{\u{FDD0}}", 1, UnexpectedChar('\u{FDD0}')),
            ("{\u{FFFE}}", 1, UnexpectedChar('\u{FFFE}')),
            ("{!|a|}", 1, UnexpectedChar('!')),
            ("foo {&private}", 5, UnexpectedChar('&')),
            ("hello {|4.2| %number}", 13, UnexpectedChar('%')),
            ("hello {|foo| !number}", 13, UnexpectedChar('!')),
            ("hello {?number}", 7, UnexpectedChar('?')),
            ("hello {$foo ~xyzz }", 12, UnexpectedChar('~')),
            ("hello {$x   <xyzz   }", 12, UnexpectedChar('<')),
            ("{  !xyzz   }", 3, UnexpectedChar('!')),
            ("missing space {:func@bar}", 20, UnexpectedChar('@')),
            ("missing space {:func @bar@baz}", 25, UnexpectedChar('@')),
            ("missing space {:func @bar=42@baz}", 28, UnexpectedChar('@')),
            ("bad {:} placeholder", 6, UnexpectedChar('}')),
            (
                "no-equal {|42| :number minimumFractionDigits 2}",
                45,
                UnexpectedChar('2'),
            ),
            ("bad {:placeholder option=}", 25, UnexpectedChar('}')),
            ("bad {:placeholder option value}", 25, UnexpectedChar('v')),
            ("bad {:placeholder option:value}", 30, UnexpectedChar('}')),
            ("bad {:placeholder option}", 24, UnexpectedChar('}')),
            ("bad {:placeholder:}", 18, UnexpectedChar('}')),
            ("bad {::placeholder}", 6, UnexpectedChar(':')),
            ("bad {:placeholder::foo}", 18, UnexpectedChar(':')),
            ("bad {:placeholder option:=x}", 25, UnexpectedChar('=')),
            ("bad {:placeholder :option=x}", 18, UnexpectedChar(':')),
            ("bad {:placeholder option::x=y}", 25, UnexpectedChar(':')),
            ("bad {:placeholder @attribute=}", 29, UnexpectedChar('}')),
            (
                "bad {:placeholder @attribute=@foo}",
                29,
                UnexpectedChar('@'),
            ),
            (
                "bad {:placeholder @attribute=$foo}",
                29,
                UnexpectedChar('$'),
            ),
            ("{ @misplaced = attribute }", 2, UnexpectedChar('@')),
            ("no {:placeholder end", 20, Eof),
            ("foo {?reserved @a @b=c}", 5, UnexpectedChar('?')),
            (".", 0, UnexpectedChar('.')),
            ("{{", 2, Eof),
            ("{{}", 2, UnexpectedChar('}')),
            ("{{}}}", 4, UnexpectedChar('}')),
            ("{{missing end brace}", 19, UnexpectedChar('}')),
            ("{{missing end braces", 20, Eof),
            ("{{missing end {$braces", 22, Eof),
            ("{{extra}} content", 10, UnexpectedChar('c')),
            (".local bar = {|foo|} {{_}}", 7, UnexpectedChar('b')),
            (".local #bar = {|foo|} {{_}}", 7, UnexpectedChar('#')),
            (".local $bar {|foo|} {{_}}", 12, UnexpectedChar('{')),
            (".local $bar = |foo| {{_}}", 14, UnexpectedChar('|')),
            (".n{a}{{}}", 0, UnexpectedChar('.')),
            (".n .{a}{{}}", 0, UnexpectedChar('.')),
            (".n. {a}{{}}", 0, UnexpectedChar('.')),
            (".n.{a}{b}{{}}", 0, UnexpectedChar('.')),
            (".foo {42} {{bar}}", 0, UnexpectedChar('.')),
            (".foo{42}{{bar}}", 0, UnexpectedChar('.')),
            (".foo |}lit{| {42}{{bar}}", 0, UnexpectedChar('.')),
            (".i {1} {{}}", 0, UnexpectedChar('.')),
            (".l $y = {|bar|} {{}}", 0, UnexpectedChar('.')),
            (".l $x.y = {|bar|} {{}}", 0, UnexpectedChar('.')),
            (".input{ $n ~ }{{{$n}}}", 11, UnexpectedChar('~')),
            (".match {{foo}}", 7, UnexpectedChar('{')),
            (".match * {{foo}}", 7, UnexpectedChar('*')),
            (".match x * {{foo}}", 7, UnexpectedChar('x')),
            (".match |x| * {{foo}}", 7, UnexpectedChar('|')),
            (".match :x * {{foo}}", 7, UnexpectedChar(':')),
            (".match {$foo} * {{foo}}", 7, UnexpectedChar('{')),
            (".match {#foo} * {{foo}}", 7, UnexpectedChar('{')),
            (
                ".input {$x :x} .match {$x} * {{foo}}",
                22,
                UnexpectedChar('{'),
            ),
            (".input {$x :x} .match$x * {{foo}}", 21, UnexpectedChar('$')),
            (".input {$x :x} .match $x* {{foo}}", 24, UnexpectedChar('*')),
            (
                ".input {$x :x} .match $x|x| {{foo}} * {{foo}}",
                24,
                UnexpectedChar('|'),
            ),
            (
                ".input {$x :x} .local $y = {y :y} .match $x$y * * {{foo}}",
                43,
                UnexpectedChar('$'),
            ),
            (
                ".input {$x :x} .local $y = {y :y} .match $x $y ** {{foo}}",
                48,
                UnexpectedChar('*'),
            ),
            (".input {$x :x} .match $x", 24, Eof),
            (".input {$x :x} .match $x *", 26, Eof),
            (".input {$x :x} .match $x * foo", 30, Eof),
            (".input {$x :x} .match $x * {{foo}} extra", 40, Eof),
            (
                ".local $bar = {$none ~plural} .match {foo :string}  * {{{$bar}}}",
                21,
                UnexpectedChar('~'),
            ),
            // From bidi.json: a bidi mark is not whitespace.
            (
                ".local $x = {1 :number}.match $x\u{61C}1 {{one}}* {{other}}",
                34,
                UnexpectedChar('1'),
            ),
            // From bidi.json: a bidi mark cannot be inside a name.
            (".local $foo\u{61C}bar = {2} {{ }}", 13, UnexpectedChar('b')),
            (
                ".local $foo\u{200E}bar = {5} {{{$foo\u{200E}bar}}}",
                14,
                UnexpectedChar('b'),
            ),
        ] {
            assert_eq!(parse(source), error(offset, kind), "{source:?}");
        }
    }
}
