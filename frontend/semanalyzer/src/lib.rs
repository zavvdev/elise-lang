//! Semantic analyzer
//!
//! Takes AST nodes produced by Prelude (parser) and translates them
//! into AAST nodes while verifying semantic rules.
//!
//! It also have 2 execution modes: type definitions mode and normal mode.
//! In type definitions mode it analyzes .typedef nodes only. It's used for
//! semantic analysis of the .elt (schema definitions) file, so we can
//! reject non-typedef AST nodes.
//!
//! During execution, it collects all resolved type definitions which can
//! also be accepted from outside in order to provide them for the current
//! execution cycle.
//!
//! For example, we first run Harmony for the .elt file which defines our
//! global data types, then we take collected type definitions produced by
//! Harmony and inject into the next execution cycle for the .eli (source code)
//! file so we get our type definitions in scope and any references to types
//! defined in .elt file are resolved correctly.

#![allow(non_snake_case)]

pub mod builtins;
pub mod matchers;

use std::mem::discriminant;

use elise_frontend_binder::type_binder::TypeBinder;
use elise_ir_aast::AAstNodeCallAdd;
use elise_ir_aast::aast_type_annot::{
    AAstNodeTypeAnnot, AAstNodeTypeAnnotCustom, AAstNodeTypeAnnotList, AAstNodeTypeAnnotPrim,
    AAstNodeTypeAnnotRecord, AAstNodeTypeAnnotRecordEntries,
};
use elise_ir_aast::{
    AAstNode, AAstNodeCall, AAstNodeCallGet, AAstNodeCallTypedef,
    aast_node_literal::{
        AAstNodeLiteral, AAstNodeLiteralDict, AAstNodeLiteralDictKey, AAstNodeLiteralList,
        AAstNodeLiteralPrim,
    },
    aast_node_slot::AAstNodeSlot,
};
use elise_ir_ast::ast_type_annot::{AstNodeTypeAnnot, AstNodeTypeAnnotGeneric};
use elise_ir_ast::{
    AstNode, AstNodeExpr, AstNodeExprCall, AstNodeExprDict, AstNodeExprList, AstNodeExprPrim,
};
use elise_ir_bindings::type_bindings::TypeBindingDataType;
use elise_ir_bindings::{
    binding_path::{BindingPath, BindingPathSegment},
    type_bindings::{AliasedTypeBindings, TypeBinding},
};
use elise_shared_diagnostics::errors_semanalyzer::ArityMismatchKind;
use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
use elise_shared_diagnostics::errors_type_binder::TypeBinderErr;
use elise_shared_types::Name;

use crate::matchers::{expect_identifier_ast_node, expect_list_index, expect_type_annot_ast_node};

pub struct Harmony<'a> {
    pub ast: &'a Vec<AstNode>,

    // Local resolved type bindings. Flattened AAst type
    // definition nodes for access simplification.
    // Also returned from Harmony so it can accept it back
    // as globals from a different context. For example,
    // we receive type bindings from schema semantic
    // analysis and then pass it as globals into a source
    // code semantic analysis stage, so we can access
    // type definitions from schema file inside our source
    // code file.
    pub type_bindings: &'a mut AliasedTypeBindings,

    // Instruct semanalyzer to limit analysis to
    // type definitions only. Set to `true` for
    // the case of .elt files analysis.
    pub typedef_mode: bool,
}

impl<'a> Harmony<'a> {
    pub fn new(
        ast: &'a Vec<AstNode>,
        global_type_bindings: &'a mut AliasedTypeBindings,
        typedef_mode: bool,
    ) -> Self {
        Self {
            ast,
            type_bindings: global_type_bindings,
            typedef_mode,
        }
    }

    /// Walks through all AST list and produces a vector of AAST nodes.
    pub fn annotate(&mut self) -> Result<Vec<AAstNode>, SemanalyzerErr> {
        let mut aast: Vec<AAstNode> = vec![];

        for ast_node in self.ast {
            let aast_node = self.annotate_node(ast_node)?;
            self.verify_aast_node(&aast_node)?;
            aast.push(aast_node);
        }

        Ok(aast)
    }

    /// Annotates only one AST node.
    /// Doesn't annotate AST nodes for type annotations
    /// since they do not bring any logical value on itself
    /// and being captured separately depending on the context.
    fn annotate_node(&mut self, ast_node: &AstNode) -> Result<AAstNode, SemanalyzerErr> {
        match ast_node {
            AstNode::Expr(expr) => self.annotate_node_expr(expr),
            _ => Err(SemanalyzerErr::UnexpNode {
                span: ast_node.span(),
                found: ast_node.name(),
                expected: vec![Name::NODE__EXPR.to_string()],
            }),
        }
    }

    fn verify_aast_node(&self, aast_node: &AAstNode) -> Result<(), SemanalyzerErr> {
        match aast_node {
            AAstNode::Call(AAstNodeCall::Typedef { .. }) => Ok(()),
            node => {
                if self.typedef_mode {
                    return Err(SemanalyzerErr::TypedefContextViolation { span: node.span() });
                }
                Ok(())
            }
        }
    }

    fn annotate_node_expr(&mut self, ast_node: &AstNodeExpr) -> Result<AAstNode, SemanalyzerErr> {
        match ast_node {
            AstNodeExpr::Call(call) => self.call(call),
            AstNodeExpr::Slot(prim) => self.slot(prim),
            AstNodeExpr::Int(prim) => self.prim(prim, AAstNodeLiteral::Int),
            AstNodeExpr::Str(prim) => self.prim(prim, AAstNodeLiteral::Str),
            AstNodeExpr::List(list) => self.list(list),
            AstNodeExpr::Dict(dict) => self.dict(dict),
            expr => Err(SemanalyzerErr::UnexpExpr {
                span: ast_node.span(),
                found: expr.name(),
                expected: vec![
                    Name::EXPR__CALL.to_string(),
                    Name::EXPR__SLOT.to_string(),
                    Name::EXPR__INT.to_string(),
                    Name::EXPR__STR.to_string(),
                    Name::EXPR__LIST.to_string(),
                    Name::EXPR__DICT.to_string(),
                ],
            }),
        }
    }

    // ==================================================================
    // TYPE INFERENCE START
    // ==================================================================

    /// Takes AAstNode, filters out everything we cannot use for
    /// type inference (any entity that does not resolve into a data)
    /// and returns back TypeBinding.
    fn infer_type_binding(&self, aast_node: &AAstNode) -> Result<TypeBinding, SemanalyzerErr> {
        match aast_node {
            // ========== SLOTS TYPE INFERENCE START ==========
            AAstNode::SlotData(AAstNodeSlot { span }) => {
                let Some(slot_bindings) = self.type_bindings.get(Name::TYPE_ANNOT__SLOT_DATA)
                else {
                    return Err(SemanalyzerErr::MissingTypeDefinition {
                        span: *span,
                        for_name: Name::SLOT__DATA.to_string(),
                    });
                };
                Ok(slot_bindings.clone())
            }
            // ========== SLOTS TYPE INFERENCE END ==========

            // ========== ARBITRARY RETURN TYPE INFERENCE START ==========
            AAstNode::Call(AAstNodeCall::Get(AAstNodeCallGet {
                return_type_binding,
                ..
            })) => Ok(return_type_binding.clone()),
            // ========== ARBITRARY RETURN TYPE INFERENCE END ==========

            // ========== INT TYPE INFERENCE START ==========
            // Since we know that semantically these entities resolve into
            // a single Int type, we create a new TypeBinding that binds a
            // single Int type because these entities do not carry their
            // return types as they cannot have arbitrary ones.
            AAstNode::Call(AAstNodeCall::Add(AAstNodeCallAdd { span, .. }))
            | AAstNode::Literal(AAstNodeLiteral::Int(AAstNodeLiteralPrim { span, .. })) => Ok(
                TypeBinding::new_single_binding(TypeBindingDataType::Int, *span),
            ),
            // ========== INT TYPE INFERENCE END ==========

            // ========== STR TYPE INFERENCE START ==========
            // Same as for Int inference. Non-alternative Str type inference.
            AAstNode::Literal(AAstNodeLiteral::Str(AAstNodeLiteralPrim { span, .. })) => Ok(
                TypeBinding::new_single_binding(TypeBindingDataType::Str, *span),
            ),
            // ========== STR TYPE INFERENCE END ==========

            // TODO: We must support type inference from raw dicts and lists
            // in the future. It'll require full data shape analysis which
            // we don't have currently.
            unsupported_node => Err(SemanalyzerErr::CannotInferType {
                span: unsupported_node.span(),
                name: aast_node.name(),
            }),
        }
    }

    // ==================================================================
    // TYPE INFERENCE END
    // ==================================================================

    // ==================================================================
    // SLOT START
    // ==================================================================

    fn slot(&mut self, prim: &AstNodeExprPrim) -> Result<AAstNode, SemanalyzerErr> {
        match prim.lexeme.as_str() {
            Name::SLOT__DATA => Ok(AAstNode::SlotData(AAstNodeSlot { span: prim.span() })),
            name => Err(SemanalyzerErr::UnknSlot {
                span: prim.span(),
                name: name.to_string(),
            }),
        }
    }

    // ==================================================================
    // SLOT END
    // ==================================================================

    // ==================================================================
    // PRIM START
    //
    // Primitive Ast nodes map 1:1 to AAst primitive nodes
    // so we one a single function for them.
    // ==================================================================

    fn prim(
        &mut self,
        prim: &AstNodeExprPrim,
        variant: fn(AAstNodeLiteralPrim) -> AAstNodeLiteral,
    ) -> Result<AAstNode, SemanalyzerErr> {
        Ok(AAstNode::Literal(variant(AAstNodeLiteralPrim {
            span: prim.span(),
            lexeme: prim.lexeme(),
        })))
    }

    // ==================================================================
    // PRIM END
    // ==================================================================

    // ==================================================================
    // LIST START
    // ==================================================================

    fn list(&mut self, list: &AstNodeExprList) -> Result<AAstNode, SemanalyzerErr> {
        // Each list item must be of the same type.
        // This validation guarantees only a shallow type comparison,
        // so technically, this code won't fail: [[1, 2], ["3", "4"]]
        // which is fine, because on the type validation level this code
        // will be rejected since we have no possibility to express
        // list item as a union type.
        let mut item_type: Option<&Box<AstNodeExpr>> = None;
        for item in list.items.iter() {
            if let Some(ty) = item_type
                && discriminant(&**item) != discriminant(ty)
            {
                return Err(SemanalyzerErr::InconsistentListItems { span: item.span() });
            } else {
                item_type = Some(item);
            }
        }

        // NOTE: We allow only data nodes inside list items for now in order
        // to avoid complexity related to expression evaluation at runtime.
        // Grammatically, this code can be accepted:
        // [.add(1, 2)] because .add call is an expression that produced a
        // value, but this will require us to emit an additional type of
        // AAst nodes that must instruct the Compiler or VM to perform
        // evaluation of this expression first in order to derive its value
        // into the list. This will be covered in the future.
        let mut aast_items = vec![];
        for item in list.items.iter() {
            let AAstNode::Literal(data_node) = self.annotate_node_expr(item)? else {
                return Err(SemanalyzerErr::UnexpExpr {
                    span: item.span(),
                    expected: vec![Name::EXPR__LITERAL.to_string()],
                    found: item.name(),
                });
            };
            aast_items.push(Box::new(data_node));
        }

        Ok(AAstNode::Literal(AAstNodeLiteral::List(
            AAstNodeLiteralList {
                span: list.span(),
                items: aast_items,
            },
        )))
    }

    // ==================================================================
    // LIST END
    // ==================================================================

    // ==================================================================
    // DICT START
    // ==================================================================

    fn dict(&mut self, dict: &AstNodeExprDict) -> Result<AAstNode, SemanalyzerErr> {
        let mut entries = vec![];

        for entry in dict.entries.iter() {
            let AAstNode::Literal(data_node) = self.annotate_node_expr(&entry.1)? else {
                return Err(SemanalyzerErr::UnexpExpr {
                    span: entry.1.span(),
                    found: entry.1.name(),
                    expected: vec![Name::EXPR__LITERAL.to_string()],
                });
            };
            entries.push((
                AAstNodeLiteralDictKey {
                    span: entry.0.span(),
                    lexeme: entry.0.lexeme(),
                },
                Box::new(data_node),
            ));
        }

        Ok(AAstNode::Literal(AAstNodeLiteral::Dict(
            AAstNodeLiteralDict {
                span: dict.span(),
                entries,
            },
        )))
    }

    // ==================================================================
    // DICT END
    // ==================================================================

    // ==================================================================
    // CALL START
    // ==================================================================

    fn call(&mut self, call: &AstNodeExprCall) -> Result<AAstNode, SemanalyzerErr> {
        match call.lexeme.as_str() {
            builtins::fns::typedef::NAME => self.call_typedef(call),
            builtins::fns::get::NAME => self.call_get(call),
            builtins::fns::add::NAME => self.call_add(call),
            name => Err(SemanalyzerErr::UnknFnCall {
                span: call.span(),
                name: name.to_string(),
            }),
        }
    }

    // ==================================================================
    // CALL END
    // ==================================================================

    // ==================================================================
    // TYPEDEF CALL START
    // ==================================================================

    fn call_typedef(&mut self, call: &AstNodeExprCall) -> Result<AAstNode, SemanalyzerErr> {
        let arity_mismatch = || SemanalyzerErr::ArityMismatch {
            fn_name: builtins::fns::typedef::NAME,
            found: call.body.len(),
            span: call.span(),
            kind: ArityMismatchKind::Eq(builtins::fns::typedef::ARGS_LEN),
        };

        if call.body.len() != builtins::fns::typedef::ARGS_LEN {
            return Err(arity_mismatch());
        }

        let (Some(first), Some(second)) = (call.body.first(), call.body.last()) else {
            return Err(arity_mismatch());
        };
        let first_arg = &**first;
        let second_arg = &**second;

        let identifier = expect_identifier_ast_node(first_arg)?;

        // Ensure that the second argument is a type definition
        // and extract it.
        let ast_type_annot = expect_type_annot_ast_node(second_arg)?;

        // Analyze the whole type definition.
        let aast_type_annot = self.call_typedef__type_annot(ast_type_annot)?;

        // Save newly resolved type into a global scope.
        self.call_typedef__type_annot_capture(&identifier.lexeme, &aast_type_annot)?;

        Ok(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
            alias: identifier.lexeme(),
            annot: aast_type_annot,
            span: call.span(),
        })))
    }

    fn call_typedef__type_annot(
        &mut self,
        annot: &AstNodeTypeAnnot,
    ) -> Result<AAstNodeTypeAnnot, SemanalyzerErr> {
        match annot.lexeme.as_str() {
            Name::TYPE_ANNOT__INT => {
                Self::call_typedef__type_annot_non_generic_prim(annot, AAstNodeTypeAnnot::Int)
            }
            Name::TYPE_ANNOT__STR => {
                Self::call_typedef__type_annot_non_generic_prim(annot, AAstNodeTypeAnnot::Str)
            }
            Name::TYPE_ANNOT__LIST => self.call_typedef__type_annot_list(annot),
            Name::TYPE_ANNOT__RECORD => self.call_typedef__type_annot_record(annot),
            _ => self.call_typedef__type_annot_custom(annot),
        }
    }

    fn call_typedef__type_annot_capture(
        &mut self,
        alias: &str,
        aast_typedef: &AAstNodeTypeAnnot,
    ) -> Result<(), SemanalyzerErr> {
        match TypeBinder::new(aast_typedef, self.type_bindings).bind() {
            Ok(bindings) => self.type_bindings.insert(alias.to_string(), bindings),
            Err(bind_err) => match bind_err {
                TypeBinderErr::UnresolvableType { span, name } => {
                    return Err(SemanalyzerErr::UnknType { span, name });
                }
                TypeBinderErr::UnresolvablePath { path, span } => {
                    return Err(SemanalyzerErr::UnresolvableTypePath { span, path });
                }
                TypeBinderErr::UnableToCoalesce { span, name } => {
                    return Err(SemanalyzerErr::UnableToCoalesceType { span, name });
                }
            },
        };
        Ok(())
    }

    fn call_typedef__type_annot_non_generic_prim(
        annot: &AstNodeTypeAnnot,
        prim_variant: fn(AAstNodeTypeAnnotPrim) -> AAstNodeTypeAnnot,
    ) -> Result<AAstNodeTypeAnnot, SemanalyzerErr> {
        if let Some(generic) = annot.generic.as_ref() {
            return Err(SemanalyzerErr::UnexpNode {
                span: generic.span(),
                found: Name::NODE__GENERIC.to_string(),
                expected: vec![],
            });
        }
        Ok(prim_variant(AAstNodeTypeAnnotPrim { span: annot.span() }))
    }

    fn call_typedef__type_annot_list(
        &mut self,
        annot: &AstNodeTypeAnnot,
    ) -> Result<AAstNodeTypeAnnot, SemanalyzerErr> {
        let Some(generic) = annot.generic.as_ref() else {
            return Err(SemanalyzerErr::MissingGeneric {
                span: annot.span(),
                type_annot: annot.lexeme(),
            });
        };

        let AstNodeTypeAnnotGeneric::Single(single_generic) = generic else {
            return Err(SemanalyzerErr::InvalGeneric {
                span: generic.span(),
                type_annot: Name::TYPE_ANNOT__LIST.to_string(),
            });
        };

        Ok(AAstNodeTypeAnnot::List(AAstNodeTypeAnnotList {
            span: annot.span(),
            item_type: Box::new(self.call_typedef__type_annot(&single_generic.annot)?),
        }))
    }

    fn call_typedef__type_annot_record(
        &mut self,
        annot: &AstNodeTypeAnnot,
    ) -> Result<AAstNodeTypeAnnot, SemanalyzerErr> {
        let Some(generic) = annot.generic.as_ref() else {
            return Err(SemanalyzerErr::MissingGeneric {
                span: annot.span(),
                type_annot: annot.lexeme(),
            });
        };

        let AstNodeTypeAnnotGeneric::Record(ast_gen_record) = generic else {
            return Err(SemanalyzerErr::InvalGeneric {
                span: generic.span(),
                type_annot: Name::TYPE_ANNOT__RECORD.to_string(),
            });
        };

        let entries = ast_gen_record
            .entries
            .iter()
            .map(|(key, annot)| {
                Ok((
                    key.lexeme(),
                    Box::new(self.call_typedef__type_annot(annot)?),
                ))
            })
            .collect::<Result<AAstNodeTypeAnnotRecordEntries, SemanalyzerErr>>()?;

        Ok(AAstNodeTypeAnnot::Record(AAstNodeTypeAnnotRecord {
            span: annot.span(),
            entries,
        }))
    }

    fn call_typedef__type_annot_custom(
        &self,
        annot: &AstNodeTypeAnnot,
    ) -> Result<AAstNodeTypeAnnot, SemanalyzerErr> {
        if let Some(generic) = annot.generic.as_ref() {
            return Err(SemanalyzerErr::UnexpNode {
                span: generic.span(),
                found: Name::NODE__GENERIC.to_string(),
                expected: vec![],
            });
        }

        // If we encounter a type definition with an unknown
        // type alias, return an error. It covers the case
        // with referencing itself, because at this point
        // we don't have a record of a type definition
        // being resolved, so resolving alias to itself will
        // fail here.
        if !self.type_bindings.contains_key(&annot.lexeme) {
            return Err(SemanalyzerErr::UnknType {
                span: annot.span(),
                name: annot.lexeme(),
            });
        }

        Ok(AAstNodeTypeAnnot::Custom(AAstNodeTypeAnnotCustom {
            alias: annot.lexeme(),
            span: annot.span(),
        }))
    }

    // ==================================================================
    // TYPEDEF CALL END
    // ==================================================================

    // ==================================================================
    // GET CALL START
    // ==================================================================

    fn call_get(&mut self, call: &AstNodeExprCall) -> Result<AAstNode, SemanalyzerErr> {
        let arity_mismatch = || SemanalyzerErr::ArityMismatch {
            fn_name: builtins::fns::get::NAME,
            found: call.body.len(),
            span: call.span(),
            kind: ArityMismatchKind::MoreEq(builtins::fns::get::ARGS_LEN_MIN),
        };

        if call.body.len() < builtins::fns::get::ARGS_LEN_MIN {
            return Err(arity_mismatch());
        }

        // `data` here implies the first argument that represents data
        // being accessed.
        let Some(first) = call.body.first() else {
            return Err(arity_mismatch());
        };
        let data_as_first_arg = self.annotate_node(first)?;
        let inferred_type_binding_from_data = self.infer_type_binding(&data_as_first_arg)?;

        // Skip the first element because it's a data being accessed
        // and we need only access path here which is the rest of the
        // arguments after the first one.
        let access_args = call.body.iter().skip(1).map(|n| &**n).collect();

        let type_access_path = Self::call_get__build_binding_path(&access_args, true)?;
        let data_access_path = Self::call_get__build_binding_path(&access_args, false)?;

        if !inferred_type_binding_from_data
            .map
            .contains_key(&type_access_path)
        {
            return Err(SemanalyzerErr::UndefinedDataAccess {
                span: data_as_first_arg.span(),
                path: data_access_path.as_string(),
            });
        };

        let return_type_binding =
            inferred_type_binding_from_data.strip_binding_paths_by_prefix(&type_access_path);

        // We skip the first node because it's a data node that is already
        // inside data_as_first_arg.
        let data_access_nodes = call
            .body
            .iter()
            .skip(1)
            .map(|ast_node| self.annotate_node(ast_node).map(Box::new))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(AAstNode::Call(AAstNodeCall::Get(AAstNodeCallGet {
            span: call.span(),
            data_node: Box::new(data_as_first_arg),
            data_access_nodes,
            return_type_binding,
            type_binding_path: type_access_path,
            data_binding_path: data_access_path,
        })))
    }

    fn call_get__build_binding_path(
        ast_nodes: &Vec<&AstNode>,
        // Whether to resolve ast_nodes as type access
        // with AbstractIndex that can be used for accessing type
        // definition from type binding maps, or resolve integers as
        // Index segments for accessing data itself.
        // We need both because compiler needs data access path
        // but here in semanalyzer we also need to have type access
        // path for type resolutions.
        type_access_only: bool,
    ) -> Result<BindingPath, SemanalyzerErr> {
        let mut binding_path = BindingPath::new();

        for ast_node in ast_nodes.iter() {
            let AstNode::Expr(expr) = ast_node else {
                return Err(SemanalyzerErr::UnexpNode {
                    span: ast_node.span(),
                    expected: vec![Name::NODE__EXPR.to_string()],
                    found: ast_node.name(),
                });
            };

            match expr {
                AstNodeExpr::Int(prim) => {
                    if type_access_only {
                        binding_path.push(BindingPathSegment::AbstractIndex);
                    } else {
                        binding_path.push(BindingPathSegment::Index(expect_list_index(prim)?));
                    }
                }
                AstNodeExpr::Str(prim) => {
                    binding_path.push(BindingPathSegment::Field(prim.lexeme()));
                }
                _ => {
                    return Err(SemanalyzerErr::UnexpExpr {
                        span: ast_node.span(),
                        found: expr.name(),
                        expected: vec![Name::EXPR__INT.to_string(), Name::EXPR__STR.to_string()],
                    });
                }
            }
        }

        Ok(binding_path)
    }

    // ==================================================================
    // GET CALL END
    // ==================================================================

    // ==================================================================
    // ADD CALL START
    // ==================================================================

    fn call_add(&mut self, call: &AstNodeExprCall) -> Result<AAstNode, SemanalyzerErr> {
        if call.body.len() < builtins::fns::add::ARGS_LEN_MIN {
            return Err(SemanalyzerErr::ArityMismatch {
                fn_name: builtins::fns::add::NAME,
                found: call.body.len(),
                span: call.span(),
                kind: ArityMismatchKind::MoreEq(builtins::fns::add::ARGS_LEN_MIN),
            });
        }

        let arguments = call
            .body
            .iter()
            .map(|ast_node| self.annotate_node(ast_node).map(Box::new))
            .collect::<Result<Vec<_>, _>>()?;

        for arg in &arguments {
            let Some(inferred_type) = self.infer_type_binding(arg)?.as_data_type() else {
                return Err(SemanalyzerErr::CannotInferType {
                    span: arg.span(),
                    name: arg.name(),
                });
            };
            if inferred_type != TypeBindingDataType::Int {
                return Err(SemanalyzerErr::UnexpType {
                    span: arg.span(),
                    expected: vec![Name::TYPE_ANNOT__INT.to_string()],
                    found: inferred_type.name(),
                });
            }
        }

        Ok(AAstNode::Call(AAstNodeCall::Add(AAstNodeCallAdd {
            span: call.span(),
            arguments,
        })))
    }

    // ==================================================================
    // ADD CALL END
    // ==================================================================
}
