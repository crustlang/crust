//! The .crs side of the printer: the places where our forms differ from Rust's.
//! Rust's printer writes a block's last value as a bare line. We can't, so every block that has a
//! value gets a sink: the place where that value goes (return, yield, or a name declared before).
//! 출력기에서 우리 형태가 Rust 와 다른 곳. 블록 끝의 값은 그대로 쓸 수 없어서, 값이 갈 곳(sink)을
//! 들고 다닌다: return, yield, 또는 먼저 선언한 이름.

use rustc_ast::visit::{self, Visitor};
use rustc_ast::{self as ast, BindingMode, BlockCheckMode, ByRef, PatKind};
use rustc_span::Ident;

use crate::print::pprust::state::fixup::FixupContext;
use crate::print::pprust::state::{INDENT_UNIT, PrintState, State};

/// Where the value at the end of a block goes.
/// 블록 끝의 값이 가는 곳.
#[derive(Clone, PartialEq)]
pub(crate) enum Sink {
    /// Nowhere: the block is a statement. `e;`
    Drop,
    /// Out of the function or closure: `return(e);`
    Return,
    /// Out of a choose arm: `yield e;`
    Yield,
    /// Into a name declared before: `name = e;`
    Assign(String),
}

/// Does this value need statements around it (a block, or an if that can't be `c => a else b`)?
/// 이 값을 쓰려면 문장이 필요한가.
pub(crate) fn needs_sink(e: &ast::Expr) -> bool {
    return match &e.kind {
        ast::ExprKind::Block(_, None) => true,
        ast::ExprKind::If(_, _, Some(_)) => !is_simple_if(e),
        ast::ExprKind::Paren(inner) => needs_sink(inner),
        _ => false,
    };
}

/// if c { a } else { b } with one value in each branch: it can be written `c => a else b`.
/// 갈래마다 값 하나뿐인 if 는 `c => a else b` 로 쓸 수 있다.
pub(crate) fn is_simple_if(e: &ast::Expr) -> bool {
    let ast::ExprKind::If(cond, then, Some(els)) = &e.kind else { return false };
    let otherwise = match &els.kind {
        ast::ExprKind::Block(b, None) => single_value(b),
        ast::ExprKind::If(..) => is_simple_if(els),
        _ => false,
    };

    return !has_let(cond) && single_value(then) && otherwise;
}

/// The value of a block that holds nothing else, if it has one.
/// 다른 것 없이 값 하나만 든 블록의 값.
pub(crate) fn lone_value(b: &ast::Block) -> Option<&ast::Expr> {
    if b.rules != BlockCheckMode::Default || b.stmts.len() != 1 {
        return None;
    }
    return match &b.stmts[0].kind {
        ast::StmtKind::Expr(e) => Some(e),
        _ => None,
    };
}

fn single_value(b: &ast::Block) -> bool {
    return match lone_value(b) {
        Some(e) => !needs_sink(e) && !leaves(e),
        None => false,
    };
}

/// return, break and continue: they leave, they give no value here.
/// 떠나는 식: 여기에는 값을 주지 않는다.
pub(crate) fn leaves(e: &ast::Expr) -> bool {
    return matches!(
        e.kind,
        ast::ExprKind::Ret(..) | ast::ExprKind::Break(..) | ast::ExprKind::Continue(..)
    );
}

pub(crate) fn has_let(e: &ast::Expr) -> bool {
    return match &e.kind {
        ast::ExprKind::Let(..) => true,
        ast::ExprKind::Binary(_, l, r) => has_let(l) || has_let(r),
        ast::ExprKind::Paren(inner) => has_let(inner),
        _ => false,
    };
}

/// A name that a pattern binds (lower case), not a constant or a unit variant (upper case).
/// 소문자로 시작하면 패턴이 묶는 이름, 대문자면 상수나 variant.
pub(crate) fn is_binding_name(ident: Ident) -> bool {
    let first = ident.name.as_str().chars().next().unwrap_or('A');

    return first == '_' || first.is_lowercase();
}

/// `Some(x)` or `Ok(x)`: what require takes out. Gives back (mutable, name).
/// require 가 꺼내는 모양이면 (mut 인가, 이름).
pub(crate) fn require_binding(pat: &ast::Pat) -> Option<(bool, Ident)> {
    let PatKind::TupleStruct(None, path, elts) = &pat.kind else { return None };
    let last = path.segments.last()?.ident.name.as_str().to_string();
    if elts.len() != 1 || (last != "Some" && last != "Ok") {
        return None;
    }
    return match &elts[0].kind {
        PatKind::Ident(BindingMode(ByRef::No, m), ident, None) => Some((m.is_mut(), *ident)),
        _ => None,
    };
}

pub(crate) fn pattern_binds(pat: &ast::Pat) -> bool {
    let mut found = false;
    pat.walk(&mut |p| {
        if let PatKind::Ident(_, ident, _) = &p.kind {
            if is_binding_name(*ident) {
                found = true;
            }
        }
        true
    });

    return found;
}

/// Looks for values to work out before a statement: a block or an unsafe block in the middle of an
/// expression, an array filled with one value. Not inside closures or branches (they may not run).
/// 문장 앞에서 먼저 계산할 값을 찾는다. 클로저나 갈래 안은 보지 않는다 (안 돌 수도 있다).
pub(crate) fn hoistable<'e>(e: &'e ast::Expr, top: bool, out: &mut Vec<&'e ast::Expr>) {
    use ast::ExprKind::*;
    match &e.kind {
        Block(_, None) | Repeat(..) if top => {}
        If(cond, ..) if top => hoistable(cond, false, out),
        Paren(inner) if top => hoistable(inner, true, out),
        Ret(Some(inner)) if top => hoistable(inner, true, out),
        Assign(lhs, rhs, _) if top && needs_sink(rhs) => hoistable(lhs, false, out),
        Block(_, None) | Repeat(..) => out.push(e),
        If(..) if !is_simple_if(e) => out.push(e),
        If(cond, ..) => hoistable(cond, false, out),
        Match(scrutinee, ..) => hoistable(scrutinee, false, out),
        Binary(op, l, _) if matches!(op.node, ast::BinOpKind::And | ast::BinOpKind::Or) => {
            hoistable(l, false, out)
        }
        Struct(se) => {
            for field in se.fields.iter() {
                if !matches!(field.expr.kind, Repeat(..)) {
                    hoistable(&field.expr, false, out);
                }
            }
        }
        Closure(..) | Gen(..) | Loop(..) | While(..) | ForLoop(..) | Block(_, Some(_))
        | MacCall(..) | ConstBlock(..) | Let(..) => {}
        _ => visit::walk_expr(&mut Hoist { out }, e),
    }
}

struct Hoist<'o, 'e> {
    out: &'o mut Vec<&'e ast::Expr>,
}

impl<'o, 'e> Visitor<'e> for Hoist<'o, 'e> {
    fn visit_expr(&mut self, e: &'e ast::Expr) {
        hoistable(e, false, self.out);
    }

    fn visit_ty(&mut self, _ty: &'e ast::Ty) {}

    // ::<{ N - 16 }> must stay a constant: nothing is taken out of it.
    fn visit_generic_args(&mut self, _args: &'e ast::GenericArgs) {}

    fn visit_anon_const(&mut self, _c: &'e ast::AnonConst) {}
}

impl<'a> State<'a> {
    /// `Type name` with C-style sizes: `[[u16; 3]; 2] grid` becomes `u16 grid[2][3]`.
    /// C식 선언: 배열 크기는 이름 뒤로.
    pub(crate) fn print_decl(&mut self, ty: Option<&ast::Ty>, name: impl FnOnce(&mut Self)) {
        let mut sizes: Vec<&ast::AnonConst> = Vec::new();
        let mut inner = ty;
        while let Some(ast::Ty { kind: ast::TyKind::Array(element, size), .. }) = inner {
            sizes.push(size);
            inner = Some(element);
        }
        match inner {
            Some(ast::Ty { kind: ast::TyKind::Tup(list), .. }) if list.is_empty() => {
                self.word("void")
            }
            Some(found) => self.print_type(found),
            None => self.word("auto"),
        }
        self.nbsp();
        name(self);
        for size in sizes {
            self.word("[");
            self.print_expr(&size.value, FixupContext::default());
            self.word("]");
        }
    }

    /// Writes a piece of the source as it was written: macro_rules and macro calls stay Rust,
    /// with their own layout and comments. Gives back false when the piece has no source text.
    /// 소스의 한 조각을 쓰인 그대로 옮긴다. 매크로는 Rust 그대로, 주석과 줄 바꿈도 그대로.
    pub(crate) fn print_verbatim(&mut self, span: rustc_span::Span) -> bool {
        let Some(comments) = &self.comments else { return false };
        if span.from_expansion() || span.is_dummy() {
            return false;
        }
        let Ok(text) = comments.sm.span_to_snippet(span) else { return false };
        self.word(text);
        // The comments inside went out with the text: skip over them.
        while let Some(found) = self.comments.as_ref().and_then(|c| c.peek()) {
            if found.pos >= span.hi() {
                break;
            }
            self.comments.as_mut().unwrap().next();
        }

        return true;
    }

    /// The return type in front of a function: void for nothing, noreturn for `!`.
    /// 함수 앞의 반환 타입.
    pub(crate) fn print_ret_type(&mut self, ret: &ast::FnRetTy) {
        match ret {
            ast::FnRetTy::Default(_) => self.word("void"),
            ast::FnRetTy::Ty(ty) => match &ty.kind {
                ast::TyKind::Never => self.word("noreturn"),
                ast::TyKind::Tup(list) if list.is_empty() => self.word("void"),
                _ => self.print_type(ty),
            },
        }
    }

    pub(crate) fn sink_of(ret: &ast::FnRetTy) -> Sink {
        return match ret {
            ast::FnRetTy::Default(_) => Sink::Drop,
            ast::FnRetTy::Ty(ty) => match &ty.kind {
                ast::TyKind::Never => Sink::Drop,
                ast::TyKind::Tup(list) if list.is_empty() => Sink::Drop,
                _ => Sink::Return,
            },
        };
    }

    /// A value written where an array is filled: `[0; 4]` is `{0}`, a list keeps its brackets.
    /// 배열을 채우는 자리의 값: `[0; 4]` 는 `{0}`.
    pub(crate) fn print_fill(&mut self, e: &ast::Expr) {
        if let Some(name) = self.hoisted_name(e) {
            self.word(name);
            return;
        }
        match &e.kind {
            ast::ExprKind::Repeat(element, _) => {
                self.word("{");
                self.print_fill(element);
                self.word("}");
            }
            ast::ExprKind::Array(list) => {
                self.word("[");
                for (at, item) in list.iter().enumerate() {
                    if at > 0 {
                        self.word_space(",");
                    }
                    self.print_fill(item);
                }
                self.word("]");
            }
            _ => self.print_expr(e, FixupContext::default()),
        }
    }

    pub(crate) fn hoisted_name(&self, e: &ast::Expr) -> Option<String> {
        let key = e as *const ast::Expr;

        return self.hoisted.iter().find(|(k, _)| *k == key).map(|(_, n)| n.clone());
    }

    /// Works out, before a statement, the values found by `hoistable`:
    /// `auto hoisted1; unsafe { hoisted1 = …; }` and `auto hoisted2[n] = {x};`.
    /// 문장 앞에서 값을 먼저 계산해 이름에 담는다.
    pub(crate) fn print_hoists(&mut self, root: &ast::Expr, top: bool) {
        let mut found: Vec<&ast::Expr> = Vec::new();
        hoistable(root, top, &mut found);
        for e in found {
            self.hoist_count += 1;
            let name = format!("hoisted{}", self.hoist_count);
            self.space_if_not_bol();
            match &e.kind {
                ast::ExprKind::Repeat(element, size) => {
                    self.word(format!("auto {name}["));
                    self.print_expr(&size.value, FixupContext::default());
                    self.word("] = {");
                    self.print_fill(element);
                    self.word("};");
                }
                _ => {
                    self.word(format!("auto {name};"));
                    self.space_if_not_bol();
                    self.print_tail(e, Sink::Assign(name.clone()));
                }
            }
            self.hoisted.push((e as *const ast::Expr, name));
        }
    }

    pub(crate) fn print_sink_block(&mut self, blk: &ast::Block, sink: Sink) {
        let cb = self.cbox(0);
        let ib = self.ibox(0);
        self.sink = Some(sink);
        self.print_block(blk, cb, ib);
    }

    /// `{ … }` around a value that is not a block of its own: `{ return(x); }`.
    /// 블록이 아닌 값을 중괄호로 감싼다.
    pub(crate) fn print_braced_tail(&mut self, e: &ast::Expr, sink: Sink) {
        if let ast::ExprKind::Block(blk, None) = &e.kind {
            if blk.rules == BlockCheckMode::Default {
                self.print_sink_block(blk, sink);
                return;
            }
        }
        let cb = self.cbox(INDENT_UNIT);
        let ib = self.ibox(0);
        self.bopen(ib);
        self.print_hoists(e, true);
        self.space_if_not_bol();
        self.print_tail(e, sink);
        self.bclose(e.span, false, cb);
    }

    /// Writes a value with the place it goes to: the heart of the .crs printer.
    /// 값을 그 값이 갈 곳과 함께 쓴다.
    pub(crate) fn print_tail(&mut self, e: &ast::Expr, sink: Sink) {
        use ast::ExprKind::*;
        match &e.kind {
            Paren(inner) if needs_sink(inner) => self.print_tail(inner, sink),
            If(cond, then, els) if sink == Sink::Drop || !is_simple_if(e) => {
                let sink = if els.is_some() { sink } else { Sink::Drop };
                self.print_if_stmt(cond, then, els.as_deref(), sink);
            }
            Match(scrutinee, arms, _) if sink == Sink::Drop || sink == Sink::Yield || !arms_simple(arms) => {
                self.print_switch(scrutinee, arms, sink)
            }
            Block(blk, None) => {
                let cb = self.cbox(0);
                let ib = self.ibox(0);
                self.sink = Some(sink);
                self.print_block(blk, cb, ib);
            }
            // A labelled loop as a statement: written with goto here, so it gets no extra indent.
            // 문장 자리의 라벨 붙은 loop. 여기서 goto 로 써서 들여쓰기가 한 단계 더 들어가지 않는다.
            // while and for never give a value; a loop gives one only through break value.
            // while 와 for 는 값을 내지 않는다. loop 는 break 값 으로만 값을 낸다.
            While(_, _, Some(label)) => self.print_labeled_loop(e, label),
            ForLoop(ast::ForLoop { label: Some(label), .. }) => self.print_labeled_loop(e, label),
            Loop(blk, Some(label), _) if sink == Sink::Drop || !breaks_with_value(blk, Some(label)) => {
                self.print_labeled_loop(e, label)
            }
            While(..) | ForLoop(..) | Loop(..) | Block(_, Some(_)) if sink == Sink::Drop => {
                self.print_expr(e, FixupContext::default())
            }
            // A loop that leaves only by return (or never) gives no value: it stays a statement, not
            // return(loop { … }).
            // return 으로만 빠져나가는(또는 끝나지 않는) loop 는 값을 내지 않는다. 문장으로 둔다.
            Loop(blk, None, _) if !breaks_with_value(blk, None) => self.print_expr(e, FixupContext::default()),
            // panic!(…) at the end: it never gives a value, so it is a statement, not return(panic!(…)).
            MacCall(mac) if sink != Sink::Drop && diverges(mac) => {
                self.print_expr(e, FixupContext::default());
                self.word(";");
            }
            _ if leaves(e) => {
                self.print_expr(e, FixupContext::default());
                self.word(";");
            }
            _ => {
                match &sink {
                    Sink::Drop => self.print_expr(e, FixupContext::default()),
                    Sink::Return => {
                        self.word("return(");
                        self.print_expr(e, FixupContext::default());
                        self.word(")");
                    }
                    Sink::Yield => {
                        self.word_nbsp("yield");
                        self.print_expr(e, FixupContext::default());
                    }
                    Sink::Assign(name) => {
                        self.word(name.clone());
                        self.word(" = ");
                        self.print_expr(e, FixupContext::default());
                    }
                }
                self.word(";");
            }
        }
    }

    /// if as a statement: `if(c) { … }`; `if let` becomes is, require or switch.
    /// 문장인 if. `if let` 은 is, require, switch 로 바뀐다.
    pub(crate) fn print_if_stmt(
        &mut self,
        cond: &ast::Expr,
        then: &ast::Block,
        els: Option<&ast::Expr>,
        sink: Sink,
    ) {
        let (lets, rest) = split_lets(cond);
        if let [(pat, scrutinee)] = lets.as_slice() {
            if rest.is_empty() && !pattern_binds(pat) {
                self.word("if(");
                self.print_expr(scrutinee, FixupContext::default());
                self.word(" is ");
                let old = std::mem::replace(&mut self.marks, false);
                self.print_pat(pat);
                self.marks = old;
                self.word(") ");
                self.print_sink_block(then, sink.clone());
                self.print_else_crs(els, sink);
                return;
            }
            if rest.is_empty() && let Some((mutable, name)) = require_binding(pat) {
                self.word("require ");
                if mutable {
                    self.word_nbsp("mut");
                }
                self.word("auto ");
                self.print_ident(name);
                self.word(" = ");
                self.print_expr(scrutinee, FixupContext::default());
                self.word(" ");
                self.print_sink_block(then, sink.clone());
                if let Some(els) = els {
                    self.word(" else ");
                    self.print_braced_tail(els, sink);
                }
                return;
            }
            self.word("switch(");
            self.print_expr(scrutinee, FixupContext::default());
            self.word(") {");
            self.space();
            let old = std::mem::replace(&mut self.marks, true);
            self.print_pat(pat);
            self.marks = old;
            if !rest.is_empty() {
                self.word(" if ");
                for (at, part) in rest.iter().enumerate() {
                    if at > 0 {
                        self.word(" && ");
                    }
                    self.print_expr(part, FixupContext::default());
                }
            }
            self.word(" => ");
            self.print_sink_block(then, sink.clone());
            self.space();
            self.word("_ => ");
            match els {
                Some(els) => self.print_braced_tail(els, sink),
                None => self.word("{}"),
            }
            self.space();
            self.word("}");
            return;
        }
        self.word("if(");
        self.print_expr(cond, FixupContext::default());
        self.word(") ");
        self.print_sink_block(then, sink.clone());
        self.print_else_crs(els, sink);
    }

    fn print_else_crs(&mut self, els: Option<&ast::Expr>, sink: Sink) {
        let Some(els) = els else { return };
        self.word(" else ");
        match &els.kind {
            ast::ExprKind::If(cond, then, more) if !has_let(cond) => {
                self.print_if_stmt(cond, then, more.as_deref(), sink)
            }
            _ => self.print_braced_tail(els, sink),
        }
    }

    /// match as a statement: `switch(x) { pattern => { … } }`; every arm is a block.
    /// 문장인 match 는 switch. 갈래는 모두 블록.
    pub(crate) fn print_switch(&mut self, scrutinee: &ast::Expr, arms: &[ast::Arm], sink: Sink) {
        let cb = self.cbox(INDENT_UNIT);
        let ib = self.ibox(0);
        self.word("switch(");
        self.print_expr(scrutinee, FixupContext::default());
        self.word(") ");
        self.bopen(ib);
        for arm in arms {
            self.print_arm_head(arm);
            match &arm.body {
                Some(body) => self.print_braced_tail(body, sink.clone()),
                None => self.word("{}"),
            }
        }
        self.bclose(scrutinee.span, arms.is_empty(), cb);
    }

    /// match as a value: `choose(x) { pattern => value, pattern => { …; yield value; } }`.
    /// 값인 match 는 choose.
    pub(crate) fn print_choose(&mut self, scrutinee: &ast::Expr, arms: &[ast::Arm]) {
        let cb = self.cbox(INDENT_UNIT);
        let ib = self.ibox(0);
        self.word("choose(");
        self.print_expr(scrutinee, FixupContext::default());
        self.word(") ");
        self.bopen(ib);
        for arm in arms {
            self.print_arm_head(arm);
            match &arm.body {
                Some(body) if !needs_sink(body) && !leaves(body) && !is_statement_like(body) => {
                    self.print_expr(body, FixupContext::new_match_arm());
                    self.word(",");
                }
                Some(body) => self.print_braced_tail(body, Sink::Yield),
                None => self.word("{}"),
            }
        }
        self.bclose(scrutinee.span, arms.is_empty(), cb);
    }

    fn print_arm_head(&mut self, arm: &ast::Arm) {
        self.hardbreak_if_not_bol();
        self.maybe_print_comment(arm.pat.span.lo());
        self.print_outer_attributes(&arm.attrs);
        let old = std::mem::replace(&mut self.marks, true);
        self.print_pat(&arm.pat);
        self.marks = old;
        if let Some(guard) = &arm.guard {
            self.word(" if ");
            self.print_expr(&guard.cond, FixupContext::default());
        }
        self.word(" => ");
    }

    /// A value if: `(c => a else b)`, or `choose(c) { true => … false => … }` when a branch has statements.
    /// 값인 if.
    pub(crate) fn print_value_if(&mut self, e: &ast::Expr) {
        let ast::ExprKind::If(cond, then, els) = &e.kind else { return };
        if is_simple_if(e) {
            let els = els.as_deref().unwrap();
            self.popen();
            self.print_expr(cond, FixupContext::default());
            self.word(" => ");
            self.print_expr(lone_value(then).unwrap(), FixupContext::default());
            self.word(" else ");
            match &els.kind {
                ast::ExprKind::Block(b, None) => {
                    self.print_expr(lone_value(b).unwrap(), FixupContext::default())
                }
                _ => self.print_expr(els, FixupContext::default()),
            }
            self.pclose();
            return;
        }
        self.word("choose(");
        self.print_expr(cond, FixupContext::default());
        self.word(") { true => ");
        self.print_sink_block(then, Sink::Yield);
        self.word(" false => ");
        match els {
            Some(els) => self.print_braced_tail(els, Sink::Yield),
            None => self.word("{}"),
        }
        self.word(" }");
    }

    /// A value block where nothing can be hoisted: `(x)`, or `choose(()) { _ => { …; yield x; } }`.
    /// 앞으로 뺄 수 없는 자리의 값 블록.
    pub(crate) fn print_value_block(&mut self, e: &ast::Expr, blk: &ast::Block) {
        if let Some(value) = lone_value(blk) {
            if !needs_sink(value) {
                self.popen();
                self.print_expr(value, FixupContext::default());
                self.pclose();
                return;
            }
        }
        self.word("choose(()) { _ => ");
        let cb = self.cbox(INDENT_UNIT);
        let ib = self.ibox(0);
        self.bopen(ib);
        self.space_if_not_bol();
        self.print_tail(e, Sink::Yield);
        self.bclose(e.span, false, cb);
        self.word(" }");
    }

    /// `let` becomes a declaration: `Type name = value;`, `auto name = value;`, `auto Pattern = value;`.
    /// let 은 선언이 된다.
    pub(crate) fn print_crs_let(&mut self, loc: &ast::Local) {
        let init = loc.kind.init_else_opt();
        if let Some((init, Some(els))) = init {
            if let Some((mutable, name)) = require_binding(&loc.pat) {
                self.word("require ");
                if mutable {
                    self.word_nbsp("mut");
                }
                self.print_decl(None, |s| s.print_ident(name));
                self.word(" = ");
                self.print_expr(init, FixupContext::default());
                self.word(" else ");
                self.print_sink_block(els, Sink::Drop);
                return;
            }
        }
        let value = init.map(|(e, _)| e);
        match &loc.pat.kind {
            PatKind::Ident(BindingMode(ByRef::No, m), ident, None) => {
                // let ptr = unsafe { …ptr… }: the old ptr is used inside, so the value is worked out
                // in a name of its own first, and the new ptr is made from it.
                if let Some(v) = value {
                    if needs_sink(v) && self.mentions(v, ident.name.as_str()) {
                        self.hoist_count += 1;
                        let temp = format!("hoisted{}", self.hoist_count);
                        self.word(format!("auto {temp};"));
                        self.space_if_not_bol();
                        self.print_tail(v, Sink::Assign(temp.clone()));
                        self.space_if_not_bol();
                        if m.is_mut() {
                            self.word_nbsp("mut");
                        }
                        self.print_decl(loc.ty.as_deref(), |s| s.print_ident(*ident));
                        self.word(format!(" = {temp};"));
                        return;
                    }
                }
                if m.is_mut() {
                    self.word_nbsp("mut");
                }
                let repeat = matches!(value.map(|v| &v.kind), Some(ast::ExprKind::Repeat(..)));
                match (loc.ty.as_deref(), value.map(|v| &v.kind)) {
                    (None, Some(ast::ExprKind::Repeat(_, size))) => {
                        self.word("auto ");
                        self.print_ident(*ident);
                        self.word("[");
                        self.print_expr(&size.value, FixupContext::default());
                        self.word("]");
                    }
                    (ty, _) => self.print_decl(ty, |s| s.print_ident(*ident)),
                }
                let array = repeat
                    || matches!(loc.ty.as_deref().map(|t| &t.kind), Some(ast::TyKind::Array(..)));
                match value {
                    None => self.word(";"),
                    Some(v) if needs_sink(v) => {
                        self.word(";");
                        self.space_if_not_bol();
                        self.print_tail(v, Sink::Assign(ident.name.to_string()));
                    }
                    Some(v) => {
                        self.word(" = ");
                        if array {
                            self.print_fill(v);
                        } else {
                            self.print_expr(v, FixupContext::default());
                        }
                        self.word(";");
                    }
                }
            }
            PatKind::Tuple(pats) => {
                let types = match loc.ty.as_deref().map(|t| &t.kind) {
                    Some(ast::TyKind::Tup(list)) if list.len() == pats.len() => Some(list),
                    _ => None,
                };
                self.popen();
                for (at, pat) in pats.iter().enumerate() {
                    if at > 0 {
                        self.word_space(",");
                    }
                    match (&pat.kind, types) {
                        (PatKind::Ident(BindingMode(ByRef::No, m), ident, None), Some(list)) => {
                            if m.is_mut() {
                                self.word_nbsp("mut");
                            }
                            self.print_decl(Some(&list[at]), |s| s.print_ident(*ident));
                        }
                        _ => {
                            let old = std::mem::replace(&mut self.marks, true);
                            self.print_pat(pat);
                            self.marks = old;
                        }
                    }
                }
                self.pclose();
                self.print_let_value(value);
            }
            _ => {
                self.word("auto ");
                let old = std::mem::replace(&mut self.marks, false);
                self.print_pat(&loc.pat);
                self.marks = old;
                self.print_let_value(value);
            }
        }
    }

    /// Does the source of this value hold the name as a word of its own (in macro calls too)?
    /// 이 값의 소스에 그 이름이 한 단어로 나오는가.
    fn mentions(&self, e: &ast::Expr, name: &str) -> bool {
        let Some(comments) = &self.comments else { return true };
        let Ok(text) = comments.sm.span_to_snippet(e.span) else { return true };
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');

        return text.match_indices(name).any(|(at, _)| {
            !word(text[..at].chars().last()) && !word(text[at + name.len()..].chars().next())
        });
    }

    fn print_let_value(&mut self, value: Option<&ast::Expr>) {
        if let Some(v) = value {
            self.word(" = ");
            self.print_expr(v, FixupContext::default());
        }
        self.word(";");
    }

    /// A closure's body: a block gets `return(…)` at its end; an unsafe block or a value with
    /// something to hoist gets braces of its own.
    /// 클로저 몸통.
    pub(crate) fn print_closure_body(&mut self, body: &ast::Expr) {
        let mut found: Vec<&ast::Expr> = Vec::new();
        hoistable(body, true, &mut found);
        match &body.kind {
            ast::ExprKind::Block(blk, None) if blk.rules == BlockCheckMode::Default => {
                self.print_sink_block(blk, Sink::Return)
            }
            ast::ExprKind::Block(_, None) => self.print_braced_tail(body, Sink::Return),
            // |r| r.len += 1: an assignment is a statement here, so it goes in braces with its ;.
            // 대입은 여기서 문장이라 ; 와 함께 중괄호에 넣는다.
            ast::ExprKind::Assign(..) | ast::ExprKind::AssignOp(..) => {
                self.word("{ ");
                self.print_expr(body, FixupContext::default());
                self.word("; }");
            }
            _ if !found.is_empty() || needs_sink(body) => self.print_braced_tail(body, Sink::Return),
            _ => self.print_expr(body, FixupContext::default()),
        }
    }
}

/// `let P = e && c && …`: the lets and the plain conditions, in order.
/// let 들과 나머지 조건을 나눈다.
fn split_lets(cond: &ast::Expr) -> (Vec<(&ast::Pat, &ast::Expr)>, Vec<&ast::Expr>) {
    let mut lets = Vec::new();
    let mut rest = Vec::new();
    let mut parts = Vec::new();
    flatten_and(cond, &mut parts);
    for part in parts {
        match &part.kind {
            ast::ExprKind::Let(pat, scrutinee, ..) if rest.is_empty() => lets.push((&**pat, &**scrutinee)),
            _ => rest.push(part),
        }
    }
    if rest.iter().any(|p| has_let(p)) || lets.len() > 1 {
        // Too tangled for one switch: left as it is.
        lets.clear();
    }

    return (lets, rest);
}

fn flatten_and<'e>(e: &'e ast::Expr, out: &mut Vec<&'e ast::Expr>) {
    match &e.kind {
        ast::ExprKind::Binary(op, l, r) if op.node == ast::BinOpKind::And && has_let(e) => {
            flatten_and(l, out);
            flatten_and(r, out);
        }
        _ => out.push(e),
    }
}

/// panic!, unreachable!, todo!, unimplemented!: they never come back.
fn diverges(mac: &ast::MacCall) -> bool {
    let name = mac.path.segments.last().map(|s| s.ident.name.as_str().to_string()).unwrap_or_default();

    return matches!(name.as_str(), "panic" | "unreachable" | "todo" | "unimplemented");
}

fn arms_simple(arms: &[ast::Arm]) -> bool {
    return arms.iter().all(|arm| match &arm.body {
        Some(body) => !needs_sink(body) && !leaves(body) && !is_statement_like(body),
        None => true,
    });
}

/// Loops and macros that are written as statements in an arm.
fn is_statement_like(e: &ast::Expr) -> bool {
    return matches!(
        e.kind,
        ast::ExprKind::While(..) | ast::ExprKind::ForLoop(..) | ast::ExprKind::Loop(..)
    );
}

/// A label as this language writes it: 'outer becomes outer.
/// 이 언어가 쓰는 라벨: 'outer 는 outer 가 된다.
pub(crate) fn label_name(label: &ast::Label) -> String {
    return label.ident.as_str().trim_start_matches('\'').to_string();
}

/// Whether a loop's body leaves it with break 'label and starts it again with continue 'label.
/// 몸통이 break 'label 로 빠져나가는지, continue 'label 로 다시 도는지.
fn label_uses(e: &ast::Expr, label: &ast::Label) -> (bool, bool) {
    struct Uses {
        name: rustc_span::Symbol,
        breaks: bool,
        continues: bool,
    }
    impl<'ast> Visitor<'ast> for Uses {
        fn visit_expr(&mut self, e: &'ast ast::Expr) {
            match &e.kind {
                ast::ExprKind::Break(Some(found), _) if found.ident.name == self.name => self.breaks = true,
                ast::ExprKind::Continue(Some(found)) if found.ident.name == self.name => self.continues = true,
                _ => {}
            }
            visit::walk_expr(self, e);
        }
    }
    let mut uses = Uses { name: label.ident.name, breaks: false, continues: false };
    uses.visit_expr(e);
    return (uses.breaks, uses.continues);
}

/// A block whose one statement is `e`, with a label when one is given.
/// e 하나만 든 블록. 라벨이 주어지면 붙인다.
fn block_around(e: ast::Expr, label: Option<ast::Label>) -> ast::Expr {
    let span = e.span;
    let stmt = ast::Stmt { id: ast::DUMMY_NODE_ID, kind: ast::StmtKind::Expr(Box::new(e)), span };
    let block = ast::Block { stmts: thin_vec::thin_vec![stmt], id: ast::DUMMY_NODE_ID, rules: BlockCheckMode::Default, span };
    return ast::Expr { id: ast::DUMMY_NODE_ID, kind: ast::ExprKind::Block(Box::new(block), label), span, attrs: ast::AttrVec::new(), tokens: None };
}

/// The body of a loop put inside a block labelled name_next: continue 'name jumps to its end.
/// loop 몸통을 name_next 라벨이 붙은 블록에 넣는다. continue 'name 은 그 끝으로 간다.
fn body_in_block(body: &ast::Block, label: &ast::Label) -> Box<ast::Block> {
    let next = ast::Label { ident: Ident::new(rustc_span::Symbol::intern(&format!("{}_next", label.ident.as_str())), label.ident.span) };
    let inner = ast::Expr { id: ast::DUMMY_NODE_ID, kind: ast::ExprKind::Block(Box::new(body.clone()), Some(next)), span: body.span, attrs: ast::AttrVec::new(), tokens: None };
    let ast::ExprKind::Block(block, _) = block_around(inner, None).kind else { unreachable!() };
    return block;
}

impl<'a> State<'a> {
    /// A labelled loop, 'outer: loop { … }, written with goto, the one way this language leaves a block:
    ///   break 'outer      → the loop goes inside { … } outer:      and the break is goto outer;
    ///   continue 'outer   → the body goes inside { … } outer_next: and the continue is goto outer_next;
    /// 라벨 붙은 loop 를 goto 로 쓴다. break 'outer 는 loop 를 감싼 블록을, continue 'outer 는 몸통을 감싼
    /// 블록을 빠져나간다.
    pub(crate) fn print_labeled_loop(&mut self, e: &ast::Expr, label: &ast::Label) {
        let (breaks, continues) = label_uses(e, label);
        let mut plain = e.clone();
        match &mut plain.kind {
            ast::ExprKind::While(_, body, found) | ast::ExprKind::Loop(body, found, _) => {
                *found = None;
                if continues {
                    *body = body_in_block(body, label);
                }
            }
            ast::ExprKind::ForLoop(found) => {
                found.label = None;
                if continues {
                    found.body = body_in_block(&found.body, label);
                }
            }
            _ => {}
        }
        let whole = if breaks { block_around(plain, Some(label.clone())) } else { plain };
        self.print_expr(&whole, FixupContext::default());
    }
}

/// Whether a loop's body gives the loop a value with break value: its own plain breaks (not those of loops
/// inside it), and breaks to its label from anywhere inside. Closures and async blocks are walls.
/// loop 몸통이 break 값 으로 값을 내는가: 제 높이의 break, 그리고 안 어디서든 제 라벨로 가는 break.
/// 클로저와 async 블록은 벽이다.
fn breaks_with_value(body: &ast::Block, label: Option<&ast::Label>) -> bool {
    struct Found {
        label: Option<rustc_span::Symbol>,
        depth: usize,
        found: bool,
    }
    impl<'ast> Visitor<'ast> for Found {
        fn visit_expr(&mut self, e: &'ast ast::Expr) {
            match &e.kind {
                ast::ExprKind::Break(target, Some(_)) => {
                    let mine = match target {
                        None => self.depth == 0,
                        Some(found) => Some(found.ident.name) == self.label,
                    };
                    if mine {
                        self.found = true;
                    }
                    visit::walk_expr(self, e);
                }
                ast::ExprKind::Loop(..) | ast::ExprKind::While(..) | ast::ExprKind::ForLoop(..) => {
                    self.depth += 1;
                    visit::walk_expr(self, e);
                    self.depth -= 1;
                }
                ast::ExprKind::Closure(..) | ast::ExprKind::Gen(..) => {}
                _ => visit::walk_expr(self, e),
            }
        }
    }
    let mut found = Found { label: label.map(|found| found.ident.name), depth: 0, found: false };
    found.visit_block(body);
    return found.found;
}

