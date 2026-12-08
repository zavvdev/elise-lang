//! Parser
//!
//! Takes raw source code and transforms it into AST nodes.
//! Since our code is represented in Code-as-data format which
//! already replicates a correct AST nesting, we skip tokenization
//! and build AST right away.

#![allow(non_snake_case)]

pub mod config;

use elise_ir_ast::ast_type_annot::{
    AstNodeTypeAnnot, AstNodeTypeAnnotGeneric, AstNodeTypeAnnotGenericRecord,
    AstNodeTypeAnnotGenericSingle, AstNodeTypeAnnotRecordKey,
};
use elise_ir_ast::{
    AstNode, AstNodeExpr, AstNodeExprCall, AstNodeExprDict, AstNodeExprDictKey, AstNodeExprList,
    AstNodeExprPrim,
};
use elise_shared_types::{Literal, Span};
use std::str::from_utf8;

use crate::config::{CharCode, DfaNumState};

use elise_shared_diagnostics::errors_parser::{ParserErr, ParserErrInfo};

#[derive(PartialEq)]
struct DepthStackEntry {
    ch: u8,
    tok_pos: usize,
}

pub struct Prelude<'a> {
    // We expect to have a single char per byte (ASCII) for the
    // language itself. String literals should support UTF-8 and
    // they must be converted using `from_utf8` in place.
    source_code: &'a [u8],
    tok_pos: usize,
    // Track open and closed brackets via stack.
    depth_stack: Vec<DepthStackEntry>,
}

// Top-Down, Leftmost, Non-backtracking, Recursive
impl<'a> Prelude<'a> {
    pub fn new(source_code: &'a [u8]) -> Self {
        Self {
            source_code,
            tok_pos: 0,
            // For tracking open/closed parens.
            depth_stack: vec![],
        }
    }

    /// We do not use this method for recursive parsing. It should only
    /// be used by the end user that wants to get the whole parsing result.
    pub fn parse(&mut self) -> Result<Vec<AstNode>, ParserErr> {
        let mut ast: Vec<AstNode> = vec![];

        while let Some(c) = self.peek() {
            if let Some(node) = self.get_node_from_char(&c)? {
                ast.push(node);
            }
        }

        if !self.depth_stack.is_empty() {
            let last_entry = self.depth_stack.last().unwrap();
            return Err(self.fail(ParserErr::UntermDelim, Some(last_entry.tok_pos)));
        }

        Ok(ast)
    }

    fn fail(&self, variant: fn(ParserErrInfo) -> ParserErr, pos: Option<usize>) -> ParserErr {
        if let Some(custom_pos) = pos {
            variant(ParserErrInfo { pos: custom_pos })
        } else {
            variant(ParserErrInfo { pos: self.tok_pos })
        }
    }

    /// This function was decomposed from parse function in order
    /// to be able to handle AstNode differently in some cases.
    fn get_node_from_char(&mut self, c: &u8) -> Result<Option<AstNode>, ParserErr> {
        if Self::is_separator(c) {
            self.advance();
            Ok(None)
        } else if self.call__is_start(c) {
            self.call__consume()
        } else if self.slot__is_start(c) {
            self.slot__consume()
        } else if Self::number__is_start(c) {
            self.number__consume()
        } else if Self::string__is_start(c) {
            self.string__consume()
        } else if self.list__is_start(c) {
            self.list__consume()
        } else if self.dict__is_start(c) {
            self.dict__consume()
        } else if Self::type_annot__is_start(c) {
            self.type_annot__consume()

        // Matching identifier should be at the very end
        // since it matches any character.
        } else if Self::identifier__is_start(c) {
            self.identifier__consume()
        } else {
            Err(self.fail(ParserErr::UnexpTok, None))
        }
    }

    // ==================================================================
    // TOKEN UTILITIES START
    // ==================================================================

    fn peek(&self) -> Option<u8> {
        if self.tok_pos >= self.source_code.len() {
            return None;
        }
        self.source_code.get(self.tok_pos).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        if self.tok_pos >= self.source_code.len() {
            None
        } else {
            let tok = self.peek();
            self.tok_pos += 1;
            tok
        }
    }

    fn is_separator(c: &u8) -> bool {
        matches!(c, &CharCode::SPACE_SEPARATOR | b'\n' | b'\t' | b'\r') || *c == CharCode::COMMA
    }

    fn is_tok_end(c: &u8) -> bool {
        Self::is_separator(c)
            || *c == CharCode::RIGHT_PAREN
            || *c == CharCode::RIGHT_SQR_BRACKET
            || *c == CharCode::LESS
            || *c == CharCode::MORE
            || *c == CharCode::RIGHT_CUR_BRACKET
    }

    // ==================================================================
    // TOKEN UTILITIES END
    // ==================================================================

    // ==================================================================
    // NUMBER START
    // ==================================================================

    fn number__is_digit(c: &u8) -> bool {
        c.is_ascii_digit()
    }

    fn number__is_start(c: &u8) -> bool {
        Self::number__is_digit(c) || *c == CharCode::MINUS
    }

    fn number__is_end(c: &u8) -> bool {
        Self::is_tok_end(c)
    }

    fn number__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let mut state = DfaNumState::Start;
        let tok_start = self.tok_pos;

        while let Some(c) = self.peek() {
            use DfaNumState::*;

            state = match (&state, c) {
                (Start, CharCode::MINUS) => {
                    self.advance();
                    Sign
                }
                (Sign | Start, b'0') => {
                    self.advance();
                    Zero
                }
                (Sign | Start, b'1'..=b'9') => {
                    self.advance();
                    Int
                }
                (Int, b'0'..=b'9') => {
                    self.advance();
                    Int
                }
                (Zero | Int, b'.') => {
                    self.advance();
                    Dot
                }
                (Dot | Frac, b'0'..=b'9') => {
                    self.advance();
                    Frac
                }
                (Zero | Int | Frac, b'e' | b'E') => {
                    self.advance();
                    Expon
                }
                (Expon, b'0'..=b'9') => {
                    self.advance();
                    Scient
                }
                (Expon, CharCode::MINUS) => {
                    self.advance();
                    ScientMinus
                }
                (ScientMinus | Scient, b'0'..=b'9') => {
                    self.advance();
                    Scient
                }
                (_, c) if Self::number__is_end(&c) => break,
                _ => {
                    return Err(self.fail(ParserErr::InvalNum, None));
                }
            };
        }

        let tok_end = self.tok_pos;
        let value = from_utf8(&self.source_code[tok_start..tok_end]);

        if value.is_err() {
            return Err(self.fail(ParserErr::InvalNum, None));
        }

        let primitive = AstNodeExprPrim {
            lexeme: value.unwrap().to_string(),
            span: Span {
                start: tok_start,
                end: tok_end,
            },
        };

        match state {
            DfaNumState::Zero | DfaNumState::Int => {
                Ok(Some(AstNode::Expr(AstNodeExpr::Int(primitive))))
            }
            DfaNumState::Frac | DfaNumState::Scient => {
                Ok(Some(AstNode::Expr(AstNodeExpr::Float(primitive))))
            }
            _ => Err(self.fail(ParserErr::InvalNum, None)),
        }
    }

    // ==================================================================
    // NUMBER END
    // ==================================================================

    // ==================================================================
    // STRING START
    // ==================================================================

    fn string__is_start(char: &u8) -> bool {
        *char == CharCode::DOUBLE_QT
    }

    fn string__is_end(char: &u8) -> bool {
        *char == CharCode::DOUBLE_QT
    }

    fn string__is_forbidden_char(char: &u8) -> bool {
        *char == b'\n' || *char == b'\r'
    }

    fn string__is_escape(char: &u8) -> bool {
        *char == b'\\'
    }

    fn string__decode_escape(char: Option<u8>) -> Option<u8> {
        let c = char?;
        Some(match c {
            b'\\' => b'\\',
            b'r' => b'\r',
            b'n' => b'\n',
            b't' => b'\t',
            b'0' => b'\0',
            b'"' => b'"',
            any => any,
        })
    }

    /// Consumes a string literal preserving UTF-8 encoding.
    /// Regardless of the contents, Span will always point
    /// to the start and end position of bytes instead of
    /// encoded characters.
    fn string__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        // Capture start pos before advancing forward in order to
        // construct valid Span.
        let start = self.tok_pos;
        let mut closed = false;
        let mut slice: Vec<u8> = vec![];
        // Skip open quotes.
        self.advance();

        while let Some(c) = self.peek() {
            let mut next_byte = c;

            if Self::string__is_end(&c) {
                closed = true;
                self.advance();
                break;
            }
            if Self::string__is_forbidden_char(&c) {
                return Err(self.fail(ParserErr::InvalStr, None));
            }
            if Self::string__is_escape(&c) {
                // Skip escaping back slash.
                self.advance();
                if let Some(esc) = Self::string__decode_escape(self.peek()) {
                    next_byte = esc;
                }
            }
            slice.push(next_byte);
            self.advance();
        }

        if !closed {
            return Err(self.fail(ParserErr::UntermStr, None));
        }

        let end = self.tok_pos;

        // Preserve UTF-8 encoding for string.
        let value =
            std::str::from_utf8(&slice).map_err(|_| self.fail(ParserErr::InvalStr, None))?;

        Ok(Some(AstNode::Expr(AstNodeExpr::Str(AstNodeExprPrim {
            lexeme: value.to_owned(),
            span: Span { start, end },
        }))))
    }

    // ==================================================================
    // STRING END
    // ==================================================================

    // ==================================================================
    // IDENTIFIER START
    // ==================================================================

    fn identifier__is_start(c: &u8) -> bool {
        c.is_ascii_lowercase() || c.is_ascii_uppercase()
    }

    fn identifier__is_end(c: &u8) -> bool {
        Self::is_tok_end(c)
    }

    fn identifier__is_valid(s: &str) -> bool {
        let mut chars = s.chars();
        match chars.next() {
            Some(c) => {
                c.is_ascii_alphabetic()
                    && chars
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '?' | '!' | '_'))
            }
            None => false,
        }
    }

    fn identifier__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let start = self.tok_pos;

        while let Some(c) = self.peek() {
            if Self::identifier__is_end(&c) {
                break;
            } else {
                self.advance();
            }
        }

        let lexeme = from_utf8(&self.source_code[start..self.tok_pos])
            .unwrap()
            .to_string();

        let primitive = AstNodeExprPrim {
            lexeme,
            span: Span {
                start,
                end: self.tok_pos,
            },
        };

        match primitive.lexeme.as_str() {
            // Identify known keywords.
            Literal::TRUE | Literal::FALSE => Ok(Some(AstNode::Expr(AstNodeExpr::Bool(primitive)))),
            Literal::NULL => Ok(Some(AstNode::Expr(AstNodeExpr::Null(primitive)))),
            _ => {
                if Self::identifier__is_valid(&primitive.lexeme) {
                    Ok(Some(AstNode::Expr(AstNodeExpr::Ident(primitive))))
                } else {
                    Err(self.fail(ParserErr::UnexpTok, None))
                }
            }
        }
    }

    // ==================================================================
    // IDENTIFIER END
    // ==================================================================

    // ==================================================================
    // LIST START
    // ==================================================================

    fn list__is_start(&mut self, c: &u8) -> bool {
        if *c == CharCode::LEFT_SQR_BRACKET {
            self.depth_stack.push(DepthStackEntry {
                ch: CharCode::LEFT_SQR_BRACKET,
                tok_pos: self.tok_pos,
            });
            return true;
        }
        false
    }

    fn list__check_end(&mut self, c: &u8) -> Result<bool, ()> {
        if *c == CharCode::RIGHT_SQR_BRACKET {
            let last_entry = self.depth_stack.pop();
            if last_entry.is_none() || last_entry.unwrap().ch != CharCode::LEFT_SQR_BRACKET {
                return Err(());
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn list__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let start = self.tok_pos;
        self.advance();
        let mut items: Vec<Box<AstNodeExpr>> = vec![];

        while let Some(c) = self.peek() {
            let Ok(is_end) = self.list__check_end(&c) else {
                return Err(self.fail(ParserErr::UnexpEoList, None));
            };
            if is_end {
                self.advance();
                break;
            }
            if let Some(node) = self.get_node_from_char(&c)? {
                match node {
                    // List items must contain only expression nodes.
                    AstNode::Expr(expr) => items.push(Box::new(expr)),
                    _ => return Err(self.fail(ParserErr::UnexpListItem, Some(node.span().start))),
                }
            }
        }

        Ok(Some(AstNode::Expr(AstNodeExpr::List(AstNodeExprList {
            span: Span {
                start,
                end: self.tok_pos,
            },
            items,
        }))))
    }

    // ==================================================================
    // LIST END
    // ==================================================================

    // ==================================================================
    // DICT START
    // ==================================================================

    fn dict__is_start(&mut self, c: &u8) -> bool {
        if *c == CharCode::LEFT_CUR_BRACKET {
            self.depth_stack.push(DepthStackEntry {
                ch: CharCode::LEFT_CUR_BRACKET,
                tok_pos: self.tok_pos,
            });
            return true;
        }
        false
    }

    fn dict__check_end(&mut self, c: &u8) -> Result<bool, ()> {
        if *c == CharCode::RIGHT_CUR_BRACKET {
            let last_entry = self.depth_stack.pop();
            if last_entry.is_none() || last_entry.unwrap().ch != CharCode::LEFT_CUR_BRACKET {
                return Err(());
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn dict__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let start = self.tok_pos;
        self.advance();

        let mut entries: Vec<(AstNodeExprDictKey, Box<AstNodeExpr>)> = vec![];
        let mut key: Option<AstNodeExprDictKey> = None;
        let mut last_key_tok_pos: usize = self.tok_pos;

        while let Some(c) = self.peek() {
            let is_end = self
                .dict__check_end(&c)
                .map_err(|_| self.fail(ParserErr::UnexpEoDict, None))?;

            if is_end {
                // If we ended up in the end of the dict but we still
                // have a dangling key to match, return error since
                // dict must have an even number of children expressions.
                if key.is_some() {
                    return Err(self.fail(ParserErr::InvalDictPair, Some(last_key_tok_pos)));
                }
                self.advance();
                break;
            }

            let Some(node) = self.get_node_from_char(&c)? else {
                continue;
            };

            // Dictionaries must contain only expression nodes.
            let AstNode::Expr(expr) = node else {
                return Err(self.fail(ParserErr::UnexpDictKey, None));
            };

            match key.take() {
                None => {
                    // Key must always be a string expression.
                    let AstNodeExpr::Str(prim) = expr else {
                        return Err(self.fail(ParserErr::UnexpDictKey, None));
                    };
                    last_key_tok_pos = prim.span.start;
                    key = Some(AstNodeExprDictKey {
                        lexeme: prim.lexeme,
                        span: Span {
                            start: prim.span.start,
                            end: prim.span.end,
                        },
                    });
                }
                Some(k) => entries.push((k, Box::new(expr))),
            }
        }

        Ok(Some(AstNode::Expr(AstNodeExpr::Dict(AstNodeExprDict {
            span: Span {
                start,
                end: self.tok_pos,
            },
            entries,
        }))))
    }

    // ==================================================================
    // DICT END
    // ==================================================================

    // ==================================================================
    // CALL START
    // ==================================================================

    fn call__is_start(&self, char: &u8) -> bool {
        if let Some(next_char) = self.peek() {
            return *char == CharCode::CALL_PREFIX && !Self::is_separator(&next_char);
        }
        false
    }

    fn call__is_end(char: &u8) -> bool {
        *char == CharCode::RIGHT_PAREN
    }

    fn call__validate_name(&self, name: &str, start_pos: usize) -> Result<String, ParserErr> {
        if !name.is_empty() && Self::identifier__is_valid(name) {
            Ok(name.to_string())
        } else {
            Err(self.fail(ParserErr::InvalFnName, Some(start_pos)))
        }
    }

    fn call__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let call_start = self.tok_pos;

        // Go to the start of the function name.
        self.advance();

        let call_name_start = self.tok_pos;
        let mut found_left_paren = false;

        while let Some(c) = self.peek() {
            if c == CharCode::LEFT_PAREN {
                self.depth_stack.push(DepthStackEntry {
                    ch: CharCode::LEFT_PAREN,
                    tok_pos: self.tok_pos,
                });
                found_left_paren = true;
                break;
            } else {
                self.advance();
            }
        }

        let call_name = from_utf8(&self.source_code[call_name_start..self.tok_pos]).unwrap();
        // Allow separators at the end for user preferences.
        let call_name = self.call__validate_name(call_name.trim_end(), call_name_start)?;

        // Go to the next char after the function name.
        self.advance();

        if !found_left_paren {
            return Err(self.fail(ParserErr::MissingCallParens, Some(self.tok_pos - 1)));
        }

        let mut body: Vec<Box<AstNode>> = vec![];

        // Consume function arguments.
        while let Some(c) = self.peek() {
            if Self::call__is_end(&c) {
                let last_entry = self.depth_stack.pop();
                if last_entry.is_none() || last_entry.unwrap().ch != CharCode::LEFT_PAREN {
                    return Err(self.fail(ParserErr::UnexpEoFn, None));
                }
                self.advance();
                break;
            }

            if let Some(node) = self.get_node_from_char(&c)? {
                body.push(Box::new(node));
            }
        }

        let call_end = self.tok_pos;

        Ok(Some(AstNode::Expr(AstNodeExpr::Call(AstNodeExprCall {
            lexeme: call_name,
            span: Span {
                start: call_start,
                end: call_end,
            },
            body,
        }))))
    }

    // ==================================================================
    // CALL END
    // ==================================================================

    // ==================================================================
    // SLOT START
    // ==================================================================

    fn slot__is_start(&self, char: &u8) -> bool {
        if let Some(next_char) = self.peek() {
            return *char == CharCode::SLOT_PREFIX && !Self::is_separator(&next_char);
        }
        false
    }

    fn slot__is_end(c: &u8) -> bool {
        Self::is_tok_end(c)
    }

    fn slot__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let start = self.tok_pos;

        // Exclude slot prefix.
        self.advance();

        let slot_name_start = self.tok_pos;

        while let Some(c) = self.peek() {
            if Self::slot__is_end(&c) {
                break;
            } else {
                self.advance();
            }
        }

        let Ok(lexeme) = from_utf8(&self.source_code[slot_name_start..self.tok_pos]) else {
            return Err(self.fail(ParserErr::UnexpTok, None));
        };

        if Self::identifier__is_valid(lexeme) {
            Ok(Some(AstNode::Expr(AstNodeExpr::Slot(AstNodeExprPrim {
                lexeme: lexeme.to_string(),
                span: Span {
                    start,
                    end: self.tok_pos,
                },
            }))))
        } else {
            Err(self.fail(ParserErr::UnexpTok, None))
        }
    }

    // ==================================================================
    // SLOT END
    // ==================================================================

    // ==================================================================
    // TYPE ANNOTATIONS START
    // ==================================================================

    fn type_annot__is_start(char: &u8) -> bool {
        *char == CharCode::COLON
    }

    fn type_annot__generic_is_start(&mut self) -> bool {
        if let Some(ch) = self.peek()
            && ch == CharCode::LESS
        {
            self.depth_stack.push(DepthStackEntry {
                ch: CharCode::LESS,
                tok_pos: self.tok_pos,
            });
            return true;
        }
        false
    }

    fn type_annot__generic_check_end(&mut self, c: &u8) -> Result<bool, ()> {
        if *c == CharCode::MORE {
            let last_entry = self.depth_stack.pop();
            if last_entry.is_none_or(|e| e.ch != CharCode::LESS) {
                return Err(());
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn type_annot__record_consume(
        &mut self,
    ) -> Result<Vec<(AstNodeTypeAnnotRecordKey, Box<AstNodeTypeAnnot>)>, ParserErr> {
        let record_start_pos = self.tok_pos;
        self.advance();

        let mut entries: Vec<(AstNodeTypeAnnotRecordKey, Box<AstNodeTypeAnnot>)> = vec![];
        let mut key: Option<AstNodeTypeAnnotRecordKey> = None;

        while let Some(c) = self.peek() {
            let is_end = self
                .dict__check_end(&c)
                .map_err(|_| self.fail(ParserErr::UnexpEoDict, None))?;

            if is_end {
                // If we ended up in the end of the record but we still
                // have a dangling key to match, return error since
                // record must have an even number of children expressions.
                if key.is_some() {
                    return Err(self.fail(ParserErr::InvalDictPair, None));
                }
                self.advance();
                break;
            }

            let Some(node) = self.get_node_from_char(&c)? else {
                continue;
            };

            match key.take() {
                None => {
                    // Key must always be a string expression.
                    let AstNode::Expr(AstNodeExpr::Str(prim)) = node else {
                        return Err(self.fail(ParserErr::UnexpDictKey, None));
                    };
                    key = Some(AstNodeTypeAnnotRecordKey {
                        lexeme: prim.lexeme,
                        span: Span {
                            start: prim.span.start,
                            end: prim.span.end,
                        },
                    });
                }
                Some(k) => {
                    let AstNode::TypeAnnot(typedef) = node else {
                        return Err(self.fail(ParserErr::UnexpDictKey, None));
                    };
                    entries.push((k, Box::new(typedef)));
                }
            }
        }

        if entries.is_empty() {
            return Err(self.fail(ParserErr::EmptyRecord, Some(record_start_pos)));
        }

        Ok(entries)
    }

    fn type_annot__consume_lexeme(&mut self) -> Result<String, ParserErr> {
        let ident_node = self.identifier__consume()?;
        match ident_node {
            Some(AstNode::Expr(AstNodeExpr::Ident(prim))) => Ok(prim.lexeme),
            _ => Err(self.fail(ParserErr::UnexpTok, None)),
        }
    }

    fn type_annot__consume_generic(
        &mut self,
    ) -> Result<Option<AstNodeTypeAnnotGeneric>, ParserErr> {
        let mut generic: Option<AstNodeTypeAnnotGeneric> = None;
        let generic_start_pos = self.tok_pos;

        if !self.type_annot__generic_is_start() {
            return Ok(generic);
        }

        self.advance();

        while let Some(c) = self.peek() {
            let Ok(is_end) = self.type_annot__generic_check_end(&c) else {
                return Err(self.fail(ParserErr::UnexpEoGeneric, None));
            };
            if is_end {
                if generic.is_none() {
                    return Err(self.fail(ParserErr::EmptyGeneric, Some(self.tok_pos - 1)));
                }
                self.advance();
                break;
            }

            if generic.is_some() {
                return Err(self.fail(ParserErr::UnexpTok, None));
            }

            if self.dict__is_start(&c) {
                let record = self.type_annot__record_consume()?;
                generic = Some(AstNodeTypeAnnotGeneric::Record(
                    AstNodeTypeAnnotGenericRecord {
                        entries: record,
                        span: Span {
                            start: generic_start_pos,
                            end: self.tok_pos,
                        },
                    },
                ));
            } else if let Some(node) = self.get_node_from_char(&c)? {
                match node {
                    AstNode::TypeAnnot(typedef) => {
                        generic = Some(AstNodeTypeAnnotGeneric::Single(
                            AstNodeTypeAnnotGenericSingle {
                                annot: Box::new(typedef),
                                span: Span {
                                    start: generic_start_pos,
                                    end: self.tok_pos,
                                },
                            },
                        ));
                    }
                    _ => {
                        return Err(
                            self.fail(ParserErr::InvalGenericTypeAnnot, Some(node.span().start))
                        );
                    }
                }
            }
        }

        Ok(generic)
    }

    fn type_annot__consume(&mut self) -> Result<Option<AstNode>, ParserErr> {
        let start = self.tok_pos;
        self.advance();

        if let Some(c) = self.peek()
            && Self::identifier__is_start(&c)
        {
            let lexeme = self.type_annot__consume_lexeme()?;
            let generic = self.type_annot__consume_generic()?;

            Ok(Some(AstNode::TypeAnnot(AstNodeTypeAnnot {
                span: Span {
                    start,
                    end: self.tok_pos,
                },
                lexeme,
                generic,
            })))
        } else {
            Err(self.fail(ParserErr::UnexpTok, None))
        }
    }

    // ==================================================================
    // TYPE ANNOTATIONS END
    // ==================================================================
}
