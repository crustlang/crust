// The bridge: reads a .crs file with our own lexer and parser and hands rustc the tree it wants
// (rustc_ast). No Rust text is made on the way.
//
// For now the file is a row of statements, set into a main(): a declaration stays a declaration, an
// assignment (or ++, --) stays a statement, and any other expression has its value printed, as a
// calculator would. The frame of that main() is read by rustc's own parser from a few lines of
// Rust, and our statements are set into it.
use std::cell::{Cell, RefCell};
use std::path::Path;

use rustc_ast::{self as ast, token};
use rustc_ast::{
    AngleBracketedArg, AngleBracketedArgs, AnonConst, AssignOpKind, AttrVec, BinOpKind, BindingMode,
    BlockCheckMode, BorrowKind, ConstItem, DUMMY_NODE_ID, Defaultness, EnumDef, ExprField, ExprKind, Extern,
    FieldDef, FnDecl, FnHeader, FnPtrTy, FnRetTy, FnSig, ForLoopKind, GenericArg, GenericArgs, GenericParam,
    GenericParamKind, Generics, ItemKind, LocalKind, MethodCall, ModSpans, Mutability, PatKind, PathSegment,
    RangeLimits, Recovered, Safety, StaticItem, StmtKind, StructExpr, StructRest, TyAlias, TyKind, UnOp, Variant,
    VariantData, Visibility, VisibilityKind,
};
use rustc_ast::{ByRef, MatchKind, PatField, PatFieldsRest, Pinnedness, RangeEnd, RangeSyntax};
use rustc_ast::tokenstream::{TokenStream, TokenTree};
use rustc_parse::parser::attr::InnerAttrPolicy;
use rustc_parse::lexer::StripTokens;
use rustc_parse::parser::{AllowConstBlockItems, FollowedByType, ForceCollect, Parser as RustParser};
use rustc_parse::{new_parser_from_source_str, source_piece_to_stream, unwrap_or_emit_fatal};
use rustc_session::parse::ParseSess;
use rustc_span::{BytePos, FileName, Ident, Span, Symbol, kw, respan, sym};
use thin_vec::ThinVec;

use crate::parser::{self, Parser};
use crate::token::{Kind, Token};
use crate::tree::{Node, NodeId};

// The root file of a crate. A file with no function in it may be a script (statements only).
pub fn parse_file(psess: &ParseSess, path: &Path) -> ast::Crate {
    return read(psess, path, true);
}

// A file that `mod name;` points at: always items, never a script.
pub fn parse_module(psess: &ParseSess, path: &Path) -> ast::Crate {
    return read(psess, path, false);
}

// The inside of a block written in a .crs file that rustc meets again in what a macro handed back
// (tokio::select! { r = f => { … } }): the statements between the braces, read by our parser from the
// file's own text at their own place, and made into rustc's block. rustc_parse calls it through the
// hook set in read().
// English or Korean for our messages: CRUST_LANG (ko or en) when it is set, else the system's language
// (LC_ALL, LC_MESSAGES, LANG). Korean only when it starts with ko.
// 우리 메시지의 언어. CRUST_LANG(ko 나 en)이 있으면 그것, 없으면 시스템 언어. ko 로 시작할 때만 한국어.
fn english() -> bool {
    let read = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let lang = read("CRUST_LANG").or_else(|| read("LC_ALL")).or_else(|| read("LC_MESSAGES")).or_else(|| read("LANG")).unwrap_or_default();

    return !lang.starts_with("ko");
}

// One of our messages, in the language picked above.
// 위에서 고른 언어로 된 우리 메시지 하나.
fn say(ko: &str, en: &str) -> String {
    return if english() { en.to_string() } else { ko.to_string() };
}

fn block_from_source(psess: &ParseSess, span: Span) -> Option<Box<ast::Block>> {
    let source = psess.source_map().span_to_snippet(span).ok()?;
    let tokens = crate::lexer::scan(&source);
    let mut state = parser::start(&source, &tokens);
    let id = parser::blockInside(&mut state);
    // Not ours to read (the Rust body of a macro_rules! written in a .crs file): rustc reads it.
    if state.problems.is_empty() == false {
        return None;
    }
    let lower = Lower { psess, base: span.lo(), source: &source, state: &state, labels: RefCell::new(Vec::new()), label_used: RefCell::new(Vec::new()), made_labels: Cell::new(0), loops: RefCell::new(Vec::new()), opener: RefCell::new(None) };
    let block = lower.block(id);

    crate::macro_blocks::note_block(span.lo(), span.hi(), &block);
    return Some(block);
}

fn read(psess: &ParseSess, path: &Path, script: bool) -> ast::Crate {
    let _ = rustc_parse::CRS_BLOCK.set(block_from_source as fn(&ParseSess, Span) -> Option<Box<ast::Block>>);
    let file = psess.source_map().load_file(path).unwrap_or_else(|error| {
        psess.dcx().fatal(format!("couldn't read `{}`: {error}", path.display()))
    });
    let source: String = file.src.as_ref().map(|text| text.to_string()).unwrap_or_default();
    let tokens = crate::lexer::scan(&source);
    let mut state = parser::start(&source, &tokens);
    let statements = parser::parse(&mut state);
    let lower = Lower { psess, base: file.start_pos, source: &source, state: &state, labels: RefCell::new(Vec::new()), label_used: RefCell::new(Vec::new()), made_labels: Cell::new(0), loops: RefCell::new(Vec::new()), opener: RefCell::new(None) };

    // Our parser's syntax errors, told by rustc with the place in the .crs file.
    for problem in state.problems.iter() {
        lower.tell(problem);
    }
    psess.dcx().abort_if_errors();

    // A file with a function in it is a program: functions, use and mod at its top. A file with none
    // is a row of statements, set into a main() as a script is.
    // A file is a script only when it has something to run and no function: a library root with only
    // mod, use and macro calls in it is a program all the same.
    let program = script == false
        || statements.iter().any(|id| matches!(&state.nodes[*id], Node::Function { .. }))
        || statements.iter().all(|id| lower.runs(*id) == false);
    if program {
        let krate = lower.program(&statements);
        psess.dcx().abort_if_errors();
        return krate;
    }

    let mut items: Vec<Box<ast::Item>> = Vec::new();
    let mut made: Vec<Made> = Vec::new();
    for id in statements.iter() {
        match lower.item(*id) {
            Some(found) => items.push(found),
            None => made.push(lower.statement(*id)),
        }
    }
    psess.dcx().abort_if_errors();

    let mut krate = framed(psess, made);
    krate.items.extend(items);
    return krate;
}

// What every .crs file says of itself: names in camelCase (isDigit, nextToken) are this language's way,
// so rustc is not to call them wrong. The translator puts the same on each item.
fn house_rules(psess: &ParseSess) -> AttrVec {
    let mut parser = unwrap_or_emit_fatal(new_parser_from_source_str(
        psess,
        FileName::Custom(String::from("crs house rules")),
        String::from("#![allow(non_snake_case, unused_labels)]"),
        StripTokens::Nothing,
    ));

    return parser.parse_inner_attributes().unwrap_or_else(|error| {
        error.emit();
        psess.dcx().fatal("the house rules could not be read")
    });
}

// What one of our statements becomes, and so which slot of the frame it takes.
enum Made {
    Declared(Box<ast::Local>),
    Done(Box<ast::Expr>),
    Shown(Box<ast::Expr>),
}

// The frame, read by rustc's parser: a slot for each statement, each later swapped for ours.
//   declaration          let _ = 0;
//   assignment, ++, --   0;
//   anything else        let v = 0; println!("{:?}", v);
fn framed(psess: &ParseSess, made: Vec<Made>) -> ast::Crate {
    let mut text = String::from("#![allow(unused, non_snake_case, unused_labels)]\nfn main() {\n");
    for (n, statement) in made.iter().enumerate() {
        let slot = match statement {
            Made::Declared(_) => String::from("let _ = 0;"),
            Made::Done(_) => String::from("0;"),
            Made::Shown(_) => format!("let v{n} = 0; println!(\"{{:?}}\", v{n});"),
        };
        text.push_str(&format!("    {slot}\n"));
    }
    text.push_str("}\n");

    let mut frame = unwrap_or_emit_fatal(new_parser_from_source_str(
        psess,
        FileName::Custom(String::from("crs frame")),
        text,
        StripTokens::Nothing,
    ));
    let mut krate = frame.parse_crate_mod().unwrap_or_else(|error| {
        error.emit();
        psess.dcx().fatal("the frame of main() could not be read")
    });

    let ItemKind::Fn(main) = &mut krate.items[0].kind else { psess.dcx().fatal("the frame has no main()") };
    let body = main.body.as_mut().expect("main() has a body");
    let mut at = 0;
    for statement in made.into_iter() {
        match statement {
            Made::Declared(local) => {
                body.stmts[at].kind = StmtKind::Let(local);
                at += 1;
            }
            Made::Done(value) => {
                body.stmts[at].kind = StmtKind::Semi(value);
                at += 1;
            }
            Made::Shown(value) => {
                let StmtKind::Let(local) = &mut body.stmts[at].kind else { psess.dcx().fatal("the frame has no let") };
                local.kind = LocalKind::Init(value);
                at += 2;
            }
        }
    }

    return krate;
}

struct Lower<'a> {
    psess: &'a ParseSess,
    base: BytePos,
    source: &'a str,
    state: &'a Parser<'a>,
    // The labels of the choose arms we are inside, the innermost last: a yield breaks out of that one.
    labels: RefCell<Vec<Ident>>,
    // For each of those labels: has a yield used it? An arm no yield leaves gets no label, so a plain
    // break in it still leaves the loop around: None => { break; }.
    label_used: RefCell<Vec<bool>>,
    made_labels: Cell<u32>,
    // The loops we are inside, the innermost last: a label made for it, how many labelled blocks
    // ({ … } done:) we are inside since the loop, and whether a break or continue used the label.
    // Rust wants a label on a break that crosses a labelled block; C does not, so it is added here.
    // 감싸는 loop 들: 만들어 둔 라벨, 그 loop 안에서 들어온 라벨 블록 수, 라벨을 썼는가.
    // Rust 는 라벨 블록을 건너는 break 에 라벨을 요구한다. C 는 아니니 여기서 붙인다.
    loops: RefCell<Vec<(Ident, usize, bool)>>,
    // The items of require's helper, read once.
    opener: RefCell<Option<Vec<Box<ast::Item>>>>,
}

impl<'a> Lower<'a> {
    fn text(&self, token: Token) -> &'a str {
        return &self.source[token.start..token.end];
    }

    // A token's place in rustc's own count of positions: the file's start plus the token's offsets.
    fn span(&self, token: Token) -> Span {
        return Span::with_root_ctxt(self.base + BytePos(token.start as u32), self.base + BytePos(token.end as u32));
    }

    // The place of a line and column (both from 1, the column in characters).
    // One of our parser's syntax errors, told by rustc: the stretch it points at, how to put it right,
    // and that stretch written the right way, shown as a suggestion.
    // 우리 파서의 구문 오류를 rustc 로 알린다: 짚는 범위, 고치는 법, 그 범위를 바르게 쓴 것(제안).
    fn tell(&self, problem: &crate::tree::Problem) {
        let lo = self.base + BytePos(problem.start as u32);
        let hi = self.base + BytePos(problem.end as u32);
        let span = Span::with_root_ctxt(lo, hi);
        let english = english();
        let message = if english { &problem.message.en } else { &problem.message.ko };
        let help = if english { &problem.help.en } else { &problem.help.ko };
        let mut diag = self.psess.dcx().struct_span_err(span, message.clone());
        match &problem.fix {
            Some(fix) => {
                let words = if help.is_empty() { say("이렇게 고칩니다", "write it like this") } else { help.clone() };
                diag.span_suggestion_verbose(span, words, fix.clone(), rustc_errors::Applicability::MachineApplicable);
            }
            None if !help.is_empty() => {
                diag.help(help.clone());
            }
            None => {}
        }
        diag.emit();
    }

    fn place(&self, line: u32, column: u32) -> Span {
        let start: usize = self.source.split_inclusive('\n').take(line as usize - 1).map(|text| text.len()).sum();
        let rest = &self.source[start.min(self.source.len())..];
        let within: usize = rest.chars().take(column as usize - 1).map(|letter| letter.len_utf8()).sum();
        let at = self.base + BytePos((start + within) as u32);

        return Span::with_root_ctxt(at, at + BytePos(1));
    }

    fn made(&self, kind: ExprKind, span: Span) -> Box<ast::Expr> {
        return Box::new(ast::Expr { id: DUMMY_NODE_ID, kind, span, attrs: ThinVec::new(), tokens: None });
    }

    // One statement of ours at the top of the file, sorted into the frame's slots.
    fn statement(&self, id: NodeId) -> Made {
        return match &self.state.nodes[id] {
            Node::Declaration { .. } | Node::Unpack { .. } => Made::Declared(self.local(id)),
            Node::Postfix { .. }
            | Node::Switch { .. }
            | Node::Scoped { .. }
            | Node::WhileMatches { .. }
            | Node::Verbatim { .. }
            | Node::Labeled { .. }
            | Node::Loop { .. }
            | Node::MacroCall { .. }
            | Node::Block { .. }
            | Node::If { .. }
            | Node::While { .. }
            | Node::For { .. }
            | Node::Jump { .. } => Made::Done(self.expr(id)),
            Node::Binary { operator, .. }
                if matches!(self.text(*operator), "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "^=" | "&=" | "|=" | "<<=" | ">>=") =>
            {
                Made::Done(self.expr(id))
            }
            _ => Made::Shown(self.expr(id)),
        };
    }

    // switch and choose: rustc's match. A switch arm's body is its block; a choose arm gives a value, or
    // is a block that gives one with yield (a break out of the arm's own labelled block).
    fn cases(&self, value: NodeId, arms: &[NodeId], valued: bool) -> Box<ast::Expr> {
        let value = self.expr(self.unwrapped(value));
        let arms: ThinVec<ast::Arm> = arms.iter().map(|found| self.arm(*found, valued)).collect();
        let span = value.span;

        return self.made(ExprKind::Match(value, arms, MatchKind::Prefix), span);
    }

    fn arm(&self, id: NodeId, valued: bool) -> ast::Arm {
        let Node::Arm { pattern, guard, body } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not an arm") };
        let pat = self.pat(*pattern);
        let span = pat.span;
        let mut lets: Vec<ast::Stmt> = Vec::new();
        self.typed_bindings(*pattern, &mut lets);
        let guard = guard.map(|found| {
            let cond = self.expr(found);
            let span_with_leading_if = cond.span;
            Box::new(ast::Guard { cond: *cond, span_with_leading_if })
        });
        let body = if valued { self.chosen_arm(*body, lets) } else { self.work_arm(*body, lets) };

        return ast::Arm { attrs: AttrVec::new(), pat, guard, body: Some(body), span, id: DUMMY_NODE_ID, is_placeholder: false };
    }

    // A switch arm: its block, with the typed names given their types first.
    fn work_arm(&self, body: NodeId, lets: Vec<ast::Stmt>) -> Box<ast::Expr> {
        let (inner, label) = match &self.state.nodes[body] {
            Node::Labeled { block, label } => (*block, Some(self.label(*label))),
            _ => (body, None),
        };
        let mut block = self.block(inner);
        for (at, found) in lets.into_iter().enumerate() {
            block.stmts.insert(at, found);
        }
        let span = block.span;

        return self.made(ExprKind::Block(block, label), span);
    }

    // A choose arm: a value, or a block whose yield breaks out of it with the value.
    fn chosen_arm(&self, body: NodeId, lets: Vec<ast::Stmt>) -> Box<ast::Expr> {
        if let Node::Block { .. } = &self.state.nodes[body] {
            let number = self.made_labels.get();
            self.made_labels.set(number + 1);
            // The label takes its place from the block once it is made; place_of() would lower the block
            // early, before the label is there for its yield.
            let mut label = Ident::new(Symbol::intern(&format!("'crs_yield_{number}")), Span::with_root_ctxt(self.base, self.base));
            self.labels.borrow_mut().push(label);
            self.label_used.borrow_mut().push(false);
            let mut block = self.inside_label(|| self.block(body));
            self.labels.borrow_mut().pop();
            let used = self.label_used.borrow_mut().pop().unwrap_or(true);
            label.span = block.span.shrink_to_lo();
            for (at, found) in lets.into_iter().enumerate() {
                block.stmts.insert(at, found);
            }
            let span = block.span;
            let label = if used { Some(ast::Label { ident: label }) } else { None };
            return self.made(ExprKind::Block(block, label), span);
        }

        let value = self.expr(body);
        if lets.is_empty() {
            return value;
        }
        let span = value.span;
        let mut stmts: ThinVec<ast::Stmt> = lets.into_iter().collect();
        stmts.push(ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Expr(value), span });
        let block = self.wrapped(stmts);

        return self.made(ExprKind::Block(block, None), span);
    }

    // A name made with a type in a pattern, u32 n: rustc's pattern has the name alone, and the arm
    // begins with let n: u32 = n; so the type is checked, as for(u32 n in …) does.
    fn typed_bindings(&self, id: NodeId, lets: &mut Vec<ast::Stmt>) {
        match &self.state.nodes[id] {
            Node::PatternBinding { declared, name, shape, mutable, .. } => {
                if let Some(found) = declared {
                    let ident = self.ident(*name);
                    let again = self.made(ExprKind::Path(None, ast::Path::from_ident(ident)), ident.span);
                    let local = Box::new(ast::Local {
                        id: DUMMY_NODE_ID,
                        super_: None,
                        pat: self.binding(*name, *mutable),
                        ty: Some(self.ty(*found)),
                        kind: LocalKind::Init(again),
                        span: ident.span,
                        colon_sp: None,
                        attrs: AttrVec::new(),
                        tokens: None,
                    });
                    lets.push(ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Let(local), span: ident.span });
                }
                if let Some(inner) = shape {
                    self.typed_bindings(*inner, lets);
                }
            }
            Node::PatternTuple { items, .. } | Node::PatternOr { items } => {
                for item in items.iter() {
                    self.typed_bindings(*item, lets);
                }
            }
            Node::PatternStruct { fields, .. } => {
                for field in fields.iter() {
                    self.typed_bindings(*field, lets);
                }
            }
            Node::PatternField { pattern, .. } => self.typed_bindings(*pattern, lets),
            Node::PatternReference { inner, .. } => self.typed_bindings(*inner, lets),
            _ => {}
        }
    }

    // [move] |params| body  →  rustc's closure. A parameter's type, when written, goes after its name;
    // one not written is left to rustc (_), and so is what it gives back.
    fn closure(&self, moving: bool, params: &[NodeId], body: NodeId) -> Box<ast::Expr> {
        let inputs: ThinVec<ast::Param> = params
            .iter()
            .map(|found| {
                let pat = self.pat(*found);
                let ty = self.pattern_type(*found);
                let span = pat.span;
                ast::Param { attrs: AttrVec::new(), ty, pat, id: DUMMY_NODE_ID, span, is_placeholder: false, has_const_keyword: false }
            })
            .collect();
        let body = match &self.state.nodes[body] {
            Node::Block { .. } => {
                let block = self.block(body);
                let span = block.span;
                self.made(ExprKind::Block(block, None), span)
            }
            _ => self.expr(body),
        };
        let span = inputs.first().map(|found| found.span.to(body.span)).unwrap_or(body.span);
        let capture_clause = if moving { ast::CaptureBy::Value { move_kw: span.shrink_to_lo() } } else { ast::CaptureBy::Ref };
        let fn_decl = Box::new(FnDecl { inputs, output: FnRetTy::Default(body.span.shrink_to_lo()) });
        let made = ast::Closure {
            binder: ast::ClosureBinder::NotPresent,
            capture_clause,
            constness: ast::Const::No,
            coroutine_marker: None,
            movability: ast::Movability::Movable,
            fn_decl,
            body,
            fn_decl_span: span,
            fn_arg_span: span,
        };

        return self.made(ExprKind::Closure(Box::new(made)), span);
    }

    // [pub] mod name { items }: a module written in the same file.
    fn module_item(&self, id: NodeId) -> Box<ast::Item> {
        let Node::Module { public, name, items } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not a module") };
        let ident = self.ident(*name);
        let span = ident.span;
        let mut made: ThinVec<Box<ast::Item>> = ThinVec::new();
        for found in items.iter() {
            match self.item(*found).or_else(|| self.macro_item(*found)) {
                Some(item) => made.push(item),
                None => {
                    let span = self.stmt(*found).span;
                    self.psess.dcx().span_err(span, say("문장은 함수 안에 씁니다", "statements go inside a function"));
                }
            }
        }
        let inner = made.first().map(|item| item.span.to(made.last().map(|last| last.span).unwrap_or(item.span))).unwrap_or(span);
        let spans = ModSpans { inner_span: inner, inject_use_span: inner.shrink_to_lo() };
        let kind = ItemKind::Mod(Safety::Default, ident, ast::ModKind::Loaded(made, ast::Inline::Yes, spans));

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(public, span), kind, tokens: None });
    }

    // [unsafe] impl<…> [Trait for] Type [where …] { items }
    fn impl_item(&self, id: NodeId) -> Box<ast::Item> {
        let Node::Impl { unchecked, generics, implemented, target, wheres, items } = &self.state.nodes[id] else {
            self.psess.dcx().fatal("this is not an impl")
        };
        let self_ty = self.ty(*target);
        let span = self_ty.span;
        let safety = if *unchecked { Safety::Unsafe(span.shrink_to_lo()) } else { Safety::Default };
        let of_trait = implemented.map(|found| {
            Box::new(ast::TraitImplHeader {
                defaultness: Defaultness::Implicit,
                safety,
                polarity: ast::ImplPolarity::Positive,
                trait_ref: ast::TraitRef { path: self.type_path(found), ref_id: DUMMY_NODE_ID },
            })
        });
        let items: ThinVec<Box<ast::AssocItem>> = items.iter().map(|found| self.assoc_item(*found)).collect();
        let kind = ItemKind::Impl(ast::Impl { generics: self.generics(generics, wheres, span), constness: ast::Const::No, of_trait, self_ty, items });

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(&None, span), kind, tokens: None });
    }

    // [pub] [unsafe] trait Name<…> [: Supers] [where …] { items }
    fn trait_item(&self, id: NodeId) -> Box<ast::Item> {
        let Node::Trait { public, unchecked, name, generics, supers, wheres, items } = &self.state.nodes[id] else {
            self.psess.dcx().fatal("this is not a trait")
        };
        let ident = self.ident(*name);
        let span = ident.span;
        let made = ast::Trait {
            impl_restriction: ast::ImplRestriction { kind: ast::RestrictionKind::Unrestricted, span: span.shrink_to_lo() },
            constness: ast::Const::No,
            safety: if *unchecked { Safety::Unsafe(span.shrink_to_lo()) } else { Safety::Default },
            is_auto: ast::IsAuto::No,
            ident,
            generics: self.generics(generics, wheres, span),
            bounds: supers.iter().map(|found| self.bound(*found)).collect(),
            items: items.iter().map(|found| self.assoc_item(*found)).collect(),
        };
        let kind = ItemKind::Trait(Box::new(made));

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(public, span), kind, tokens: None });
    }

    // [unsafe] extern "C" { functions with no body, statics with no value }
    fn extern_block(&self, id: NodeId) -> Box<ast::Item> {
        let Node::Extern { unchecked, abi, items } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not an extern block") };
        let span = self.span(*abi);
        let text = self.text(*abi);
        let symbol = Symbol::intern(&text[1..text.len() - 1]);
        let abi = ast::StrLit { symbol, suffix: None, symbol_unescaped: symbol, style: ast::StrStyle::Cooked, span };
        let items: ThinVec<Box<ast::ForeignItem>> = items
            .iter()
            .map(|found| {
                let item = self.item(*found).unwrap_or_else(|| self.psess.dcx().fatal("this cannot stand in an extern block"));
                let ast::Item { attrs, id, span, vis, kind, tokens } = *item;
                let kind = match kind {
                    ItemKind::Fn(found) => ast::ForeignItemKind::Fn(found),
                    ItemKind::Static(found) => ast::ForeignItemKind::Static(found),
                    ItemKind::MacCall(found) => ast::ForeignItemKind::MacCall(found),
                    _ => self.psess.dcx().span_fatal(span, say("extern 블록 안에는 함수와 static 이 옵니다", "only functions and static can go in an extern block")),
                };
                Box::new(ast::Item { attrs, id, span, vis, kind, tokens })
            })
            .collect();
        let safety = if *unchecked { Safety::Unsafe(span.shrink_to_lo()) } else { Safety::Default };
        let kind = ItemKind::ForeignMod(ast::ForeignMod { extern_span: span, safety, abi: Some(abi), items });

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(&None, span), kind, tokens: None });
    }

    // An item inside an impl (or a trait): made as an item at the top would be, then moved over.
    fn assoc_item(&self, id: NodeId) -> Box<ast::AssocItem> {
        let item = self.item(id).unwrap_or_else(|| self.psess.dcx().fatal("this cannot stand in an impl"));
        let ast::Item { attrs, id, span, vis, kind, tokens } = *item;
        let kind = match kind {
            ItemKind::Fn(found) => ast::AssocItemKind::Fn(found),
            ItemKind::Const(found) => ast::AssocItemKind::Const(found),
            ItemKind::TyAlias(found) => ast::AssocItemKind::Type(found),
            ItemKind::MacCall(found) => ast::AssocItemKind::MacCall(found),
            _ => self.psess.dcx().span_fatal(span, say("impl 안에는 함수, const, typedef 가 옵니다", "only functions, const and typedef can go in an impl")),
        };

        return Box::new(ast::Item { attrs, id, span, vis, kind, tokens });
    }

    // A statement of ours as rustc's statements: one, or several for a require … else with a list.
    fn stmts(&self, id: NodeId) -> Vec<ast::Stmt> {
        return match &self.state.nodes[id] {
            Node::Require { .. } => self.require(id),
            _ => vec![self.stmt(id)],
        };
    }

    // A label of ours, done, as rustc's: 'done.
    // A loop's body, with a label ready for a break inside it that crosses a labelled block. The loop
    // gets the label only when such a break used it.
    // loop 의 몸통. 라벨 블록을 건너는 break 가 쓸 라벨을 준비해 두고, 쓰였을 때만 loop 에 붙인다.
    fn looped(&self, lower_body: impl FnOnce() -> Box<ast::Block>) -> (Box<ast::Block>, Option<ast::Label>) {
        let number = self.made_labels.get();
        self.made_labels.set(number + 1);
        let made = Ident::new(Symbol::intern(&format!("'crs_loop_{number}")), Span::with_root_ctxt(self.base, self.base));
        self.loops.borrow_mut().push((made, 0, false));
        let body = lower_body();
        let (mut ident, _, used) = self.loops.borrow_mut().pop().unwrap_or((made, 0, false));
        ident.span = body.span.shrink_to_lo();
        let label = if used { Some(ast::Label { ident }) } else { None };
        return (body, label);
    }

    // A labelled block of the loop we are in: a plain break inside it needs the loop's label.
    // 지금 loop 안의 라벨 블록. 그 안의 그냥 break 에는 loop 의 라벨이 필요하다.
    fn inside_label(&self, lower_block: impl FnOnce() -> Box<ast::Block>) -> Box<ast::Block> {
        if let Some(top) = self.loops.borrow_mut().last_mut() {
            top.1 += 1;
        }
        let block = lower_block();
        if let Some(top) = self.loops.borrow_mut().last_mut() {
            top.1 -= 1;
        }
        return block;
    }

    // The label a plain break or continue takes: the loop's, when a labelled block stands between.
    // 그냥 break 나 continue 가 받는 라벨. 사이에 라벨 블록이 있으면 loop 의 라벨이다.
    fn loop_label(&self) -> Option<ast::Label> {
        let mut loops = self.loops.borrow_mut();
        let top = loops.last_mut()?;
        if top.1 == 0 {
            return None;
        }
        top.2 = true;
        return Some(ast::Label { ident: top.0 });
    }

    fn label(&self, token: Token) -> ast::Label {
        return ast::Label { ident: Ident::new(Symbol::intern(&format!("'{}", self.text(token))), self.span(token)) };
    }

    fn place_of_require(&self, id: NodeId) -> Span {
        let Node::Require { list, .. } = &self.state.nodes[id] else { return Span::with_root_ctxt(self.base, self.base) };
        return list.first().map(|found| self.place_of_required(*found)).unwrap_or(Span::with_root_ctxt(self.base, self.base));
    }

    fn place_of_required(&self, id: NodeId) -> Span {
        let Node::Required { pattern, .. } = &self.state.nodes[id] else { return Span::with_root_ctxt(self.base, self.base) };
        return self.pat(*pattern).span;
    }

    // require …, by its form:
    //   T x = v else { … }           let Some(x): Option<T> = opened(v) else { … };   (one for each in a list)
    //   T x = v catch(E e) { … }     let x: T = match v { Ok(held) => held, Err(e) => { let e: E = e; … } };
    //   T x = v { … } else { … }     if let Some(x) = opened(v) && … { let x: T = x; … } else { … }
    //   T x = v { … } catch(E e) {…} match v { Ok(x) => { let x: T = x; … } Err(e) => { … } }  (one inside the next)
    // opened() lets an Option, a Result and a reference to either be opened the same way.
    fn require(&self, id: NodeId) -> Vec<ast::Stmt> {
        let Node::Require { list, body, error, otherwise } = &self.state.nodes[id] else {
            self.psess.dcx().fatal("this is not a require")
        };
        let pairs: Vec<(NodeId, NodeId)> = list
            .iter()
            .filter_map(|found| match &self.state.nodes[*found] {
                Node::Required { pattern, value } => Some((*pattern, *value)),
                _ => None,
            })
            .collect();

        return match (body, error) {
            (None, None) => pairs.iter().map(|(pattern, value)| self.let_else(*pattern, *value, otherwise.unwrap())).collect(),
            (None, Some(caught)) => pairs.iter().map(|(pattern, value)| self.let_caught(*pattern, *value, *caught, otherwise.unwrap())).collect(),
            (Some(run), None) => vec![self.expr_stmt(self.if_present(&pairs, *run, *otherwise))],
            (Some(run), Some(caught)) => vec![self.expr_stmt(self.match_ok(&pairs, *run, *caught, otherwise.unwrap()))],
        };
    }

    fn expr_stmt(&self, value: Box<ast::Expr>) -> ast::Stmt {
        let span = value.span;
        return ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Expr(value), span };
    }

    fn let_else(&self, pattern: NodeId, value: NodeId, otherwise: NodeId) -> ast::Stmt {
        let pat = self.some_pat(self.pat(pattern), "option", "Option", "Some");
        let span = pat.span;
        let ty = self.global_ty(&["core", "option", "Option"], self.pattern_type(pattern), span);
        let init = self.opened(self.expr(value), span, None);
        let local = Box::new(ast::Local {
            id: DUMMY_NODE_ID,
            super_: None,
            pat,
            ty: Some(ty),
            kind: LocalKind::InitElse(init, self.block(otherwise)),
            span,
            colon_sp: None,
            attrs: AttrVec::new(),
            tokens: None,
        });

        return ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Let(local), span };
    }

    fn let_caught(&self, pattern: NodeId, value: NodeId, caught: NodeId, otherwise: NodeId) -> ast::Stmt {
        let pat = self.pat(pattern);
        let span = pat.span;
        let held = Ident::new(Symbol::intern(HELD), span);
        let again = self.made(ExprKind::Path(None, ast::Path::from_ident(held)), span);
        let ok = ast::Arm {
            attrs: AttrVec::new(),
            pat: self.some_pat(Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode::NONE, held, None), span }), "result", "Result", "Ok"),
            guard: None,
            body: Some(again),
            span,
            id: DUMMY_NODE_ID,
            is_placeholder: false,
        };
        let failed = self.err_arm(caught, otherwise);
        let init = self.made(ExprKind::Match(self.expr(value), ThinVec::from([ok, failed]), MatchKind::Prefix), span);
        let local = Box::new(ast::Local {
            id: DUMMY_NODE_ID,
            super_: None,
            pat,
            ty: Some(self.pattern_type(pattern)),
            kind: LocalKind::Init(init),
            span,
            colon_sp: None,
            attrs: AttrVec::new(),
            tokens: None,
        });

        return ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Let(local), span };
    }

    // Err(e) => { let e: E = e; … }
    fn err_arm(&self, caught: NodeId, otherwise: NodeId) -> ast::Arm {
        let pat = self.some_pat(self.pat(caught), "result", "Result", "Err");
        let span = pat.span;
        let block = self.block_with_types(otherwise, caught);
        let body = self.made(ExprKind::Block(block, None), span);

        return ast::Arm { attrs: AttrVec::new(), pat, guard: None, body: Some(body), span, id: DUMMY_NODE_ID, is_placeholder: false };
    }

    // if let Some(a) = opened(x, A) && let Some(b) = opened(y, B) { … } else { … }
    fn if_present(&self, pairs: &[(NodeId, NodeId)], run: NodeId, otherwise: Option<NodeId>) -> Box<ast::Expr> {
        let mut test: Option<Box<ast::Expr>> = None;
        for (pattern, value) in pairs.iter() {
            let pat = self.some_pat(self.pat(*pattern), "option", "Option", "Some");
            let span = pat.span;
            let opened = self.opened(self.expr(*value), span, Some(self.pattern_type(*pattern)));
            let one = self.made(ExprKind::Let(pat, opened, span, Recovered::No), span);
            test = Some(match test {
                None => one,
                Some(before) => {
                    let joined = before.span.to(span);
                    self.made(ExprKind::Binary(respan(span, BinOpKind::And), before, one), joined)
                }
            });
        }
        let test = test.unwrap_or_else(|| self.psess.dcx().fatal("require has nothing to take"));
        let block = self.block(run);
        let span = test.span.to(block.span);
        let otherwise = otherwise.map(|found| {
            let block = self.block(found);
            let span = block.span;
            self.made(ExprKind::Block(block, None), span)
        });

        return self.made(ExprKind::If(test, block, otherwise), span);
    }

    // match x { Ok(a) => { match y { Ok(b) => { … } Err(e) => { … } } } Err(e) => { … } }
    fn match_ok(&self, pairs: &[(NodeId, NodeId)], run: NodeId, caught: NodeId, otherwise: NodeId) -> Box<ast::Expr> {
        let mut inner: Option<Box<ast::Expr>> = None;
        for (pattern, value) in pairs.iter().rev() {
            let mut lets: Vec<ast::Stmt> = Vec::new();
            self.typed_bindings(*pattern, &mut lets);
            let mut block = match inner {
                None => self.block(run),
                Some(found) => {
                    let span = found.span;
                    self.wrapped(ThinVec::from([ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Expr(found), span }]))
                }
            };
            for (at, found) in lets.into_iter().enumerate() {
                block.stmts.insert(at, found);
            }
            let pat = self.some_pat(self.pat(*pattern), "result", "Result", "Ok");
            let span = pat.span;
            let body = self.made(ExprKind::Block(block, None), span);
            let ok = ast::Arm { attrs: AttrVec::new(), pat, guard: None, body: Some(body), span, id: DUMMY_NODE_ID, is_placeholder: false };
            let failed = self.err_arm(caught, otherwise);
            inner = Some(self.made(ExprKind::Match(self.expr(*value), ThinVec::from([ok, failed]), MatchKind::Prefix), span));
        }

        return inner.unwrap_or_else(|| self.psess.dcx().fatal("require has nothing to take"));
    }

    // ::core::<module>::<kind>::<case>(inner): Some(x), Ok(x), Err(e).
    fn some_pat(&self, inner: Box<ast::Pat>, module: &str, kind: &str, case: &str) -> Box<ast::Pat> {
        let span = inner.span;
        let path = self.global_path(&["core", module, kind, case], span);

        return Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::TupleStruct(None, path, ThinVec::from([*inner])), span });
    }

    // ::a::b::c
    fn global_path(&self, names: &[&str], span: Span) -> ast::Path {
        let mut segments = ThinVec::from([PathSegment::path_root(span)]);
        for name in names.iter() {
            segments.push(PathSegment::from_ident(Ident::new(Symbol::intern(name), span)));
        }

        return ast::Path { span, segments };
    }

    // ::a::b::Kind<inner>
    fn global_ty(&self, names: &[&str], inner: Box<ast::Ty>, span: Span) -> Box<ast::Ty> {
        let mut path = self.global_path(names, span);
        let args = AngleBracketedArgs { span, args: ThinVec::from([AngleBracketedArg::Arg(GenericArg::Type(inner))]) };
        if let Some(segment) = path.segments.last_mut() {
            segment.args = Some(Box::new(GenericArgs::AngleBracketed(args)));
        }

        return Box::new(ast::Ty { id: DUMMY_NODE_ID, kind: TyKind::Path(None, path), span });
    }

    // { trait CrsRequire<T> { … } impl … ; CrsRequire::crs_require(value) }: an Option, a Result, or a
    // reference to either, opened as an Option. Each kind has one impl, so rustc picks the one that fits.
    // With a type, the value is first held under that type: { …; let __crs_found: Option<T> = …; __crs_found }.
    // So the name a require makes is checked where it is taken out, and needs no second let in the block.
    fn opened(&self, value: Box<ast::Expr>, span: Span, ty: Option<Box<ast::Ty>>) -> Box<ast::Expr> {
        let mut stmts: ThinVec<ast::Stmt> = self
            .require_items()
            .into_iter()
            .map(|item| ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Item(item), span })
            .collect();
        let callee = ast::Path {
            span,
            segments: ThinVec::from([
                PathSegment::from_ident(Ident::new(Symbol::intern(OPENER), span)),
                PathSegment::from_ident(Ident::new(Symbol::intern(OPEN), span)),
            ]),
        };
        let taken = self.made(ExprKind::Path(None, ast::Path::from_ident(Ident::new(Symbol::intern(VALUE), span))), span);
        let call = self.made(ExprKind::Call(self.made(ExprKind::Path(None, callee), span), ThinVec::from([taken])), span);
        let last = match ty {
            Some(found) => {
                let held = Ident::new(Symbol::intern(FOUND), span);
                let local = Box::new(ast::Local {
                    id: DUMMY_NODE_ID,
                    super_: None,
                    pat: Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode::NONE, held, None), span }),
                    ty: Some(self.global_ty(&["core", "option", "Option"], found, span)),
                    kind: LocalKind::Init(call),
                    span,
                    colon_sp: None,
                    attrs: AttrVec::new(),
                    tokens: None,
                });
                stmts.push(ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Let(local), span });
                self.made(ExprKind::Path(None, ast::Path::from_ident(held)), span)
            }
            None => call,
        };
        stmts.push(ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Expr(last), span });
        let block = Box::new(ast::Block { stmts, id: DUMMY_NODE_ID, rules: BlockCheckMode::Default, span });

        // The value goes into a match first, not into the block: then what it borrows for a while (a
        // borrow_mut() guard) lives on to the end of the if, as in Rust's if let. In the last line of a block
        // it would be dropped at the end of the block (Rust 2024).
        // 값은 블록이 아니라 match 에 먼저 넣는다. 그래야 잠깐 빌린 것(borrow_mut() 가드)이 Rust 의 if let
        // 처럼 if 가 끝날 때까지 산다. 블록의 마지막 줄에 두면 블록이 끝날 때 버려진다(Rust 2024).
        let inner = self.made(ExprKind::Block(block, None), span);
        let named = Ident::new(Symbol::intern(VALUE), span);
        let arm = ast::Arm {
            attrs: AttrVec::new(),
            pat: Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode::NONE, named, None), span }),
            guard: None,
            body: Some(inner),
            span,
            id: DUMMY_NODE_ID,
            is_placeholder: false,
        };

        return self.made(ExprKind::Match(value, ThinVec::from([arm]), MatchKind::Prefix), span);
    }

    // The trait and its impls that opened() puts in front of the value, read once by rustc's parser.
    fn require_items(&self) -> Vec<Box<ast::Item>> {
        if let Some(found) = self.opener.borrow().as_ref() {
            return found.clone();
        }
        let mut parser = unwrap_or_emit_fatal(new_parser_from_source_str(
            self.psess,
            FileName::Custom(String::from("crs require")),
            String::from(REQUIRE_ITEMS),
            StripTokens::Nothing,
        ));
        let mut items: Vec<Box<ast::Item>> = Vec::new();
        loop {
            match parser.parse_item(ForceCollect::No, AllowConstBlockItems::DoesNotMatter) {
                Ok(Some(item)) => items.push(item),
                Ok(None) => break,
                Err(error) => {
                    error.emit();
                    self.psess.dcx().fatal("the require helper could not be read");
                }
            }
        }
        *self.opener.borrow_mut() = Some(items.clone());

        return items;
    }

    // <T, 'a, …> of ours as rustc's generic arguments.
    fn generic_args(&self, arguments: &[NodeId], span: Span) -> Box<GenericArgs> {
        let args: ThinVec<AngleBracketedArg> = arguments
            .iter()
            .map(|argument| match &self.state.nodes[*argument] {
                Node::Lifetime { token } => AngleBracketedArg::Arg(GenericArg::Lifetime(ast::Lifetime {
                    id: DUMMY_NODE_ID,
                    ident: Ident::new(Symbol::intern(self.text(*token)), self.span(*token)),
                })),
                // Item = u32
                Node::TypeConstraint { name, value } => {
                    let ident = self.ident(*name);
                    let ty = self.ty(*value);
                    let span = ident.span.to(ty.span);
                    AngleBracketedArg::Constraint(ast::AssocItemConstraint {
                        id: DUMMY_NODE_ID,
                        ident,
                        gen_args: None,
                        kind: ast::AssocItemConstraintKind::Equality { term: ast::Term::Ty(ty) },
                        span,
                    })
                }
                // ::<{ N - 16 }>
                Node::ConstArgument { value } => {
                    AngleBracketedArg::Arg(GenericArg::Const(AnonConst { id: DUMMY_NODE_ID, value: self.expr(*value) }))
                }
                _ => AngleBracketedArg::Arg(GenericArg::Type(self.ty(*argument))),
            })
            .collect();

        return Box::new(GenericArgs::AngleBracketed(AngleBracketedArgs { span, args }));
    }

    // The type a pattern spells out: (usize at, &str text) is (usize, &str). What it does not spell
    // out (auto, _, a shape with a path) is left to rustc: _.
    fn pattern_type(&self, id: NodeId) -> Box<ast::Ty> {
        let span = self.place_of_pattern(id);
        let kind = match &self.state.nodes[id] {
            Node::PatternBinding { declared: Some(found), shape: None, .. } => return self.ty(*found),
            // |(_, span)| : no type written anywhere, so rustc works it out (a tuple type here would be wrong
            // when the value is a reference to a tuple).
            // 어디에도 타입이 없으면 rustc 가 알아낸다(값이 튜플의 참조일 때 튜플 타입은 틀린다).
            _ if self.pattern_has_type(id) == false => TyKind::Infer,
            Node::PatternTuple { path: None, items } => TyKind::Tup(items.iter().map(|item| self.pattern_type(*item)).collect()),
            Node::PatternReference { mutable, inner } => {
                let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
                TyKind::Ref(None, self.pattern_type(*inner), changing)
            }
            _ => TyKind::Infer,
        };

        return Box::new(ast::Ty { id: DUMMY_NODE_ID, kind, span });
    }

    // Whether a type is written somewhere in a parameter's pattern: (i32 a, auto b).
    // 매개변수 패턴 어딘가에 타입이 적혀 있는가.
    fn pattern_has_type(&self, id: NodeId) -> bool {
        return match &self.state.nodes[id] {
            Node::PatternBinding { declared, shape: None, .. } => declared.is_some(),
            Node::PatternTuple { path: None, items } => items.iter().any(|item| self.pattern_has_type(*item)),
            Node::PatternReference { inner, .. } => self.pattern_has_type(*inner),
            _ => false,
        };
    }

    fn place_of_pattern(&self, id: NodeId) -> Span {
        return self.pat(id).span;
    }

    // A loop's block with the names its pattern declares with a type declared again at its top.
    fn block_with_types(&self, body: NodeId, pattern: NodeId) -> Box<ast::Block> {
        let mut lets: Vec<ast::Stmt> = Vec::new();
        self.typed_bindings(pattern, &mut lets);
        let mut block = self.block(body);
        for (at, found) in lets.into_iter().enumerate() {
            block.stmts.insert(at, found);
        }

        return block;
    }

    // A pattern of ours as rustc's.
    fn pat(&self, id: NodeId) -> Box<ast::Pat> {
        let (kind, span) = match &self.state.nodes[id] {
            Node::PatternWild { token } => (PatKind::Wild, self.span(*token)),
            Node::PatternRest { token } => (PatKind::Rest, self.span(*token)),
            // Type _ : a place with a type and no name.
            Node::PatternBinding { name, shape: None, .. } if self.text(*name) == "_" => (PatKind::Wild, self.span(*name)),
            Node::PatternBinding { byRef, mutable, name, shape, .. } => {
                let ident = self.ident(*name);
                let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
                let mode = if *byRef {
                    BindingMode(ByRef::Yes(Pinnedness::Not, changing), Mutability::Not)
                } else {
                    BindingMode(ByRef::No, changing)
                };
                (PatKind::Ident(mode, ident, shape.map(|found| self.pat(found))), ident.span)
            }
            Node::PatternValue { value } => match &self.state.nodes[*value] {
                Node::Leaf { token } if token.kind == Kind::Identifier && matches!(self.text(*token), "true" | "false") == false => {
                    let mut segments = ThinVec::new();
                    let span = self.path(*value, &mut segments);
                    (PatKind::Path(None, ast::Path { span, segments }), span)
                }
                Node::Path { .. } => {
                    let mut segments = ThinVec::new();
                    let span = self.path(*value, &mut segments);
                    (PatKind::Path(None, ast::Path { span, segments }), span)
                }
                Node::Binary { operator, left, right } => {
                    let low = self.expr(*left);
                    let high = self.expr(*right);
                    let span = low.span.to(high.span);
                    let end = if self.text(*operator) == "..=" { RangeEnd::Included(RangeSyntax::DotDotEq) } else { RangeEnd::Excluded };
                    (PatKind::Range(Some(low), Some(high), respan(self.span(*operator), end)), span)
                }
                _ => {
                    let value = self.expr(*value);
                    let span = value.span;
                    (PatKind::Expr(value), span)
                }
            },
            Node::PatternTuple { path, items } => {
                let items: ThinVec<ast::Pat> = items.iter().map(|item| *self.pat(*item)).collect();
                match path {
                    Some(found) => {
                        let mut segments = ThinVec::new();
                        let span = self.path(*found, &mut segments);
                        (PatKind::TupleStruct(None, ast::Path { span, segments }, items), span)
                    }
                    None => {
                        let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                        (PatKind::Tuple(items), span)
                    }
                }
            }
            Node::PatternStruct { path, fields, rest } => {
                let mut segments = ThinVec::new();
                let span = self.path(*path, &mut segments);
                let fields: ThinVec<PatField> = fields
                    .iter()
                    .map(|found| {
                        let Node::PatternField { name, pattern, shorthand } = &self.state.nodes[*found] else {
                            self.psess.dcx().fatal("this is not a field of a pattern")
                        };
                        let ident = self.ident(*name);
                        let pat = self.pat(*pattern);
                        let span = ident.span.to(pat.span);
                        PatField { ident, pat, is_shorthand: *shorthand, attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, is_placeholder: false }
                    })
                    .collect();
                let rest = if *rest { PatFieldsRest::Rest(span) } else { PatFieldsRest::None };
                (PatKind::Struct(None, ast::Path { span, segments }, fields, rest), span)
            }
            Node::PatternReference { mutable, inner } => {
                let inner = self.pat(*inner);
                let span = inner.span;
                let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
                (PatKind::Ref(inner, Pinnedness::Not, changing), span)
            }
            Node::PatternOr { items } => {
                let items: ThinVec<ast::Pat> = items.iter().map(|item| *self.pat(*item)).collect();
                let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                (PatKind::Or(items), span)
            }
            _ => self.psess.dcx().fatal("this is not a pattern"),
        };

        return Box::new(ast::Pat { id: DUMMY_NODE_ID, kind, span });
    }

    // A program: its functions, use and mod. A statement out here has no place to run.
    fn program(&self, statements: &[NodeId]) -> ast::Crate {
        let mut items: ThinVec<Box<ast::Item>> = ThinVec::new();
        let mut attrs = house_rules(self.psess);
        for id in statements.iter() {
            match self.item(*id) {
                Some(mut found) => {
                    // #![…] is about the whole file, not the item it stands in front of: it goes up to the crate.
                    let (inner, outer): (AttrVec, AttrVec) = found.attrs.drain(..).partition(|mark| mark.style == ast::AttrStyle::Inner);
                    attrs.extend(inner);
                    found.attrs = outer;
                    items.push(found);
                }
                None => match self.macro_item(*id) {
                    // name!( … ); at the top of a program: an item, as in Rust (impl_Integer!(u8, …);).
                    Some(found) => items.push(found),
                    None => {
                        let span = self.stmt(*id).span;
                        self.psess.dcx().span_err(span, say("문장은 함수 안에 씁니다", "statements go inside a function"));
                    }
                },
            }
        }
        let whole = Span::with_root_ctxt(self.base, self.base + BytePos(self.source.len() as u32));

        return ast::Crate {
            id: DUMMY_NODE_ID,
            attrs,
            items,
            spans: ModSpans { inner_span: whole, inject_use_span: whole.shrink_to_lo() },
            is_placeholder: false,
        };
    }

    // One thing at the top of the file as an item, or None when it is a statement.
    fn item(&self, id: NodeId) -> Option<Box<ast::Item>> {
        let mut found = self.item_made(id);

        // An enum (names only) is compared with == and copied like an int: it gets PartialEq, Eq, Clone
        // and Copy, all but those its own #[derive(…)] already has.
        let inner = match &self.state.nodes[id] {
            Node::Attributed { item, .. } => *item,
            _ => id,
        };
        if let (Node::Enumeration { plain: true, .. }, Some(made)) = (&self.state.nodes[inner], found.as_mut()) {
            self.add_derives(made);
        }

        return found;
    }

    // #[derive(PartialEq, Eq, Clone, Copy)] for an enum, without the ones already derived.
    fn add_derives(&self, item: &mut Box<ast::Item>) {
        let mut have: Vec<String> = Vec::new();
        for attr in item.attrs.iter() {
            if attr.has_name(sym::derive) {
                for inner in attr.meta_item_list().unwrap_or_default().iter() {
                    if let Some(ident) = inner.ident() {
                        have.push(ident.name.to_string());
                    }
                }
            }
        }
        let missing: Vec<&str> = ENUM_DERIVES.iter().copied().filter(|name| have.iter().any(|found| found == name) == false).collect();
        if missing.is_empty() {
            return;
        }
        let text = format!("#[derive({})]", missing.join(", "));
        // The source map hands back the first text it was given under a name, so each list has its own name.
        let name = FileName::Custom(format!("crs enum {}", missing.join(" ")));
        let mut parser = unwrap_or_emit_fatal(new_parser_from_source_str(self.psess, name, text, StripTokens::Nothing));
        let attr = parser.parse_attribute(InnerAttrPolicy::Permitted).unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().fatal("the derives of an enum could not be read")
        });
        item.attrs.push(attr);
    }

    fn item_made(&self, id: NodeId) -> Option<Box<ast::Item>> {
        return match &self.state.nodes[id] {
            Node::Function { .. } => Some(self.function(id)),
            Node::Verbatim { first, last } if self.is_item(*first, *last) => Some(self.verbatim_item(id)),
            Node::Struct { .. } | Node::Enumeration { .. } | Node::Alias { .. } | Node::Constant { .. } => Some(self.declared_item(id)),
            Node::Impl { .. } => Some(self.impl_item(id)),
            Node::Module { .. } => Some(self.module_item(id)),
            Node::TraitType { .. } => Some(self.declared_item(id)),
            Node::Trait { .. } => Some(self.trait_item(id)),
            Node::Extern { .. } => Some(self.extern_block(id)),
            Node::Attributed { attributes, item } => {
                let mut found = self.item_made(*item)
                    .or_else(|| self.macro_item(*item))
                    .unwrap_or_else(|| self.psess.dcx().fatal("an attribute stands in front of a statement"));
                let marks: Vec<ast::Attribute> = attributes.iter().map(|mark| self.attribute(*mark)).collect();
                // The item starts at its first attribute. A derive that reads the item again gets every token
                // at this place, and derive(Diagnostic) checks a message's indent against its column.
                // 항목은 첫 속성에서 시작한다. derive(Diagnostic) 는 이 열로 메시지 들여쓰기를 검사한다.
                if let Some(first) = marks.first() {
                    found.span = first.span.with_hi(found.span.hi());
                }
                found.attrs.extend(marks);
                Some(found)
            }
            _ => None,
        };
    }

    // An attribute, #[…], read by rustc's own parser from the file as written.
    fn attribute(&self, id: NodeId) -> ast::Attribute {
        // /// text or //! text: made right here, rustc's parser only reads #[…].
        if let Node::Verbatim { first, .. } = &self.state.nodes[id] {
            let token = self.state.tokens[*first];
            if token.kind == Kind::DocComment {
                return self.doc_comment(token);
            }
        }
        let mut parser = self.rust_parser(id);

        return parser.parse_attribute(InnerAttrPolicy::Permitted).unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this attribute")
        });
    }

    fn doc_comment(&self, token: Token) -> ast::Attribute {
        let text = self.text(token);
        let style = if text.starts_with("//!") || text.starts_with("/*!") { ast::AttrStyle::Inner } else { ast::AttrStyle::Outer };
        let (kind, body) = if text.starts_with("//") {
            (token::CommentKind::Line, &text[3..])
        } else {
            (token::CommentKind::Block, &text[3..text.len() - 2])
        };

        return ast::attr::mk_doc_comment(&self.psess.attr_id_generator, kind, style, Symbol::intern(body), self.span(token));
    }

    // pub as it was written: pub(crate), pub(in path) and the rest are read by rustc itself.
    fn visibility(&self, public: &Option<Token>, at: Span) -> Visibility {
        let Some(word) = public else {
            return Visibility { kind: VisibilityKind::Inherited, span: at.shrink_to_lo() };
        };
        let text = &self.source[word.start..word.end];
        if text == "pub" {
            return Visibility { kind: VisibilityKind::Public, span: self.span(*word) };
        }
        let stream = unwrap_or_emit_fatal(source_piece_to_stream(self.psess, text, self.base + BytePos(word.start as u32)));
        let mut parser = RustParser::new(self.psess, stream, None);
        let found = parser.parse_visibility(FollowedByType::No).unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this pub")
        });

        return found;
    }

    // <'a, T> of ours: lifetimes and plain type names.
    // <'a, Clone T = u8, const usize N> and where … of ours as rustc's generics.
    fn generics(&self, params: &[NodeId], wheres: &[NodeId], at: Span) -> Generics {
        let params: ThinVec<GenericParam> = params.iter().map(|found| self.generic_param(*found)).collect();
        let predicates: ThinVec<ast::WherePredicate> = wheres.iter().map(|found| self.where_predicate(*found)).collect();
        let where_clause = ast::WhereClause { has_where_token: predicates.is_empty() == false, predicates, span: at };

        return Generics { params, where_clause, span: at };
    }

    fn generic_param(&self, id: NodeId) -> GenericParam {
        if let Node::Attributed { attributes, item } = &self.state.nodes[id] {
            let mut found = self.generic_param(*item);
            found.attrs.extend(attributes.iter().map(|mark| self.attribute(*mark)));
            return found;
        }
        let (name, bounds, kind) = match &self.state.nodes[id] {
            Node::GenericLifetime { name, bounds } => (*name, bounds.clone(), GenericParamKind::Lifetime),
            Node::GenericType { bounds, name, fallback } => {
                (*name, bounds.clone(), GenericParamKind::Type { default: fallback.map(|found| self.ty(found)) })
            }
            Node::GenericConst { declared, name, fallback } => {
                let ty = self.ty(*declared);
                let default = fallback.map(|found| AnonConst { id: DUMMY_NODE_ID, value: self.expr(found) });
                (*name, Vec::new(), GenericParamKind::Const { ty, span: self.span(*name), default })
            }
            _ => self.psess.dcx().fatal("this is not a generic parameter"),
        };

        return GenericParam {
            id: DUMMY_NODE_ID,
            ident: Ident::new(Symbol::intern(self.text(name)), self.span(name)),
            attrs: AttrVec::new(),
            bounds: bounds.iter().map(|found| self.bound(*found)).collect(),
            is_placeholder: false,
            kind,
            colon_span: None,
        };
    }

    // Bounds Type  →  Type: Bounds;  'a: 'b stays.
    fn where_predicate(&self, id: NodeId) -> ast::WherePredicate {
        // for<'a> … : the lifetimes go on the condition.
        if let Node::ForLifetimes { params, inner } = &self.state.nodes[id] {
            let mut found = self.where_predicate(*inner);
            if let ast::WherePredicateKind::BoundPredicate(predicate) = &mut found.kind {
                predicate.bound_generic_params = params.iter().map(|param| self.generic_param(*param)).collect();
            }
            return found;
        }
        let Node::WherePredicate { bounds, bounded } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not a where predicate") };
        let bounds: ast::GenericBounds = bounds.iter().map(|found| self.bound(*found)).collect();
        let (kind, span) = match &self.state.nodes[*bounded] {
            Node::Lifetime { token } => {
                let lifetime = self.lifetime(*token);
                let span = lifetime.ident.span;
                (ast::WherePredicateKind::RegionPredicate(ast::WhereRegionPredicate { lifetime, bounds }), span)
            }
            _ => {
                let bounded_ty = self.ty(*bounded);
                let span = bounded_ty.span;
                (ast::WherePredicateKind::BoundPredicate(ast::WhereBoundPredicate { bound_generic_params: ThinVec::new(), bounded_ty, bounds }), span)
            }
        };

        return ast::WherePredicate { attrs: AttrVec::new(), kind, id: DUMMY_NODE_ID, span, is_placeholder: false };
    }

    // What a type must have: a trait (Clone, IntoIterator<Item = u32>, Fn(u32) -> u32) or a lifetime.
    fn bound(&self, id: NodeId) -> ast::GenericBound {
        // for<'a> Fn(&'a u8): the lifetimes go on the trait.
        if let Node::ForLifetimes { params, inner } = &self.state.nodes[id] {
            let mut found = self.bound(*inner);
            if let ast::GenericBound::Trait(poly) = &mut found {
                poly.bound_generic_params = params.iter().map(|param| self.generic_param(*param)).collect();
            }
            return found;
        }
        if let Node::Lifetime { token } = &self.state.nodes[id] {
            return ast::GenericBound::Outlives(self.lifetime(*token));
        }
        let path = self.type_path(id);
        let span = path.span;
        let trait_ref = ast::TraitRef { path, ref_id: DUMMY_NODE_ID };

        return ast::GenericBound::Trait(ast::PolyTraitRef {
            bound_generic_params: ThinVec::new(),
            modifiers: ast::TraitBoundModifiers::NONE,
            trait_ref,
            span,
            parens: ast::Parens::No,
        });
    }

    fn lifetime(&self, token: Token) -> ast::Lifetime {
        return ast::Lifetime { id: DUMMY_NODE_ID, ident: Ident::new(Symbol::intern(self.text(token)), self.span(token)) };
    }

    // The path of a named type, with its generic arguments: Vec<u8>, IntoIterator<Item = u32>, Fn(u32) -> u32.
    fn type_path(&self, id: NodeId) -> ast::Path {
        return match &self.state.nodes[id] {
            Node::TypePath { names, arguments } => {
                let mut segments: ThinVec<PathSegment> = names.iter().map(|name| PathSegment::from_ident(self.ident(*name))).collect();
                let first = names.first().map(|name| self.span(*name)).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                let last = names.last().map(|name| self.span(*name)).unwrap_or(first);
                if arguments.is_empty() == false {
                    let generic = self.generic_args(arguments, last);
                    if let Some(segment) = segments.last_mut() {
                        segment.args = Some(generic);
                    }
                }
                ast::Path { span: first.to(last), segments }
            }
            Node::TypeCallable { names, inputs, output } => {
                let mut segments: ThinVec<PathSegment> = names.iter().map(|name| PathSegment::from_ident(self.ident(*name))).collect();
                let first = names.first().map(|name| self.span(*name)).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                let last = names.last().map(|name| self.span(*name)).unwrap_or(first);
                let inputs: ThinVec<ast::Param> = inputs
                    .iter()
                    .map(|found| {
                        let ty = self.ty(*found);
                        let span = ty.span;
                        let pat = Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Missing, span });
                        ast::Param { attrs: AttrVec::new(), ty, pat, id: DUMMY_NODE_ID, span, is_placeholder: false, has_const_keyword: false }
                    })
                    .collect();
                let output = match output {
                    Some(found) => FnRetTy::Ty(self.ty(*found)),
                    None => FnRetTy::Default(last.shrink_to_hi()),
                };
                let args = ast::ParenthesizedArgs { span: last, inputs, inputs_span: last, output };
                if let Some(segment) = segments.last_mut() {
                    segment.args = Some(Box::new(GenericArgs::Parenthesized(args)));
                }
                ast::Path { span: first.to(last), segments }
            }
            _ => self.psess.dcx().fatal("a trait is named by a path"),
        };
    }

    // [pub] Type name;  →  [pub] name: Type
    fn member(&self, id: NodeId) -> FieldDef {
        if let Node::Attributed { attributes, item } = &self.state.nodes[id] {
            let mut found = self.member(*item);
            found.attrs.extend(attributes.iter().map(|mark| self.attribute(*mark)));
            return found;
        }
        // [pub] Type of a tuple struct: a field with no name.
        if let Node::TupleMember { public, declared } = &self.state.nodes[id] {
            let ty = self.ty(*declared);
            let span = ty.span;
            return FieldDef { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(public, span), extras: None, ident: None, ty, is_placeholder: false };
        }
        let Node::Member { public, declared, name, fallback } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not a member") };
        let ident = self.ident(*name);
        let ty = self.ty(*declared);
        let span = ty.span.to(ident.span);
        // Token token = Token::dummy(); : the default goes where rustc keeps a field's default value.
        // 필드의 기본값은 rustc 가 필드 기본값을 두는 자리로 간다.
        let extras = fallback.map(|found| {
            Box::new(ast::FieldDefExtras {
                safety: ast::Safety::Default,
                mut_restriction: ast::MutRestriction { kind: ast::RestrictionKind::Unrestricted, span: rustc_span::DUMMY_SP },
                default: Some(AnonConst { id: DUMMY_NODE_ID, value: self.typed(found, Some(*declared)) }),
            })
        });

        return FieldDef {
            attrs: AttrVec::new(),
            id: DUMMY_NODE_ID,
            span,
            vis: self.visibility(public, span),
            extras,
            ident: Some(ident),
            ty,
            is_placeholder: false,
        };
    }

    // struct, enum and variant, typedef, const and static.
    fn declared_item(&self, id: NodeId) -> Box<ast::Item> {
        let (public, ident, kind) = match &self.state.nodes[id] {
            Node::Struct { public, name, generics, fields, tuple, unit, wheres } => {
                let ident = self.ident(*name);
                let fields: ThinVec<FieldDef> = fields.iter().map(|found| self.member(*found)).collect();
                let data = if *tuple {
                    VariantData::Tuple(fields, DUMMY_NODE_ID)
                } else if *unit {
                    VariantData::Unit(DUMMY_NODE_ID)
                } else {
                    VariantData::Struct { fields, recovered: Recovered::No }
                };
                (public, ident, ItemKind::Struct(ident, self.generics(generics, wheres, ident.span), data))
            }
            Node::Enumeration { public, name, generics, cases, .. } => {
                let ident = self.ident(*name);
                let variants: ThinVec<Variant> = cases.iter().map(|found| self.case(*found)).collect();
                (public, ident, ItemKind::Enum(ident, self.generics(generics, &[], ident.span), EnumDef { variants }))
            }
            Node::Alias { public, target, name } => {
                let ident = self.ident(*name);
                let alias = TyAlias {
                    defaultness: Defaultness::Implicit,
                    ident,
                    generics: Generics::default(),
                    after_where_clause: Default::default(),
                    bounds: ThinVec::new(),
                    ty: Some(self.ty(*target)),
                };
                (public, ident, ItemKind::TyAlias(Box::new(alias)))
            }
            // typedef [bounds] Name; in a trait  →  type Name[: bounds];
            Node::TraitType { bounds, name } => {
                let ident = self.ident(*name);
                let alias = TyAlias {
                    defaultness: Defaultness::Implicit,
                    ident,
                    generics: Generics::default(),
                    after_where_clause: Default::default(),
                    bounds: bounds.iter().map(|found| self.bound(*found)).collect(),
                    ty: None,
                };
                (&None, ident, ItemKind::TyAlias(Box::new(alias)))
            }
            Node::Constant { public, keyword, mutable, declared, name, value } => {
                let ident = self.ident(*name);
                let ty = self.ty(*declared);
                let value = value.map(|found| self.typed(found, Some(*declared)));
                let kind = if self.text(*keyword) == "static" {
                    let mutability = if *mutable { Mutability::Mut } else { Mutability::Not };
                    ItemKind::Static(Box::new(StaticItem { ident, ty, safety: Safety::Default, mutability, expr: value, define_opaque: None, eii_impl: Default::default() }))
                } else {
                    ItemKind::Const(Box::new(ConstItem {
                        defaultness: Defaultness::Implicit,
                        ident,
                        generics: Generics::default(),
                        ty,
                        body: value,
                        define_opaque: None,
                    }))
                };
                (public, ident, kind)
            }
            _ => self.psess.dcx().fatal("this is not an item"),
        };
        let span = ident.span;

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(public, span), kind, tokens: None });
    }

    // A case: Name, Name = value, Name(Type, …), Name { Type field; … }.
    fn case(&self, id: NodeId) -> Variant {
        if let Node::Attributed { attributes, item } = &self.state.nodes[id] {
            let mut found = self.case(*item);
            found.attrs.extend(attributes.iter().map(|mark| self.attribute(*mark)));
            return found;
        }
        let Node::Case { name, fields, types, value } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not a case") };
        let ident = self.ident(*name);
        let data = if fields.is_empty() == false {
            VariantData::Struct { fields: fields.iter().map(|found| self.member(*found)).collect(), recovered: Recovered::No }
        } else if types.is_empty() == false {
            let items: ThinVec<FieldDef> = types
                .iter()
                .map(|found| match &self.state.nodes[*found] {
                    // A field read as a tuple struct's is, with its attributes.
                    Node::TupleMember { .. } | Node::Attributed { .. } => self.member(*found),
                    _ => {
                        let ty = self.ty(*found);
                        let span = ty.span;
                        FieldDef { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis: self.visibility(&None, span), extras: None, ident: None, ty, is_placeholder: false }
                    }
                })
                .collect();
            VariantData::Tuple(items, DUMMY_NODE_ID)
        } else {
            VariantData::Unit(DUMMY_NODE_ID)
        };
        let disr_expr = value.map(|found| AnonConst { id: DUMMY_NODE_ID, value: self.expr(found) });

        return Variant { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span: ident.span, vis: self.visibility(&None, ident.span), ident, data, disr_expr, is_placeholder: false };
    }

    // A value given to a place of a known type. A { … } list becomes what that type asks for:
    //   [T; N] and {a, b}       an array, each item given T
    //   [T; N] and {x} alone    the array filled with x
    //   a struct type and { name = value, … }   that struct
    fn typed(&self, value: NodeId, ty: Option<NodeId>) -> Box<ast::Expr> {
        // [ … ] given an array type: each item gets the element type, so [ { name = … }, … ] knows its
        // struct and [{0}, {1}] knows what to fill.
        if let (Node::Array { items }, Some(Node::TypeArray { element, .. })) = (&self.state.nodes[value], ty.map(|found| &self.state.nodes[found])) {
            let items: ThinVec<Box<ast::Expr>> = items.iter().map(|item| self.typed(*item, Some(*element))).collect();
            let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
            return self.made(ExprKind::Array(items), span);
        }
        let Node::Braced { items } = &self.state.nodes[value] else { return self.expr(value) };
        let span = self.place_of(value);

        // What the braces hold says what they are (6.4, 6.5): { value } always fills, whatever the type
        // (a typedef may hide the array), { a, b, c } lists the items of an array, and a list with
        // name = value in it is a struct value. The type, when it is known, gives the length and the
        // type of the items.
        let known = ty.map(|found| &self.state.nodes[found]);
        let element = match known {
            Some(Node::TypeArray { element, .. }) => Some(*element),
            _ => None,
        };
        // Only name = value (or .. for the defaults) makes a struct value; a name alone is the variable of
        // that name: {IAC, WILL}.
        let named = items.iter().any(|item| matches!(&self.state.nodes[self.unmarked(*item)], Node::Named { value: Some(_), .. } | Node::RestOfFields { .. }));

        if named == false && items.len() == 1 {
            let item = self.named_value(items[0], element);
            let length = match known {
                Some(Node::TypeArray { length, .. }) => self.expr(*length),
                _ => self.made(ExprKind::Underscore, span),
            };
            return self.made(ExprKind::Repeat(item, AnonConst { id: DUMMY_NODE_ID, value: length }), span);
        }

        if named == false {
            let items: ThinVec<Box<ast::Expr>> = items.iter().map(|item| self.named_value(*item, element)).collect();
            return self.made(ExprKind::Array(items), span);
        }

        return match known {
            Some(Node::TypePath { names, .. }) => {
                let segments: ThinVec<PathSegment> = names.iter().map(|name| PathSegment::from_ident(self.ident(*name))).collect();
                self.struct_value(ast::Path { span, segments }, items, span)
            }
            _ => self.psess.dcx().span_fatal(span, say("{ name = value } 목록은 구조체 타입을 아는 자리에만 씁니다", "a { name = value } list goes only where the struct type is known")),
        };
    }

    // An item of a list: name alone is the variable of that name; otherwise the value, given its type.
    fn named_value(&self, id: NodeId, ty: Option<NodeId>) -> Box<ast::Expr> {
        return match &self.state.nodes[id] {
            Node::Named { name, value: None } => {
                let ident = self.ident(*name);
                self.made(ExprKind::Path(None, ast::Path::from_ident(ident)), ident.span)
            }
            _ => self.typed(id, ty),
        };
    }

    // Path { name = value, name, … }
    fn struct_value(&self, path: ast::Path, fields: &[NodeId], span: Span) -> Box<ast::Expr> {
        // .. at the end: the fields not written take their defaults.
        // 끝의 .. : 적지 않은 필드는 기본값을 받는다.
        let rest = fields.iter().find_map(|found| match &self.state.nodes[*found] {
            Node::RestOfFields { token } => Some(StructRest::Rest(self.span(*token))),
            _ => None,
        });
        let fields: ThinVec<ExprField> = fields
            .iter()
            .filter(|found| !matches!(&self.state.nodes[**found], Node::RestOfFields { .. }))
            .map(|found| self.field_value(*found, span))
            .collect();
        let value = StructExpr { qself: None, path, fields, rest: rest.unwrap_or(StructRest::None) };

        return self.made(ExprKind::Struct(Box::new(value)), span);
    }

    // One field of a struct value: name = value or a name alone, with the attributes put in front of it.
    // 구조체 값의 필드 하나. 앞에 붙은 속성도 함께 옮긴다.
    fn field_value(&self, id: NodeId, span: Span) -> ExprField {
        return match &self.state.nodes[id] {
            Node::Attributed { attributes, item } => {
                let mut field = self.field_value(*item, span);
                field.attrs.extend(attributes.iter().map(|mark| self.attribute(*mark)));
                field
            }
            Node::Named { name, value } => {
                let ident = self.ident(*name);
                let (expr, is_shorthand) = match value {
                    Some(given) => (self.typed(*given, None), false),
                    None => (self.made(ExprKind::Path(None, ast::Path::from_ident(ident)), ident.span), true),
                };
                let span = ident.span.to(expr.span);
                ExprField { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, ident, expr, is_shorthand, is_placeholder: false }
            }
            _ => self.psess.dcx().span_fatal(span, say("구조체 값에는 `이름 = 값`이나 이름 하나만 옵니다", "a struct value takes name = value or a name alone")),
        };
    }

    // The node under its attributes, or the node itself when it has none.
    // 속성 아래의 노드. 속성이 없으면 그 노드 그대로.
    fn unmarked(&self, id: NodeId) -> NodeId {
        return match &self.state.nodes[id] {
            Node::Attributed { item, .. } => *item,
            _ => id,
        };
    }

    // A rough place for a node, for an error or a span: the place of its first token we can find.
    fn place_of(&self, id: NodeId) -> Span {
        return match &self.state.nodes[id] {
            Node::Braced { items } => items.first().map(|item| self.place_of(*item)).unwrap_or(Span::with_root_ctxt(self.base, self.base)),
            Node::Named { name, .. } => self.span(*name),
            _ => self.expr(id).span,
        };
    }

    // [pub] ReturnType name(Type a, mut Type b) { … }  →  [pub] fn name(a: Type, mut b: Type) -> ReturnType { … }
    fn function(&self, id: NodeId) -> Box<ast::Item> {
        let Node::Function { public, constant, waits, unchecked, abi, returns, name, generics, params, wheres, body } = &self.state.nodes[id] else {
            self.psess.dcx().fatal("this is not a function")
        };
        let ident = self.ident(*name);
        let inputs: ThinVec<ast::Param> = params.iter().map(|found| self.param(*found)).collect();
        // A function only declared (in a trait, an extern block) has no body.
        let body = body.map(|found| self.block(found));
        let end = body.as_ref().map(|found| found.span).unwrap_or(ident.span);
        let output = self.returned(*returns, end.shrink_to_lo());
        let span = ident.span.to(end);
        // const u32 two() { … }  →  const fn two() -> u32 { … }: rustc checks what its body may do.
        let mut header = FnHeader::default();
        if *constant {
            header.constness = ast::Const::Yes(ident.span.shrink_to_lo());
        }
        // async u32 read() { … }  →  async fn read() -> u32 { … }
        if *waits {
            header.coroutine_marker = Some(ast::CoroutineMarker::new(ast::CoroutineKind::Async, ident.span.shrink_to_lo()));
        }
        // unsafe u8 peeked(…)  →  unsafe fn peeked(…) -> u8
        if *unchecked {
            header.safety = Safety::Unsafe(ident.span.shrink_to_lo());
        }
        // extern "C" u32 doubled(…)  →  extern "C" fn doubled(…) -> u32
        if let Some(found) = abi {
            let span = self.span(*found);
            let text = self.text(*found);
            let symbol = Symbol::intern(&text[1..text.len() - 1]);
            let lit = ast::StrLit { symbol, suffix: None, symbol_unescaped: symbol, style: ast::StrStyle::Cooked, span };
            header.ext = Extern::Explicit(lit, span);
        }
        let sig = FnSig { header, decl: Box::new(FnDecl { inputs, output }), span: ident.span };
        let function = ast::Fn {
            defaultness: Defaultness::Implicit,
            ident,
            generics: self.generics(generics, wheres, ident.span),
            sig,
            contract: None,
            define_opaque: None,
            body,
            eii_impl: Default::default(),
        };
        let vis = self.visibility(public, ident.span);

        return Box::new(ast::Item { attrs: AttrVec::new(), id: DUMMY_NODE_ID, span, vis, kind: ItemKind::Fn(Box::new(function)), tokens: None });
    }

    // What a function gives back: void is nothing, noreturn is never, anything else is that type.
    fn returned(&self, id: NodeId, at: Span) -> FnRetTy {
        if let Node::TypePath { names, arguments } = &self.state.nodes[id] {
            if names.len() == 1 && arguments.is_empty() {
                match self.text(names[0]) {
                    "void" => return FnRetTy::Default(at),
                    "noreturn" => {
                        let span = self.span(names[0]);
                        return FnRetTy::Ty(Box::new(ast::Ty { id: DUMMY_NODE_ID, kind: TyKind::Never, span }));
                    }
                    _ => {}
                }
            }
        }

        return FnRetTy::Ty(self.ty(id));
    }

    fn param(&self, id: NodeId) -> ast::Param {
        // &self, &mut self, self, mut self
        if let Node::SelfParam { reference, mutable, lifetime, token } = &self.state.nodes[id] {
            let span = self.span(*token);
            let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
            let kind = if *reference {
                ast::SelfKind::Region(lifetime.map(|found| self.lifetime(found)), changing)
            } else {
                ast::SelfKind::Value(changing)
            };
            return ast::Param::from_self(AttrVec::new(), respan(span, kind), Ident::new(kw::SelfLower, span));
        }
        let Node::Param { declared, pattern } = &self.state.nodes[id] else {
            self.psess.dcx().fatal("this is not a parameter")
        };
        // (i32 a, i32 b) has its types inside the pattern: they are gathered into (i32, i32).
        let ty = match declared {
            Some(found) => self.ty(*found),
            None => self.pattern_type(*pattern),
        };
        let pat = self.pat(*pattern);
        let span = ty.span.to(pat.span);

        return ast::Param { attrs: AttrVec::new(), ty, pat, id: DUMMY_NODE_ID, span, is_placeholder: false, has_const_keyword: false };
    }

    // Is the piece that starts at token `first` an item (use, mod, pub …) rather than a macro call?
    fn is_item(&self, first: usize, last: usize) -> bool {
        let tokens = &self.state.tokens;
        let word = matches!(self.text(tokens[first]), "use" | "mod" | "pub" | "union" | "extern");
        // name! { … }, std::thread_local! { … }, macro_rules! name { … }, or name!( … ); kept with
        // its ; (inside an impl)
        let called = match self.bang_of(first, last) {
            Some(bang) => {
                bang + 1 < tokens.len()
                    && (self.text(tokens[bang + 1]) == "{" || tokens[bang + 1].kind == Kind::Identifier || self.text(tokens[last]) == ";")
            }
            None => false,
        };

        return word || called;
    }

    // Does this statement do something when it is run? Items, kept pieces and macro calls do not count:
    // a file made only of them is no script.
    fn runs(&self, id: NodeId) -> bool {
        return match &self.state.nodes[id] {
            Node::Attributed { item, .. } => self.runs(*item),
            Node::Function { .. }
            | Node::Struct { .. }
            | Node::Enumeration { .. }
            | Node::Alias { .. }
            | Node::Constant { .. }
            | Node::Impl { .. }
            | Node::Trait { .. }
            | Node::Extern { .. }
            | Node::Module { .. }
            | Node::TraitType { .. }
            | Node::Verbatim { .. } => false,
            _ => true,
        };
    }

    // The ! of a macro call after its path: name!, a::b::name!, ::a::name!.
    fn bang_of(&self, first: usize, last: usize) -> Option<usize> {
        let tokens = &self.state.tokens;
        let mut at = if self.text(tokens[first]) == "::" { first + 1 } else { first };
        while at < last {
            if tokens[at].kind != Kind::Identifier {
                return None;
            }
            match self.text(tokens[at + 1]) {
                "!" => return Some(at + 1),
                "::" => at += 2,
                _ => return None,
            }
        }
        return None;
    }

    // A macro call kept as written, name!( … ), read as an item with the ; after it.
    fn macro_item(&self, id: NodeId) -> Option<Box<ast::Item>> {
        let Node::Verbatim { first, last } = &self.state.nodes[id] else { return None };
        let tokens = &self.state.tokens;
        if self.bang_of(*first, *last).is_none() {
            return None;
        }
        let end = if *last + 1 < tokens.len() && self.text(tokens[*last + 1]) == ";" { *last + 1 } else { *last };
        let mut parser = self.rust_parser_over(*first, end);
        let found = parser.parse_item(ForceCollect::No, AllowConstBlockItems::DoesNotMatter).unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this piece")
        });

        return found;
    }

    // The tokens from first to last, as written, read again by rustc's lexer with their real places.
    fn rust_parser_over(&self, first: usize, last: usize) -> RustParser<'a> {
        let start = self.state.tokens[first].start;
        let end = self.state.tokens[last].end;
        let stream = unwrap_or_emit_fatal(source_piece_to_stream(self.psess, &self.source[start..end], self.base + BytePos(start as u32)));

        return RustParser::new(self.psess, stream, None);
    }

    // A piece of the file kept as written: rustc's own lexer reads it again, with its real places.
    fn rust_parser(&self, id: NodeId) -> RustParser<'a> {
        let Node::Verbatim { first, last } = &self.state.nodes[id] else { self.psess.dcx().fatal("this is not kept as written") };
        let start = self.state.tokens[*first].start;
        let end = self.state.tokens[*last].end;
        let stream = unwrap_or_emit_fatal(source_piece_to_stream(self.psess, &self.source[start..end], self.base + BytePos(start as u32)));

        return RustParser::new(self.psess, stream, None);
    }

    fn verbatim_item(&self, id: NodeId) -> Box<ast::Item> {
        let mut parser = self.rust_parser(id);
        let found = parser.parse_item(ForceCollect::No, AllowConstBlockItems::DoesNotMatter).unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this piece")
        });

        return found.unwrap_or_else(|| self.psess.dcx().fatal("an item was expected here"));
    }

    // name!(…) of a macro that takes values. An argument written the way Rust writes it stays as
    // written. An argument in a form of ours is made into rustc's tree first and bound to a hidden
    // name, and the macro is given that name:
    //   println!("{}", n is 0..=9)  →  match (&(match n { 0..=9 => true, _ => false }),) { (__crs0,) => println!("{}", *__crs0) }
    // println!, format!, assert_eq! and the like only borrow what they are given, so they get a
    // reference. vec! and dbg! keep it, and so does the writer of write!: they get the value.
    fn macro_call(&self, first: usize, last: usize, name: Token, arguments: &[NodeId]) -> Box<ast::Expr> {
        let start = self.state.tokens[first].start;
        let end = self.state.tokens[last].end;
        let stream = unwrap_or_emit_fatal(source_piece_to_stream(self.psess, &self.source[start..end], self.base + BytePos(start as u32)));
        // println!("{token.line}"): the wide places of a format string are named first (places.crs).
        // 서식 문자열의 넓은 자리에 먼저 이름을 붙인다.
        let stream = crate::places::widened(self.psess, self.text(name), stream);
        let keeps = matches!(self.text(name), "vec" | "dbg");
        let mut bound: Vec<Bound> = Vec::new();
        let values: Vec<NodeId> = arguments
            .iter()
            .filter_map(|argument| match &self.state.nodes[*argument] {
                Node::MacroArgument { value, .. } => Some(*value),
                _ => None,
            })
            .collect();
        // Once one argument is bound, the others are bound too, in the order they are written, so
        // they are worked out in that order still. Only what does nothing when it is read (a name, a
        // field, a literal) stays in the call.
        let binds = values.iter().any(|value| self.is_plain(*value) == false);

        for (index, argument) in arguments.iter().enumerate() {
            let Node::MacroArgument { first, last, value } = &self.state.nodes[*argument] else { continue };
            if binds == false || self.is_still(*value) {
                continue;
            }
            let lo = self.base + BytePos(self.state.tokens[*first].start as u32);
            let hi = self.base + BytePos(self.state.tokens[*last].end as u32);
            let by_value = keeps || (index == 0 && matches!(self.text(name), "write" | "writeln"));
            let hidden = Symbol::intern(&format!("__crs{}", bound.len()));
            bound.push(Bound { lo, hi, hidden, span: Span::with_root_ctxt(lo, hi), value: self.expr(*value), by_value, written: false });
        }

        // Every argument is the way Rust writes it: the call goes to rustc as it stands.
        if bound.is_empty() {
            return self.rust_expr(stream);
        }

        let trees: Vec<TokenTree> = stream
            .iter()
            .map(|tree| match tree {
                TokenTree::Delimited(dspan, spacing, delim, inner) => {
                    TokenTree::Delimited(*dspan, *spacing, *delim, self.swapped(inner, &mut bound))
                }
                _ => tree.clone(),
            })
            .collect();
        let call = self.rust_expr(TokenStream::new(trees));
        let span = call.span;
        let mut values: ThinVec<Box<ast::Expr>> = ThinVec::new();
        let mut names: ThinVec<ast::Pat> = ThinVec::new();
        for found in bound.into_iter() {
            let value = if found.by_value {
                found.value
            } else {
                self.made(ExprKind::AddrOf(BorrowKind::Ref, Mutability::Not, found.value), found.span)
            };
            values.push(value);
            names.push(ast::Pat {
                id: DUMMY_NODE_ID,
                kind: PatKind::Ident(BindingMode::NONE, Ident::new(found.hidden, found.span), None),
                span: found.span,
            });
        }
        let pat = Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Tuple(names), span });
        let arm = ast::Arm { attrs: AttrVec::new(), pat, guard: None, body: Some(call), span, id: DUMMY_NODE_ID, is_placeholder: false };
        let scrutinee = self.made(ExprKind::Tup(values), span);

        return self.made(ExprKind::Match(scrutinee, ThinVec::from([arm]), MatchKind::Prefix), span);
    }

    // The tokens inside a macro call's brackets, with each bound argument's tokens put out and its
    // hidden name (*__crsN, or __crsN for a value) put in their place.
    fn swapped(&self, inner: &TokenStream, bound: &mut Vec<Bound>) -> TokenStream {
        let mut trees: Vec<TokenTree> = Vec::new();
        for tree in inner.iter() {
            let lo = tree.span().lo();
            match bound.iter_mut().find(|found| found.lo <= lo && lo < found.hi) {
                Some(found) => {
                    if found.written == false {
                        if found.by_value == false {
                            trees.push(TokenTree::token_alone(token::TokenKind::Star, found.span));
                        }
                        trees.push(TokenTree::token_alone(token::TokenKind::Ident(found.hidden, token::IdentKind::Normal), found.span));
                        found.written = true;
                    }
                }
                None => trees.push(tree.clone()),
            }
        }

        return TokenStream::new(trees);
    }

    // Does reading this value do nothing more than read it? A name, a path, a field of one, a literal.
    fn is_still(&self, id: NodeId) -> bool {
        return match &self.state.nodes[id] {
            Node::Leaf { token } => token.kind != Kind::RawString && self.text(*token) != "void",
            Node::Field { object, .. } | Node::Path { object, .. } | Node::Generic { object, .. } => self.is_still(*object),
            _ => false,
        };
    }

    // Does this value read the same in Rust? Then a macro can be given it as written.
    fn is_plain(&self, id: NodeId) -> bool {
        return match &self.state.nodes[id] {
            Node::Leaf { token } => token.kind != Kind::RawString && self.text(*token) != "void",
            Node::Group { inner } => self.is_plain(*inner),
            Node::Array { items } | Node::Tuple { items } => items.iter().all(|item| self.is_plain(*item)),
            Node::Prefix { operand, .. } | Node::Borrow { operand, .. } => self.is_plain(*operand),
            Node::Await { value, .. } | Node::Try { value, .. } => self.is_plain(*value),
            Node::Binary { operator, left, right } => !matches!(self.text(*operator), "in" | "~in") && self.is_plain(*left) && self.is_plain(*right),
            Node::Call { callee, arguments } => self.is_plain(*callee) && arguments.iter().all(|item| self.is_plain(*item)),
            Node::Index { object, index } => self.is_plain(*object) && self.is_plain(*index),
            Node::Field { object, .. } | Node::Path { object, .. } | Node::Generic { object, .. } => self.is_plain(*object),
            Node::Cast { value, .. } => self.is_plain(*value),
            Node::Verbatim { .. } => true,
            // A closure whose parameters are plain names reads the same in Rust.
            Node::Closure { params, body, .. } => {
                params.iter().all(|found| match &self.state.nodes[*found] {
                    Node::PatternBinding { declared: None, shape: None, byRef: false, .. } | Node::PatternWild { .. } => true,
                    _ => false,
                }) && self.is_plain(*body)
            }
            Node::MacroCall { arguments, .. } => arguments.iter().all(|item| match &self.state.nodes[*item] {
                Node::MacroArgument { value, .. } => self.is_plain(*value),
                _ => true,
            }),
            _ => false,
        };
    }

    fn rust_expr(&self, stream: TokenStream) -> Box<ast::Expr> {
        let mut parser = RustParser::new(self.psess, stream, None);

        return parser.parse_expr().unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this macro call")
        });
    }

    fn verbatim_expr(&self, id: NodeId) -> Box<ast::Expr> {
        let mut parser = self.rust_parser(id);

        return parser.parse_expr().unwrap_or_else(|error| {
            error.emit();
            self.psess.dcx().abort_if_errors();
            self.psess.dcx().fatal("rustc could not read this piece")
        });
    }

    // One statement of ours inside a block.
    fn stmt(&self, id: NodeId) -> ast::Stmt {
        let kind = match &self.state.nodes[id] {
            Node::Declaration { .. } | Node::Unpack { .. } => StmtKind::Let(self.local(id)),
            Node::Block { .. } | Node::If { .. } | Node::While { .. } | Node::For { .. } | Node::Scoped { .. } | Node::WhileMatches { .. } => StmtKind::Expr(self.expr(id)),
            Node::Switch { .. } => StmtKind::Semi(self.expr(id)),
            Node::Labeled { .. } | Node::Unsafe { .. } | Node::Loop { .. } => StmtKind::Expr(self.expr(id)),
            Node::Require { .. } => {
                let mut found = self.require(id);
                if found.len() != 1 {
                    self.psess.dcx().span_fatal(self.place_of_require(id), say("require … else 는 블록 안에 한 문장으로 씁니다", "require … else is written as one statement inside a block"));
                }
                return found.remove(0);
            }
            // #[cfg(…)] on a statement: the statement keeps it.
            Node::Attributed { attributes, item } if self.runs(*item) => {
                let mut found = self.stmt(*item);
                let marks: Vec<ast::Attribute> = attributes.iter().map(|mark| self.attribute(*mark)).collect();
                match &mut found.kind {
                    StmtKind::Let(local) => local.attrs.extend(marks),
                    StmtKind::Expr(e) | StmtKind::Semi(e) => e.attrs.extend(marks),
                    StmtKind::Item(item) => item.attrs.extend(marks),
                    StmtKind::MacCall(mac) => mac.attrs.extend(marks),
                    StmtKind::Empty => {}
                }
                return found;
            }
            // An item inside a function: const, use, struct, a function of its own …
            _ if self.runs(id) == false => match self.item(id) {
                Some(found) => StmtKind::Item(found),
                None => StmtKind::Semi(self.expr(id)),
            },
            _ => StmtKind::Semi(self.expr(id)),
        };
        let span = match &kind {
            StmtKind::Let(local) => local.span,
            StmtKind::Item(found) => found.span,
            StmtKind::Expr(found) | StmtKind::Semi(found) => found.span,
            _ => Span::with_root_ctxt(self.base, self.base),
        };

        return ast::Stmt { id: DUMMY_NODE_ID, kind, span };
    }

    // A block of ours: its statements. A body that is one statement and no block is made a block.
    fn block(&self, id: NodeId) -> Box<ast::Block> {
        let stmts: ThinVec<ast::Stmt> = match &self.state.nodes[id] {
            Node::Block { statements } => statements.iter().flat_map(|found| self.stmts(*found)).collect(),
            _ => self.stmts(id).into_iter().collect(),
        };

        return self.wrapped(stmts);
    }

    fn wrapped(&self, stmts: ThinVec<ast::Stmt>) -> Box<ast::Block> {
        let first = stmts.first().map(|found| found.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
        let last = stmts.last().map(|found| found.span).unwrap_or(first);

        return Box::new(ast::Block { stmts, id: DUMMY_NODE_ID, rules: BlockCheckMode::Default, span: first.to(last) });
    }

    // A block whose value is one expression: the arms of cond => a else b.
    fn valued(&self, id: NodeId) -> Box<ast::Block> {
        let value = self.expr(self.unwrapped(id));
        let span = value.span;

        return self.wrapped(ThinVec::from([ast::Stmt { id: DUMMY_NODE_ID, kind: StmtKind::Expr(value), span }]));
    }

    // A node with any ( ) round it taken off: (x) as a condition is just x to rustc.
    fn unwrapped(&self, id: NodeId) -> NodeId {
        return match &self.state.nodes[id] {
            Node::Group { inner } => self.unwrapped(*inner),
            _ => id,
        };
    }

    // A declaration of ours: let [mut] name[: Type] [= value];
    fn local(&self, id: NodeId) -> Box<ast::Local> {
        return match &self.state.nodes[id] {
            Node::Declaration { mutable, declared, name, value } => {
                let ident = self.ident(*name);
                let binding = if *mutable { BindingMode::MUT } else { BindingMode::NONE };
                let pat = Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Ident(binding, ident, None), span: ident.span });
                let ty = declared.map(|found| self.ty(found));
                let kind = match value {
                    Some(found) => LocalKind::Init(self.typed(*found, *declared)),
                    None => LocalKind::Decl,
                };
                let span = match &kind {
                    LocalKind::Init(found) => ident.span.to(found.span),
                    _ => ident.span,
                };
                Box::new(ast::Local {
                    id: DUMMY_NODE_ID,
                    super_: None,
                    pat,
                    ty,
                    kind,
                    span,
                    colon_sp: None,
                    attrs: AttrVec::new(),
                    tokens: None,
                })
            }
            // pattern = value;  →  let pattern[: the types written in it] = value;
            Node::Unpack { pattern, value } => {
                let pat = self.pat(*pattern);
                let ty = self.pattern_type(*pattern);
                let init = self.expr(*value);
                let span = pat.span.to(init.span);
                Box::new(ast::Local {
                    id: DUMMY_NODE_ID,
                    super_: None,
                    pat,
                    ty: Some(ty),
                    kind: LocalKind::Init(init),
                    span,
                    colon_sp: None,
                    attrs: AttrVec::new(),
                    tokens: None,
                })
            }
            _ => self.psess.dcx().fatal("this is not a declaration"),
        };
    }

    // A binding name in a pattern: name, or mut name.
    fn binding(&self, name: Token, mutable: bool) -> Box<ast::Pat> {
        let ident = self.ident(name);
        let mode = if mutable { BindingMode::MUT } else { BindingMode::NONE };

        return Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Ident(mode, ident, None), span: ident.span });
    }

    // A type of ours as rustc's.
    fn ty(&self, id: NodeId) -> Box<ast::Ty> {
        let (kind, span) = match &self.state.nodes[id] {
            // <Type as Trait>::Name<…>
            Node::TypeQualified { target, traitPath, names, arguments } => {
                let target = self.ty(*target);
                let mut span = target.span;
                let mut segments: ThinVec<PathSegment> = ThinVec::new();
                let mut position = 0;
                if let Some(found) = traitPath {
                    let path = self.type_path(*found);
                    position = path.segments.len();
                    span = span.to(path.span);
                    segments.extend(path.segments);
                }
                for name in names.iter() {
                    segments.push(PathSegment::from_ident(self.ident(*name)));
                    span = span.to(self.span(*name));
                }
                if !arguments.is_empty() {
                    let args = self.generic_args(arguments, span);
                    if let Some(last) = segments.last_mut() {
                        last.args = Some(args);
                    }
                }
                let qself = Box::new(ast::QSelf { ty: target, path_span: span, position });
                (TyKind::Path(Some(qself), ast::Path { span, segments }), span)
            }
            // _ : the compiler works the type out.
            Node::TypePath { names, arguments } if names.len() == 1 && arguments.is_empty() && self.text(names[0]) == "_" => {
                (TyKind::Infer, self.span(names[0]))
            }
            // void and noreturn stand for () and ! wherever a type does: Result<void>.
            Node::TypePath { names, arguments } if names.len() == 1 && arguments.is_empty() && matches!(self.text(names[0]), "void" | "noreturn") => {
                let span = self.span(names[0]);
                let kind = if self.text(names[0]) == "void" { TyKind::Tup(ThinVec::new()) } else { TyKind::Never };
                (kind, span)
            }
            // auto name[N]: the items' type is left to rustc.
            Node::TypeInfer { token } => (TyKind::Infer, self.span(*token)),
            // impl Bounds, dyn Bounds
            Node::TypeTrait { dynamic, bounds } => {
                let bounds: ast::GenericBounds = bounds.iter().map(|found| self.bound(*found)).collect();
                let span = bounds.first().map(|found| found.span()).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                let kind = if *dynamic { TyKind::TraitObject(bounds, ast::TraitObjectSyntax::Dyn) } else { TyKind::ImplTrait(DUMMY_NODE_ID, bounds) };
                (kind, span)
            }
            Node::TypePath { .. } | Node::TypeCallable { .. } => {
                let path = self.type_path(id);
                let span = path.span;
                (TyKind::Path(None, path), span)
            }
            // The span starts at the & , as rustc's own does: its messages put 'a right after it.
            // In &&str the one token makes two references; the inner one starts at the second &.
            Node::TypeReference { ampersand, lifetime, mutable, inner } => {
                let outer = matches!(&self.state.nodes[*inner], Node::TypeReference { ampersand: inside, .. } if inside.start == ampersand.start);
                let mut start = self.span(*ampersand).lo();
                if self.text(*ampersand) == "&&" && !outer {
                    start = start + BytePos(1);
                }
                let inner = self.ty(*inner);
                let span = inner.span.with_lo(start);
                let lifetime = lifetime.map(|token| ast::Lifetime {
                    id: DUMMY_NODE_ID,
                    ident: Ident::new(Symbol::intern(self.text(token)), self.span(token)),
                });
                let mutability = if *mutable { Mutability::Mut } else { Mutability::Not };
                (TyKind::Ref(lifetime, inner, mutability), span)
            }
            // *const T, *mut T
            Node::TypePointer { mutable, inner } => {
                let inner = self.ty(*inner);
                let span = inner.span;
                let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
                (TyKind::Ptr(inner, changing), span)
            }
            Node::TypeSlice { element } => {
                let element = self.ty(*element);
                let span = element.span;
                (TyKind::Slice(element), span)
            }
            Node::TypeArray { element, length } => {
                let element = self.ty(*element);
                let length = self.expr(*length);
                let span = element.span.to(length.span);
                (TyKind::Array(element, AnonConst { id: DUMMY_NODE_ID, value: length }), span)
            }
            // The span takes in the parentheses: rustc's lint that drops them works from it.
            Node::TypeGroup { open, inner, close } => {
                let inner = self.ty(*inner);
                let span = self.span(*open).to(self.span(*close));
                (TyKind::Paren(inner), span)
            }
            Node::TypeTuple { items } => {
                let items: ThinVec<Box<ast::Ty>> = items.iter().map(|item| self.ty(*item)).collect();
                let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                (TyKind::Tup(items), span)
            }
            Node::TypeFunction { returns, params } => {
                let inputs: ThinVec<ast::Param> = params
                    .iter()
                    .map(|found| {
                        let ty = self.ty(*found);
                        let span = ty.span;
                        let pat = Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Missing, span });
                        ast::Param { attrs: AttrVec::new(), ty, pat, id: DUMMY_NODE_ID, span, is_placeholder: false, has_const_keyword: false }
                    })
                    .collect();
                let span = inputs.first().map(|found| found.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                let output = self.returned(*returns, span);
                let decl = Box::new(FnDecl { inputs, output });
                let pointer = FnPtrTy { safety: Safety::Default, ext: Extern::None, generic_params: ThinVec::new(), decl, decl_span: span };
                (TyKind::FnPtr(Box::new(pointer)), span)
            }
            _ => self.psess.dcx().fatal("this is not a type"),
        };

        return Box::new(ast::Ty { id: DUMMY_NODE_ID, kind, span });
    }

    fn all(&self, ids: &[NodeId]) -> ThinVec<Box<ast::Expr>> {
        return ids.iter().map(|id| self.expr(*id)).collect();
    }

    fn expr(&self, id: NodeId) -> Box<ast::Expr> {
        return match &self.state.nodes[id] {
            // #[cfg(…)] on a value in a list
            Node::Attributed { attributes, item } => {
                let mut found = self.expr(*item);
                found.attrs.extend(attributes.iter().map(|mark| self.attribute(*mark)));
                found
            }
            Node::Leaf { token } => self.leaf(*token),
            Node::Group { inner } => {
                let inner = self.expr(*inner);
                let span = inner.span;
                self.made(ExprKind::Paren(inner), span)
            }
            Node::Array { items } => {
                let items = self.all(items);
                let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                self.made(ExprKind::Array(items), span)
            }
            Node::Prefix { operator, operand } => self.prefix(*operator, *operand),
            Node::Borrow { operator, mutable, operand } => {
                let value = self.expr(*operand);
                let span = self.span(*operator).to(value.span);
                let changing = if *mutable { Mutability::Mut } else { Mutability::Not };
                self.made(ExprKind::AddrOf(BorrowKind::Ref, changing, value), span)
            }
            Node::Postfix { operator, operand } => {
                let target = self.expr(*operand);
                let span = target.span.to(self.span(*operator));
                let kind = if self.text(*operator) == "++" { AssignOpKind::AddAssign } else { AssignOpKind::SubAssign };
                let one = self.made(ExprKind::Lit(token::Lit::new(token::LitKind::Integer, sym::integer(1), None)), span);
                self.made(ExprKind::AssignOp(respan(self.span(*operator), kind), target, one), span)
            }
            Node::Binary { operator, left, right } => self.binary(*operator, *left, *right),
            Node::Call { callee, arguments } => self.call(*callee, arguments),
            Node::Index { object, index } => {
                let object = self.expr(*object);
                let index = self.expr(*index);
                let span = object.span.to(index.span);
                self.made(ExprKind::Index(object, index, span), span)
            }
            Node::Field { object, name } => {
                let mut object = self.expr(*object);
                let whole = self.span(*name);
                let span = object.span.to(whole);
                // pair.0.0 : the lexer reads 0.0 as one number, so it is two fields here.
                // 렉서는 0.0 을 수 하나로 읽으니 여기서 필드 둘로 나눈다.
                let text = self.text(*name);
                if let Some((first, second)) = text.split_once('.') {
                    let inner = object.span.to(whole.with_hi(whole.lo() + BytePos(first.len() as u32)));
                    object = self.made(ExprKind::Field(object, Ident::new(Symbol::intern(first), whole)), inner);
                    return self.made(ExprKind::Field(object, Ident::new(Symbol::intern(second), whole)), span);
                }
                self.made(ExprKind::Field(object, self.ident(*name)), span)
            }
            Node::Path { .. } => {
                let mut segments = ThinVec::new();
                let span = self.path(id, &mut segments);
                self.made(ExprKind::Path(None, ast::Path { span, segments }), span)
            }
            Node::Block { .. } => {
                let block = self.block(id);
                let span = block.span;
                self.made(ExprKind::Block(block, None), span)
            }
            Node::If { condition, then, otherwise } => {
                let test = self.expr(self.unwrapped(*condition));
                let then = self.block(*then);
                let span = test.span.to(then.span);
                let otherwise = otherwise.map(|found| match &self.state.nodes[found] {
                    Node::If { .. } => self.expr(found),
                    _ => {
                        let block = self.block(found);
                        let span = block.span;
                        self.made(ExprKind::Block(block, None), span)
                    }
                });
                self.made(ExprKind::If(test, then, otherwise), span)
            }
            Node::While { condition, body } => {
                let test = self.expr(self.unwrapped(*condition));
                let (body, label) = self.looped(|| self.block(*body));
                let span = test.span.to(body.span);
                self.made(ExprKind::While(test, body, label), span)
            }
            Node::For { pattern, iterable, body } => {
                let iter = self.expr(*iterable);
                // A name with a type in the loop's pattern is declared again with it, as a first statement.
                let (body, label) = self.looped(|| self.block_with_types(*body, *pattern));
                let span = iter.span.to(body.span);
                let looped = ast::ForLoop { pat: self.pat(*pattern), iter, body, label, kind: ForLoopKind::For };
                self.made(ExprKind::ForLoop(Box::new(looped)), span)
            }
            // while(auto pattern = value) { … }  →  while let pattern = value { … }
            Node::WhileMatches { pattern, value, body } => {
                let value = self.expr(*value);
                let pat = self.pat(*pattern);
                let span = pat.span.to(value.span);
                let test = self.made(ExprKind::Let(pat, value, span, Recovered::No), span);
                let (body, label) = self.looped(|| self.block_with_types(*body, *pattern));
                self.made(ExprKind::While(test, body, label), span)
            }
            // with(…) { … } and if(declaration; condition): a block, its lets first, and then the body.
            Node::Scoped { declarations, body } => {
                let mut stmts: ThinVec<ast::Stmt> = declarations.iter().map(|found| self.stmt(*found)).collect();
                match &self.state.nodes[*body] {
                    Node::Block { statements } => stmts.extend(statements.iter().flat_map(|found| self.stmts(*found))),
                    _ => stmts.push(self.stmt(*body)),
                }
                let block = self.wrapped(stmts);
                let span = block.span;
                self.made(ExprKind::Block(block, None), span)
            }
            Node::Tuple { items } => {
                let items = self.all(items);
                let span = items.first().map(|item| item.span).unwrap_or(Span::with_root_ctxt(self.base, self.base));
                self.made(ExprKind::Tup(items), span)
            }
            Node::Generic { .. } => {
                let mut segments = ThinVec::new();
                let span = self.path(id, &mut segments);
                self.made(ExprKind::Path(None, ast::Path { span, segments }), span)
            }
            Node::Jump { keyword, value } => {
                let span = self.span(*keyword);
                let kind = match self.text(*keyword) {
                    "return" => ExprKind::Ret(value.map(|found| self.expr(self.unwrapped(found)))),
                    "yield" => {
                        let label = self.labels.borrow().last().copied();
                        if let Some(used) = self.label_used.borrow_mut().last_mut() {
                            *used = true;
                        }
                        let label = label.unwrap_or_else(|| self.psess.dcx().span_fatal(span, say("yield 는 choose 의 블록 갈래 안에서만 씁니다", "yield is used only inside a block arm of choose")));
                        ExprKind::Break(Some(ast::Label { ident: label }), value.map(|found| self.expr(self.unwrapped(found))))
                    }
                    "break" => ExprKind::Break(self.loop_label(), None),
                    _ => ExprKind::Continue(self.loop_label()),
                };
                self.made(kind, span)
            }
            Node::Choice { condition, chosen, otherwise } => {
                let test = self.expr(self.unwrapped(*condition));
                let chosen = self.valued(*chosen);
                let otherwise = match &self.state.nodes[*otherwise] {
                    Node::Choice { .. } => self.expr(*otherwise),
                    _ => {
                        let block = self.valued(*otherwise);
                        let span = block.span;
                        self.made(ExprKind::Block(block, None), span)
                    }
                };
                let span = test.span.to(otherwise.span);
                self.made(ExprKind::If(test, chosen, Some(otherwise)), span)
            }
            Node::Verbatim { .. } => self.verbatim_expr(id),
            Node::Closure { moving, params, body } => self.closure(*moving, params, *body),
            // loop { … }
            Node::Loop { keyword, body } => {
                let (block, label) = self.looped(|| self.block(*body));
                let span = self.span(*keyword).to(block.span);
                self.made(ExprKind::Loop(block, label, span), span)
            }
            // value.await
            Node::Await { value, keyword } => {
                let value = self.expr(*value);
                let at = self.span(*keyword);
                let span = value.span.to(at);
                self.made(ExprKind::Await(value, at), span)
            }
            // value?
            Node::Try { value, mark } => {
                let value = self.expr(*value);
                let span = value.span.to(self.span(*mark));
                self.made(ExprKind::Try(value), span)
            }
            // async [move] { … }
            Node::AsyncBlock { keyword, moving, block } => {
                let block = self.block(*block);
                let at = self.span(*keyword);
                let span = at.to(block.span);
                let capture = if *moving { ast::CaptureBy::Value { move_kw: at } } else { ast::CaptureBy::Ref };
                self.made(ExprKind::Gen(capture, block, ast::CoroutineKind::Async, span), span)
            }
            Node::Unsafe { block, .. } => {
                let mut block = self.block(*block);
                block.rules = BlockCheckMode::Unsafe(ast::UnsafeSource::UserProvided);
                let span = block.span;
                self.made(ExprKind::Block(block, None), span)
            }
            // { … } done:  →  'done: { … }
            Node::Labeled { block, label } => {
                let block = self.inside_label(|| self.block(*block));
                let span = block.span;
                self.made(ExprKind::Block(block, Some(self.label(*label))), span)
            }
            // goto done;  →  break 'done;
            Node::Goto { keyword, label } => {
                let span = self.span(*keyword).to(self.span(*label));
                self.made(ExprKind::Break(Some(self.label(*label)), None), span)
            }
            Node::MacroCall { first, last, name, arguments } => self.macro_call(*first, *last, *name, arguments),
            Node::Switch { value, arms } => self.cases(*value, arms, false),
            Node::Choose { value, arms } => self.cases(*value, arms, true),
            Node::Is { value, pattern } => {
                // value is pattern: match value { pattern => true, _ => false }, which is what matches! is.
                let value = self.expr(self.unwrapped(*value));
                let span = value.span;
                let yes = self.made(ExprKind::Lit(token::Lit::new(token::LitKind::Bool, kw::True, None)), span);
                let no = self.made(ExprKind::Lit(token::Lit::new(token::LitKind::Bool, kw::False, None)), span);
                let wild = Box::new(ast::Pat { id: DUMMY_NODE_ID, kind: PatKind::Wild, span });
                let arms = ThinVec::from([
                    ast::Arm { attrs: AttrVec::new(), pat: self.pat(*pattern), guard: None, body: Some(yes), span, id: DUMMY_NODE_ID, is_placeholder: false },
                    ast::Arm { attrs: AttrVec::new(), pat: wild, guard: None, body: Some(no), span, id: DUMMY_NODE_ID, is_placeholder: false },
                ]);
                self.made(ExprKind::Match(value, arms, MatchKind::Prefix), span)
            }
            Node::StructValue { path, fields } => {
                let mut segments = ThinVec::new();
                let span = self.path(*path, &mut segments);
                self.struct_value(ast::Path { span, segments }, fields, span)
            }
            Node::OpenRange { from, operator, to } => {
                let limits = if self.text(*operator) == "..=" { RangeLimits::Closed } else { RangeLimits::HalfOpen };
                let from = from.map(|found| self.expr(found));
                let to = to.map(|found| self.expr(found));
                let mut span = self.span(*operator);
                if let Some(found) = &from {
                    span = found.span.to(span);
                }
                if let Some(found) = &to {
                    span = span.to(found.span);
                }
                self.made(ExprKind::Range(from, to, limits), span)
            }
            Node::Cast { value, target } => {
                let value = self.expr(*value);
                let target = self.ty(*target);
                let span = value.span.to(target.span);
                self.made(ExprKind::Cast(value, target), span)
            }
            Node::Invalid { token } => {
                let span = self.span(*token);
                self.psess.dcx().span_fatal(span, "this is not an expression")
            }
            // { … } where no type is written: nothing says what it fills or which struct it is.
            Node::Braced { .. } => self.psess.dcx().span_fatal(
                self.place_of(id),
                say("{ } 값(채우기, 구조체의 속)은 타입을 적은 자리에서만 씁니다: u8 buf[4] = {0};  Point p = { x = 1 };  여기서는 Point { x = 1 } 처럼 타입 이름을 적으세요", "a { } value (a fill, or the inside of a struct) goes only where a type is written: u8 buf[4] = {0};  Point p = { x = 1 };  here, write the type name, as in Point { x = 1 }"),
            ),
            _ => self.psess.dcx().fatal("a declaration or a type cannot stand where an expression is wanted"),
        };
    }

    // An identifier of ours. In rustc's tree a name is only a symbol: whether it would have been a
    // keyword in Rust text (type, let, match) is a matter for rustc's parser, which is not asked here.
    // r#with is the name with: rustc keeps a name as its letters only.
    // r#with 는 이름 with 다. rustc 는 이름을 글자로만 갖는다.
    fn ident(&self, token: Token) -> Ident {
        let text = self.text(token);
        return Ident::new(Symbol::intern(text.strip_prefix("r#").unwrap_or(text)), self.span(token));
    }

    fn leaf(&self, token: Token) -> Box<ast::Expr> {
        let text = self.text(token);
        let span = self.span(token);
        let inner = |from: usize| Symbol::intern(&text[from..text.len() - 1]);

        let lit = match token.kind {
            Kind::Identifier if matches!(text, "true" | "false") => token::Lit::new(token::LitKind::Bool, Symbol::intern(text), None),
            // void as a value is (): Ok(void).
            Kind::Identifier if text == "void" => {
                return self.made(ExprKind::Tup(ThinVec::new()), span);
            }
            // _ = value; : the value is looked at and let go, as in Rust.
            // _ = 값; 은 Rust 처럼 값을 버린다.
            Kind::Identifier if text == "_" => {
                return self.made(ExprKind::Underscore, span);
            }
            Kind::Identifier => {
                return self.made(ExprKind::Path(None, ast::Path::from_ident(self.ident(token))), span);
            }
            Kind::Number => number(text),
            Kind::String => token::Lit::new(token::LitKind::Str, inner(1), None),
            Kind::Char => token::Lit::new(token::LitKind::Char, inner(1), None),
            Kind::Byte => token::Lit::new(token::LitKind::Byte, inner(2), None),
            Kind::ByteString => token::Lit::new(token::LitKind::ByteStr, inner(2), None),
            Kind::RawString => {
                // $tag$ text $tag$: the text is raw; rustc only wants to know it is, not how it was written.
                let tag = text[1..].find('$').map(|at| at + 2).unwrap_or(text.len());
                {
                    // r"…" needs as many # as it takes so that no "## inside closes it early.
                    let inner = &text[tag..text.len() - tag];
                    let mut hashes: u8 = 0;
                    while inner.contains(&format!("\"{}", "#".repeat(hashes as usize))) {
                        hashes += 1;
                    }
                    token::Lit::new(token::LitKind::StrRaw(hashes), Symbol::intern(inner), None)
                }
            }
            _ => self.psess.dcx().span_fatal(span, "this token cannot stand in an expression yet"),
        };

        return self.made(ExprKind::Lit(lit), span);
    }

    fn prefix(&self, operator: Token, operand: NodeId) -> Box<ast::Expr> {
        let value = self.expr(operand);
        let span = self.span(operator).to(value.span);
        let kind = match self.text(operator) {
            "-" => ExprKind::Unary(UnOp::Neg, value),
            "!" => ExprKind::Unary(UnOp::Not, value),
            "*" => ExprKind::Unary(UnOp::Deref, value),
            _ => ExprKind::AddrOf(BorrowKind::Ref, Mutability::Not, value),
        };

        return self.made(kind, span);
    }

    fn binary(&self, operator: Token, left: NodeId, right: NodeId) -> Box<ast::Expr> {
        let sign = self.text(operator);
        let at = self.span(operator);

        if sign == "in" {
            return self.membership(operator, left, right);
        }
        // x ~in [a, b]: in turned over, !(x == a || x == b).
        // x ~in [a, b] 는 in 을 뒤집은 것이다.
        if sign == "~in" {
            let test = self.membership(operator, left, right);
            let span = test.span;
            return self.made(ExprKind::Unary(UnOp::Not, test), span);
        }

        let before = self.expr(left);
        let after = self.expr(right);
        let span = before.span.to(after.span);
        let plain = |kind: BinOpKind| ExprKind::Binary(respan(at, kind), before.clone(), after.clone());
        let assign = |kind: AssignOpKind| ExprKind::AssignOp(respan(at, kind), before.clone(), after.clone());

        let kind = match sign {
            "+" => plain(BinOpKind::Add),
            "-" => plain(BinOpKind::Sub),
            "*" => plain(BinOpKind::Mul),
            "/" => plain(BinOpKind::Div),
            "%" => plain(BinOpKind::Rem),
            "&&" => plain(BinOpKind::And),
            "||" => plain(BinOpKind::Or),
            "^" => plain(BinOpKind::BitXor),
            "&" => plain(BinOpKind::BitAnd),
            "|" => plain(BinOpKind::BitOr),
            "<<" => plain(BinOpKind::Shl),
            ">>" => plain(BinOpKind::Shr),
            "==" => plain(BinOpKind::Eq),
            "<" => plain(BinOpKind::Lt),
            "<=" => plain(BinOpKind::Le),
            "!=" => plain(BinOpKind::Ne),
            ">=" => plain(BinOpKind::Ge),
            ">" => plain(BinOpKind::Gt),
            "=" => ExprKind::Assign(before.clone(), after.clone(), at),
            "+=" => assign(AssignOpKind::AddAssign),
            "-=" => assign(AssignOpKind::SubAssign),
            "*=" => assign(AssignOpKind::MulAssign),
            "/=" => assign(AssignOpKind::DivAssign),
            "%=" => assign(AssignOpKind::RemAssign),
            "^=" => assign(AssignOpKind::BitXorAssign),
            "&=" => assign(AssignOpKind::BitAndAssign),
            "|=" => assign(AssignOpKind::BitOrAssign),
            "<<=" => assign(AssignOpKind::ShlAssign),
            ">>=" => assign(AssignOpKind::ShrAssign),
            ".." => ExprKind::Range(Some(before.clone()), Some(after.clone()), RangeLimits::HalfOpen),
            "..=" => ExprKind::Range(Some(before.clone()), Some(after.clone()), RangeLimits::Closed),
            _ => self.psess.dcx().span_fatal(at, "this operator is not known to the bridge"),
        };

        return self.made(kind, span);
    }

    // x in [a, b..=c]  →  (x == a || (b <= x && x <= c));   x in list  →  list.contains(&x)
    fn membership(&self, operator: Token, left: NodeId, right: NodeId) -> Box<ast::Expr> {
        let at = self.span(operator);
        let value = self.grouped(left);

        let Node::Array { items } = &self.state.nodes[right] else {
            let holder = self.grouped(right);
            let span = value.span.to(holder.span);
            let borrowed = self.made(ExprKind::AddrOf(BorrowKind::Ref, Mutability::Not, value), span);
            let call = MethodCall {
                seg: PathSegment::from_ident(Ident::new(Symbol::intern(CONTAINS), at)),
                receiver: holder,
                args: ThinVec::from([borrowed]),
                span: at,
            };
            return self.made(ExprKind::MethodCall(Box::new(call)), span);
        };

        let both = |kind: BinOpKind, a: Box<ast::Expr>, b: Box<ast::Expr>| {
            let span = a.span.to(b.span);
            self.made(ExprKind::Binary(respan(at, kind), a, b), span)
        };
        let mut whole: Option<Box<ast::Expr>> = None;

        for item in items.iter() {
            let test = match &self.state.nodes[*item] {
                // A range in the list asks the range: (0x80..=0xFF).contains(&x). Spelled out as two
                // comparisons, one of them can be always true (x <= 0xFF for a u8) and rustc warns of it.
                Node::Binary { operator, .. } if matches!(self.text(*operator), ".." | "..=") => {
                    let range = self.expr(*item);
                    let span = range.span;
                    let borrowed = self.made(ExprKind::AddrOf(BorrowKind::Ref, Mutability::Not, value.clone()), span);
                    let call = MethodCall {
                        seg: PathSegment::from_ident(Ident::new(Symbol::intern(CONTAINS), at)),
                        receiver: range,
                        args: ThinVec::from([borrowed]),
                        span: at,
                    };
                    self.made(ExprKind::MethodCall(Box::new(call)), span)
                }
                _ => both(BinOpKind::Eq, value.clone(), self.grouped(*item)),
            };
            whole = Some(match whole {
                Some(before) => both(BinOpKind::Or, before, test),
                None => test,
            });
        }

        let span = value.span.to(at);
        return match whole {
            Some(tests) => tests,
            None => self.made(ExprKind::Lit(token::Lit::new(token::LitKind::Bool, kw::False, None)), span),
        };
    }

    // A node as one piece. In rustc's tree the shape itself says what binds to what, so no ( ) is
    // added; a ( ) the writer put there is taken off too, so rustc does not call it needless.
    fn grouped(&self, id: NodeId) -> Box<ast::Expr> {
        return self.expr(self.unwrapped(id));
    }

    // callee(arguments). When the callee is object.name, that is a method call in rustc's tree.
    fn call(&self, callee: NodeId, arguments: &[NodeId]) -> Box<ast::Expr> {
        let args = self.all(arguments);

        if let Node::Field { object, name } = &self.state.nodes[callee] {
            let receiver = self.expr(*object);
            let span = receiver.span.to(self.span(*name));
            let call = MethodCall { seg: PathSegment::from_ident(self.ident(*name)), receiver, args, span: self.span(*name) };
            return self.made(ExprKind::MethodCall(Box::new(call)), span);
        }

        // object.name::<T>(…): a method call whose segment carries the generic arguments.
        if let Node::Generic { object: inner, arguments } = &self.state.nodes[callee]
            && let Node::Field { object, name } = &self.state.nodes[*inner]
        {
            let receiver = self.expr(*object);
            let span = receiver.span.to(self.span(*name));
            let mut seg = PathSegment::from_ident(self.ident(*name));
            seg.args = Some(self.generic_args(arguments, self.span(*name)));
            let call = MethodCall { seg, receiver, args, span: self.span(*name) };
            return self.made(ExprKind::MethodCall(Box::new(call)), span);
        }

        let target = self.expr(callee);
        let span = target.span;
        return self.made(ExprKind::Call(target, args), span);
    }

    // a::b::c: the names of a path, the first one first. Hands back the span of the whole.
    fn path(&self, id: NodeId, segments: &mut ThinVec<PathSegment>) -> Span {
        return match &self.state.nodes[id] {
            Node::Path { object, name } => {
                let before = self.path(*object, segments);
                segments.push(PathSegment::from_ident(self.ident(*name)));
                before.to(self.span(*name))
            }
            Node::Leaf { token } if token.kind == Kind::Identifier => {
                segments.push(PathSegment::from_ident(self.ident(*token)));
                self.span(*token)
            }
            // ::core::ptr: the path starts at the root of all crates.
            Node::PathRoot { token } => {
                segments.push(PathSegment::path_root(self.span(*token)));
                self.span(*token)
            }
            // name::<T>: the generic arguments go on the last segment so far.
            Node::Generic { object, arguments } => {
                let span = self.path(*object, segments);
                let args = self.generic_args(arguments, span);
                if let Some(segment) = segments.last_mut() {
                    segment.args = Some(args);
                }
                span
            }
            _ => self.psess.dcx().fatal("a path can only start with a name yet"),
        };
    }
}

// Names the bridge makes up for require: the hidden name of a value held for a moment, and the trait
// and the method that open what is required. (Constants, as rustc wants for a fixed text it interns.)
const HELD: &str = "__crs_held";
const FOUND: &str = "__crs_found";
const VALUE: &str = "__crs_value";
const OPENER: &str = "CrsRequire";
const OPEN: &str = "crs_require";

// What an enum (names only) gets, so that it is compared and copied like an int (8.4).
const ENUM_DERIVES: [&str; 4] = ["PartialEq", "Eq", "Clone", "Copy"];

// What opened() puts in front of a required value: one way to open an Option, a Result and a
// reference to either.
const REQUIRE_ITEMS: &str = "
trait CrsRequire<T> { fn crs_require(self) -> ::core::option::Option<T>; }
impl<T> CrsRequire<T> for ::core::option::Option<T> { fn crs_require(self) -> ::core::option::Option<T> { return self; } }
impl<T, E> CrsRequire<T> for ::core::result::Result<T, E> { fn crs_require(self) -> ::core::option::Option<T> { return self.ok(); } }
impl<'a, T> CrsRequire<&'a T> for &'a ::core::option::Option<T> { fn crs_require(self) -> ::core::option::Option<&'a T> { return self.as_ref(); } }
impl<'a, T, E> CrsRequire<&'a T> for &'a ::core::result::Result<T, E> { fn crs_require(self) -> ::core::option::Option<&'a T> { return self.as_ref().ok(); } }
impl<'a, T> CrsRequire<&'a mut T> for &'a mut ::core::option::Option<T> { fn crs_require(self) -> ::core::option::Option<&'a mut T> { return self.as_mut(); } }
impl<'a, T, E> CrsRequire<&'a mut T> for &'a mut ::core::result::Result<T, E> { fn crs_require(self) -> ::core::option::Option<&'a mut T> { return self.as_mut().ok(); } }
";

// An argument of a macro call that is made into rustc's tree and bound to a hidden name.
struct Bound {
    lo: BytePos,
    hi: BytePos,
    hidden: Symbol,
    span: Span,
    value: Box<ast::Expr>,
    by_value: bool,
    written: bool,
}

// The name of the method the membership operator calls. (A constant, not a literal at the call: rustc
// wants its own fixed names written into its symbol table, and this one is ours.)
const CONTAINS: &str = "contains";

// A numeric literal of ours as rustc's: the digits as they stand, and the suffix apart.
fn number(text: &str) -> token::Lit {
    const SUFFIXES: [&str; 14] =
        ["usize", "isize", "u128", "i128", "u16", "u32", "u64", "i16", "i32", "i64", "f32", "f64", "u8", "i8"];
    let suffix = SUFFIXES.iter().find(|suffix| text.ends_with(**suffix) && text.len() > suffix.len());
    let digits = match suffix {
        Some(found) => &text[..text.len() - found.len()],
        None => text,
    };
    let prefixed = digits.starts_with("0x") || digits.starts_with("0o") || digits.starts_with("0b");
    let float = prefixed == false && (digits.contains('.') || digits.contains('e') || digits.contains('E'));
    let kind = if float { token::LitKind::Float } else { token::LitKind::Integer };

    return token::Lit::new(kind, Symbol::intern(digits), suffix.map(|found| Symbol::intern(found)));
}
