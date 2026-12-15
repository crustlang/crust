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
        // Path { segments, ..path }: written as a copy and assignments (see print_struct_update).
        ast::ExprKind::Struct(se) => matches!(se.rest, ast::StructRest::Base(_)),
        // 'a: { … break 'a v; … } as a value: written as statements with goto (see print_value_label_block).
        ast::ExprKind::Block(_, Some(_)) => true,
        // loop { … break v; … } as a value: this language has no value loop (see print_value_loop).
        ast::ExprKind::Loop(body, label, _) => breaks_with_value(body, label.as_ref()),
        // A match whose arms are tried one after another (slice patterns, a let in a guard).
        ast::ExprKind::Match(_, arms, _) => needs_arm_chain(arms),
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
        Match(_, arms, _) if !top && needs_arm_chain(arms) => out.push(e),
        Match(scrutinee, ..) => hoistable(scrutinee, false, out),
        Binary(op, l, _) if matches!(op.node, ast::BinOpKind::And | ast::BinOpKind::Or) => {
            hoistable(l, false, out)
        }
        Struct(se) if !top && matches!(se.rest, ast::StructRest::Base(_)) => out.push(e),
        Struct(se) => {
            for field in se.fields.iter() {
                if !matches!(field.expr.kind, Repeat(..)) {
                    hoistable(&field.expr, false, out);
                }
            }
        }
        Block(_, Some(_)) if !top => out.push(e),
        Loop(body, label, _) if !top && breaks_with_value(body, label.as_ref()) => out.push(e),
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
        // expr = if let Some(expr) = v { expr } … : inside, expr is the new name, so the value goes to a
        // fresh name first and then over to expr.
        // 안쪽에서 같은 이름이 새로 생기면 값은 새 이름에 먼저 담고 나서 넘긴다.
        if let Sink::Assign(name) = &sink
            && shadows(e, name)
        {
            let fresh = self.new_name("value");
            self.word(format!("auto {fresh};"));
            self.hardbreak();
            self.print_tail(e, Sink::Assign(fresh.clone()));
            self.hardbreak();
            self.word(format!("{name} = {fresh};"));
            return;
        }
        match &e.kind {
            Paren(inner) if needs_sink(inner) => self.print_tail(inner, sink),
            If(cond, then, els) if sink == Sink::Drop || !is_simple_if(e) => {
                let sink = if els.is_some() { sink } else { Sink::Drop };
                self.print_if_stmt(cond, then, els.as_deref(), sink);
            }
            Match(scrutinee, arms, _) if needs_arm_chain(arms) => {
                self.print_arm_chain(scrutinee, arms, sink)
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
            Block(blk, Some(label)) if sink != Sink::Drop => self.print_value_label_block(blk, label, sink),
            Loop(body, label, _) if sink != Sink::Drop && breaks_with_value(body, label.as_ref()) => {
                self.print_value_loop(e, sink)
            }
            While(..) | ForLoop(..) | Loop(..) | Block(_, Some(_)) if sink == Sink::Drop => {
                self.print_expr(e, FixupContext::default())
            }
            // while and for never give a value, so at the end of a closure or a function they stay statements:
            // |s| { for item in items { … } } is not return(for …).
            // while 와 for 는 값을 내지 않는다. 클로저나 함수 끝에 와도 문장으로 둔다. return(for …) 가 아니다.
            While(..) | ForLoop(..) => self.print_expr(e, FixupContext::default()),
            Struct(se) if matches!(se.rest, ast::StructRest::Base(_)) => self.print_struct_update(se, sink),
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
        let mut parts = Vec::new();
        flatten_and(cond, &mut parts);
        let lets = parts.iter().filter(|part| matches!(part.kind, ast::ExprKind::Let(..))).count();
        let sliced = parts.iter().any(|part| matches!(&part.kind, ast::ExprKind::Let(pat, ..) if has_slice(pat)));
        let tangled = lets > 1 || (lets == 1 && !matches!(parts[0].kind, ast::ExprKind::Let(..))) || sliced;
        if tangled {
            self.print_let_chain(&parts, then, els, sink);
            return;
        }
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
            self.print_let_else_choose(&loc.pat, init, els);
            return;
        }
        let value = init.map(|(e, _)| e);
        // (auto a, auto b) = match … { … }: a value that needs statements goes into a name of its own first,
        // and the pattern takes that name apart.
        // 문장이 필요한 값은 먼저 이름 하나에 받고, 패턴은 그 이름을 나눈다.
        let held;
        let value = match value {
            Some(v) if needs_sink(v) && !matches!(loc.pat.kind, PatKind::Ident(..)) => {
                let temp = self.new_name("hoisted");
                self.word(format!("auto {temp};"));
                self.space_if_not_bol();
                self.print_tail(v, Sink::Assign(temp.clone()));
                self.space_if_not_bol();
                held = name_expr(&temp, v.span);
                Some(&held)
            }
            other => other,
        };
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
            // let (mut path, path_span); : names made now and given values later, one by one. Each is
            // declared on its own: mut auto path; auto path_span;
            // 지금 만들고 값은 나중에 하나씩 받는 이름들. 하나씩 따로 선언한다.
            PatKind::Tuple(pats)
                if value.is_none()
                    && pats.iter().all(|pat| matches!(&pat.kind, PatKind::Ident(BindingMode(ByRef::No, _), ident, None) if is_binding_name(*ident))) =>
            {
                let types = match loc.ty.as_deref().map(|t| &t.kind) {
                    Some(ast::TyKind::Tup(list)) if list.len() == pats.len() => Some(list),
                    _ => None,
                };
                for (at, pat) in pats.iter().enumerate() {
                    let PatKind::Ident(BindingMode(_, m), ident, _) = &pat.kind else { continue };
                    if at > 0 {
                        self.space_if_not_bol();
                    }
                    if m.is_mut() {
                        self.word_nbsp("mut");
                    }
                    self.print_decl(types.map(|list| &*list[at]), |s| s.print_ident(*ident));
                    self.word(";");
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

fn made(kind: ast::ExprKind, span: rustc_span::Span) -> ast::Expr {
    return ast::Expr { id: ast::DUMMY_NODE_ID, kind, span, attrs: ast::AttrVec::new(), tokens: None };
}

fn block_of(stmts: thin_vec::ThinVec<ast::Stmt>, span: rustc_span::Span) -> Box<ast::Block> {
    return Box::new(ast::Block { stmts, id: ast::DUMMY_NODE_ID, rules: BlockCheckMode::Default, span });
}

fn stmt_of(kind: ast::StmtKind, span: rustc_span::Span) -> ast::Stmt {
    return ast::Stmt { id: ast::DUMMY_NODE_ID, kind, span };
}

/// The names a pattern makes, in order, each with whether it is mut.
/// 패턴이 만드는 이름들. 차례대로, mut 인지와 함께.
fn pattern_names(pat: &ast::Pat) -> Vec<(bool, Ident)> {
    let mut names = Vec::new();
    pat.walk(&mut |p| {
        if let PatKind::Ident(BindingMode(_, m), ident, _) = &p.kind {
            if is_binding_name(*ident) {
                names.push((m.is_mut(), *ident));
            }
        }
        true
    });
    return names;
}

impl<'a> State<'a> {
    /// let P = v else { … }; when require cannot take it (P is more than Some(name) or Ok(name)):
    ///   auto n = choose(v) { P => n, _ => { … } };          one name
    ///   (auto a, auto b) = choose(v) { P => (a, b), _ => { … } };   several
    ///   switch(v) { P => {} _ => { … } }                    none
    /// require 가 받지 못하는 let-else 는 choose 로 쓴다. 패턴이 맞으면 이름을 내고, 아니면 else 블록이 돈다.
    pub(crate) fn print_let_else_choose(&mut self, pat: &ast::Pat, init: &ast::Expr, els: &ast::Block) {
        // An | names the same names in each alternative: each counts once.
        // | 의 갈래마다 같은 이름이 나온다. 한 번씩만 센다.
        let mut names = pattern_names(pat);
        let mut seen = Vec::new();
        names.retain(|(_, ident)| if seen.contains(&ident.name) { false } else { seen.push(ident.name); true });
        if has_slice(pat) && !names.is_empty() {
            // A slice pattern cannot stand in a choose arm: the same thing as a match, which is opened
            // arm after arm, its names taken out as a tuple.
            // 슬라이스 패턴은 choose 갈래에 못 선다. 같은 뜻의 match 로 만들어 갈래를 차례로 연다.
            let span = init.span;
            let given: thin_vec::ThinVec<Box<ast::Expr>> = names.iter().map(|(_, ident)| Box::new(name_expr(ident.name.as_str(), span))).collect();
            let declared: thin_vec::ThinVec<ast::Pat> = names
                .iter()
                .map(|(mutable, ident)| {
                    let m = if *mutable { ast::Mutability::Mut } else { ast::Mutability::Not };
                    ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode(ByRef::No, m), *ident, None), span }
                })
                .collect();
            let (value, target) = if names.len() == 1 {
                (*given[0].clone(), declared[0].clone())
            } else {
                (made(ast::ExprKind::Tup(given), span), ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Tuple(declared), span })
            };
            let arm = |pat: ast::Pat, body: ast::Expr| ast::Arm {
                attrs: ast::AttrVec::new(),
                pat: Box::new(pat),
                guard: None,
                body: Some(Box::new(body)),
                span,
                id: ast::DUMMY_NODE_ID,
                is_placeholder: false,
            };
            let wild = ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Wild, span };
            let otherwise = made(ast::ExprKind::Block(Box::new(els.clone()), None), span);
            let test = made(ast::ExprKind::Match(Box::new(init.clone()), thin_vec::thin_vec![arm(pat.clone(), value), arm(wild, otherwise)], ast::MatchKind::Prefix), span);
            let ast::StmtKind::Let(local) = let_stmt(target, test, span).kind else { return };
            self.print_crs_let(&local);
            return;
        }
        if names.is_empty() {
            self.word("switch(");
            self.print_expr(init, FixupContext::default());
            self.word(") { ");
            let old = std::mem::replace(&mut self.marks, true);
            self.print_pat(pat);
            self.marks = old;
            self.word(" => {} _ => ");
            self.print_sink_block(els, Sink::Drop);
            self.word(" }");
            return;
        }
        let declared: Vec<String> = names
            .iter()
            .map(|(mutable, ident)| format!("{}auto {}", if *mutable { "mut " } else { "" }, ident.name))
            .collect();
        let given: Vec<String> = names.iter().map(|(_, ident)| ident.name.to_string()).collect();
        if names.len() == 1 {
            self.word(format!("{} = choose(", declared[0]));
        } else {
            self.word(format!("({}) = choose(", declared.join(", ")));
        }
        self.print_expr(init, FixupContext::default());
        self.word(") { ");
        let old = std::mem::replace(&mut self.marks, true);
        self.print_pat(pat);
        self.marks = old;
        if names.len() == 1 {
            self.word(format!(" => {}, _ => ", given[0]));
        } else {
            self.word(format!(" => ({}), _ => ", given.join(", ")));
        }
        self.print_sink_block(els, Sink::Drop);
        self.word(" };");
    }

    /// if let A = a && c && let B = b { then } else { els }: the tests from the left, one inside the other,
    /// a let as a switch and a plain condition as an if. When there is an else, the matched way leaves the
    /// block over the else with goto:
    ///   { switch(a) { A => { if(c) { switch(b) { B => { then goto matchedN; } _ => {} } } } _ => {} } els } matchedN:
    /// let 체인: 왼쪽부터 하나씩 안으로 겹친다. let 은 switch, 조건은 if. else 가 있으면 맞았을 때 goto 로
    /// else 를 건너뛴다.
    pub(crate) fn print_let_chain(&mut self, parts: &[&ast::Expr], then: &ast::Block, els: Option<&ast::Expr>, sink: Sink) {
        let span = then.span;
        let owned: Vec<Part> = parts
            .iter()
            .map(|part| match &part.kind {
                ast::ExprKind::Let(pat, scrutinee, ..) => Part::Let((**pat).clone(), (**scrutinee).clone()),
                _ => Part::Cond((*part).clone()),
            })
            .collect();
        let many = owned.iter().any(|part| matches!(part, Part::Let(pat, _) if alternatives_of(pat).len() > 1));
        let skip = (els.is_some() || many) && matches!(sink, Sink::Drop | Sink::Assign(_));
        let label = if skip { Some(self.new_label("matched", span)) } else { None };
        let mut stmts = self.chain_stmts(&owned, then, &sink, label.as_ref(), span);
        if let Some(els) = els {
            // The tests, then the else as the block's last value with the sink.
            // 검사들 다음에 else 가 블록의 마지막 값으로 sink 를 받는다.
            settle(&mut stmts);
            stmts.push(stmt_of(ast::StmtKind::Expr(Box::new(els.clone())), span));
        } else if many {
            settle(&mut stmts);
        }
        self.print_steps_block(stmts, if els.is_some() { sink } else { Sink::Drop }, label.as_ref(), span);
    }

    /// The tests of a let chain and the body. let [a] | [b, c] = v makes one chain for each alternative,
    /// tried in turn; what stands before it, and v itself, are worked out once for all of them.
    /// let 체인의 검사들과 몸통. 슬라이스가 든 | 는 갈래마다 체인 하나씩 차례로 시험한다. 그 앞의 조건과
    /// 값 v 는 모든 갈래를 위해 한 번만 계산한다.
    fn chain_stmts(&mut self, parts: &[Part], then: &ast::Block, sink: &Sink, label: Option<&ast::Label>, span: rustc_span::Span) -> thin_vec::ThinVec<ast::Stmt> {
        let split = parts.iter().position(|part| matches!(part, Part::Let(pat, value) if alternatives_of(pat).len() > 1 && !is_place(value)));
        if let Some(at) = split
            && let Part::Let(pat, value) = &parts[at]
        {
            let mut steps = Vec::new();
            for part in &parts[..at] {
                self.owned_part_steps(part, &mut steps);
            }
            let name = self.new_name("value");
            steps.push(Step::Hold(name.clone(), value.clone()));
            let mut rest = vec![Part::Let(pat.clone(), name_expr(&name, value.span))];
            rest.extend(parts[at + 1..].iter().cloned());
            let inner = self.chain_stmts(&rest, then, sink, label, span);
            return nest(steps, *block_of(inner, span), span).stmts.clone();
        }
        let mut ways: Vec<Vec<Part>> = vec![Vec::new()];
        for part in parts {
            match part {
                Part::Let(pat, value) => {
                    let found = alternatives_of(pat);
                    ways = ways
                        .into_iter()
                        .flat_map(|way| {
                            found.iter().map(move |alternative| {
                                let mut next = way.clone();
                                next.push(Part::Let(alternative.clone(), value.clone()));
                                next
                            })
                        })
                        .collect();
                }
                Part::Cond(_) => {
                    for way in ways.iter_mut() {
                        way.push(part.clone());
                    }
                }
            }
        }
        let mut stmts: thin_vec::ThinVec<ast::Stmt> = thin_vec::ThinVec::new();
        for way in ways {
            let mut steps = Vec::new();
            for part in &way {
                self.owned_part_steps(part, &mut steps);
            }
            let inner = sink_into(then, sink, label);
            stmts.extend(nest(steps, inner, span).stmts.iter().cloned());
        }
        return stmts;
    }

    fn owned_part_steps(&mut self, part: &Part, steps: &mut Vec<Step>) {
        match part {
            Part::Let(pat, value) => self.let_steps(pat, value, steps),
            Part::Cond(cond) => steps.push(Step::Cond(cond.clone())),
        }
    }

    /// A match that needs it (slice patterns, or a let in a guard), arm after arm:
    ///   { if(test of arm 1) { … body 1 goto matchedN; } if(test of arm 2) { … } last body } matchedN:
    /// 슬라이스 패턴이나 가드 안의 let 이 있는 match 는 갈래를 차례로 시험한다. 맞은 갈래는 goto 로 끝으로 간다.
    pub(crate) fn print_arm_chain(&mut self, scrutinee: &ast::Expr, arms: &[ast::Arm], sink: Sink) {
        let span = scrutinee.span;
        let skip = matches!(sink, Sink::Drop | Sink::Assign(_));
        let label = if skip { Some(self.new_label("matched", span)) } else { None };
        // match *boxed { … }: what is held is the box, and the items are taken as values.
        // match *상자 { … } : 붙잡는 것은 상자이고, 원소는 값으로 받는다.
        let (kept, by_value) = behind_deref(scrutinee);
        let held = if is_place(kept) { None } else { Some(self.new_name("slice")) };
        let value = match &held {
            Some(name) => name_expr(name, span),
            None => kept.clone(),
        };
        let value = if by_value { deref_of(value) } else { value };
        let mut stmts: thin_vec::ThinVec<ast::Stmt> = thin_vec::ThinVec::new();
        let mut caught = false;
        // [a] | [b, c] => body: one arm for each alternative, each with the same body.
        // 슬라이스가 든 | 갈래는 갈래마다 하나씩, 몸통은 똑같이.
        let arms: Vec<ast::Arm> = arms
            .iter()
            .flat_map(|arm| alternatives_of(&arm.pat).into_iter().map(move |pat| ast::Arm { pat: Box::new(pat), ..arm.clone() }))
            .collect();
        let arms = arms.as_slice();
        for (at, arm) in arms.iter().enumerate() {
            let Some(body) = &arm.body else { continue };
            let block = match &body.kind {
                ast::ExprKind::Block(blk, None) => (**blk).clone(),
                _ => *block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Expr(body.clone()), body.span)], body.span),
            };
            let last = at == arms.len() - 1;
            if last && arm.guard.is_none() && is_catch_all(&arm.pat) {
                // The last arm takes what is left; its value goes to the sink right here.
                // 마지막 갈래는 남은 것을 받는다. 그 값은 여기서 sink 로 간다.
                if let PatKind::Ident(..) = arm.pat.kind {
                    stmts.push(let_stmt((*arm.pat).clone(), value.clone(), span));
                }
                stmts.extend(sink_into(&block, &sink, None).stmts.iter().cloned());
                settle(&mut stmts);
                caught = true;
                break;
            }
            let mut steps = Vec::new();
            let names = binding_names(&arm.pat);
            // A slice pattern's names are references or copies already: nothing moves before the guard.
            // 슬라이스 패턴의 이름은 이미 참조나 복사본이다. 가드 전에 옮겨 가는 것이 없다.
            // The names go through a reference first only where cond uses them as bounds.as_slice() or
            // span.lo: those read the same through it. (n > 5 would not, and n is most often a copy.)
            // 이름이 bounds.as_slice() 나 span.lo 처럼만 쓰일 때만 참조를 거쳐 먼저 본다. 그런 쓰임은 참조를
            // 거쳐도 똑같이 읽힌다(n > 5 는 아니다. 그런 n 은 대개 복사되는 값이다).
            let first = arm.guard.as_ref().is_some_and(|guard| !names.is_empty() && !has_slice(&arm.pat) && only_reads_through(&guard.cond, &names));
            let mut guard = arm.guard.as_ref().map(|found| found.cond.clone());
            if first && let Some(cond) = guard.as_mut() {
                // Ok(expr) if cond: the shape and cond come first, and only then the names are taken, so a
                // failed cond moves nothing out of the value (the next arm still looks at it, as in Rust).
                // With no name in cond the shape has none. Else the shape is matched against &value under
                // names of its own (name_ref), and cond reads them through *.
                // 모양과 cond 를 먼저 보고 그 다음에 이름을 받는다. cond 가 틀려도 값에서 옮겨 가는 것이
                // 없다(Rust 와 같다). cond 에 이름이 없으면 모양에도 이름이 없다. 있으면 &값 에 대해
                // 따로 붙인 이름(이름_ref)으로 받고, cond 는 * 로 읽는다.
                if mentions(cond, &names) {
                    let read: Vec<rustc_span::Symbol> = names.iter().copied().filter(|name| mentions(cond, &[*name])).collect();
                    read_through(cond, &names);
                    let seen = seen_names(&only_names(&arm.pat, &read));
                    self.pattern_steps_by(&seen, &addr_of(value.clone(), false, span), &mut steps, false);
                } else {
                    self.pattern_steps_by(&without_names(&arm.pat), &value, &mut steps, by_value);
                }
            } else {
                self.pattern_steps_by(&arm.pat, &value, &mut steps, by_value);
            }
            if let Some(cond) = &guard {
                let mut parts = Vec::new();
                flatten_and(cond, &mut parts);
                for part in parts {
                    self.part_steps(part, &mut steps);
                }
            }
            if first {
                // The names again, now for the body; those it never reads stay out.
                // 이제 몸통을 위해 이름을 다시 받는다. 몸통이 읽지 않는 이름은 뺀다.
                let read: Vec<rustc_span::Symbol> = names.iter().copied().filter(|name| block_mentions(&block, *name)).collect();
                self.pattern_steps_by(&only_names(&arm.pat, &read), &value, &mut steps, by_value);
            }
            let inner = sink_into(&block, &sink, label.as_ref());
            stmts.extend(nest(steps, inner, span).stmts.iter().cloned());
            settle(&mut stmts);
        }
        if !caught {
            // No arm takes everything: rustc knows the arms cover all, so the end cannot be reached.
            // 모든 것을 받는 갈래가 없으면 끝에는 올 수 없다.
            let none = rustc_span::DUMMY_SP;
            let mac = ast::MacCall {
                path: ast::Path::from_ident(Ident::new(rustc_span::sym::unreachable, none)),
                args: Box::new(ast::DelimArgs {
                    dspan: rustc_ast::tokenstream::DelimSpan::from_single(none),
                    delim: rustc_ast::token::Delimiter::Parenthesis,
                    tokens: rustc_ast::tokenstream::TokenStream::default(),
                }),
            };
            stmts.push(stmt_of(ast::StmtKind::Semi(Box::new(made(ast::ExprKind::MacCall(Box::new(mac)), none))), none));
        }
        let core = made(ast::ExprKind::Block(block_of(stmts, span), label), span);
        let whole = match held {
            // switch(value) { auto sliceN => { … } }: the value and what it borrows live through the arms,
            // as they do for match.
            // 값과 그 값이 빌린 임시값이 갈래들 끝까지 산다(match 와 같다).
            Some(name) => hold(&name, kept.clone(), core, span),
            None => core,
        };
        self.print_tail(&whole, Sink::Drop);
    }

    fn new_name(&mut self, word: &str) -> String {
        self.hoist_count += 1;
        return format!("{word}{}", self.hoist_count);
    }

    fn new_label(&mut self, word: &str, span: rustc_span::Span) -> ast::Label {
        self.hoist_count += 1;
        return ast::Label { ident: Ident::from_str_and_span(&format!("'{word}{}", self.hoist_count), span) };
    }

    fn part_steps(&mut self, part: &ast::Expr, steps: &mut Vec<Step>) {
        match &part.kind {
            ast::ExprKind::Let(pat, scrutinee, ..) => self.let_steps(pat, scrutinee, steps),
            _ => steps.push(Step::Cond(part.clone())),
        }
    }

    /// let pat = scrutinee as steps: a slice opens into its length and items (the value held first when
    /// it is not a place), anything else is a switch.
    /// let 패턴 = 값 을 단계로. 슬라이스는 길이와 원소로 펴고, 그 밖은 switch 다.
    fn let_steps(&mut self, pat: &ast::Pat, scrutinee: &ast::Expr, steps: &mut Vec<Step>) {
        if has_slice(pat) {
            let (kept, by_value) = behind_deref(scrutinee);
            let value = if is_place(kept) {
                kept.clone()
            } else {
                let name = self.new_name("slice");
                steps.push(Step::Hold(name.clone(), kept.clone()));
                name_expr(&name, scrutinee.span)
            };
            let value = if by_value { deref_of(value) } else { value };
            self.pattern_steps_by(pat, &value, steps, by_value);
        } else {
            steps.push(Step::Match(Box::new(pat.clone()), scrutinee.clone()));
        }
    }

    /// The steps that test `pat` against `value`. A slice pattern opens into its length and its items:
    ///   [a, .., b]  →  if(v.len() >= 2) { auto a = &v[0]; auto b = &v[v.len() - 1]; … }
    /// value 를 pat 으로 시험하는 단계들. 슬라이스 패턴은 길이와 원소들로 편다.
    fn pattern_steps(&mut self, pat: &ast::Pat, value: &ast::Expr, steps: &mut Vec<Step>) {
        self.pattern_steps_by(pat, value, steps, false);
    }

    /// by_value: the items are taken as they are (under an explicit &[…]), not as references.
    /// by_value: 원소를 참조가 아니라 그대로 받는다(&[…] 아래에서).
    fn pattern_steps_by(&mut self, pat: &ast::Pat, value: &ast::Expr, steps: &mut Vec<Step>, by_value: bool) {
        if let PatKind::Ref(inner, ..) = &pat.kind {
            if has_slice(inner) {
                self.pattern_steps_by(inner, value, steps, true);
                return;
            }
        }
        // name @ [ … ]: the name takes the whole slice, then the slice pattern is opened as usual.
        // 이름 @ [ … ] : 이름은 슬라이스 전체를 받고, 안쪽 슬라이스 패턴은 늘 하던 대로 편다.
        if let PatKind::Ident(BindingMode(_, mutbl), ident, Some(sub)) = &pat.kind {
            if has_slice(sub) {
                let whole = ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode(ByRef::No, *mutbl), *ident, None), span: pat.span };
                steps.push(Step::Decl(Box::new(whole), value.clone()));
                self.pattern_steps_by(sub, value, steps, by_value);
                return;
            }
        }
        let PatKind::Slice(items) = &pat.kind else {
            if !is_catch_all(pat) || matches!(pat.kind, PatKind::Ident(..)) {
                match &pat.kind {
                    PatKind::Wild => {}
                    // A name like None or a CONST is a shape to test, not a new name.
                    // None 이나 상수 같은 이름은 새 이름이 아니라 시험할 모양이다.
                    PatKind::Ident(BindingMode(ByRef::No, _), ident, None) if is_binding_name(*ident) => {
                        steps.push(Step::Decl(Box::new(pat.clone()), value.clone()))
                    }
                    _ => steps.push(Step::Match(Box::new(pat.clone()), value.clone())),
                }
            }
            return;
        };
        let span = pat.span;
        let rest = items.iter().position(|item| is_rest(item));
        let fixed = items.len() - rest.map(|_| 1).unwrap_or(0);
        let len = method0(value.clone(), "len", span);
        if !(rest.is_some() && fixed == 0) {
            let op = if rest.is_some() { ast::BinOpKind::Ge } else { ast::BinOpKind::Eq };
            steps.push(Step::Cond(binary(op, len.clone(), int_lit(fixed, span), span)));
        }
        for (at, item) in items.iter().enumerate() {
            let place = match rest {
                Some(found) if at > found => {
                    let back = binary(ast::BinOpKind::Sub, len.clone(), int_lit(items.len() - at, span), span);
                    index(value.clone(), back, span)
                }
                _ => index(value.clone(), int_lit(at, span), span),
            };
            match &item.kind {
                PatKind::Wild | PatKind::Rest => {}
                // name @ .. : the part in the middle.
                PatKind::Ident(mode, ident, Some(sub)) if matches!(sub.kind, PatKind::Rest) => {
                    let after = items.len() - at - 1;
                    let end = if after == 0 { None } else {
                        Some(Box::new(binary(ast::BinOpKind::Sub, len.clone(), int_lit(after, span), span)))
                    };
                    let range = made(ast::ExprKind::Range(Some(Box::new(int_lit(at, span))), end, ast::RangeLimits::HalfOpen), span);
                    let part = addr_of(index(value.clone(), range, span), false, span);
                    let plain = ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode(ByRef::No, mode.1), *ident, None), span };
                    steps.push(Step::Decl(Box::new(plain), part));
                }
                PatKind::Ident(BindingMode(by_ref, mutbl), ident, None) if is_binding_name(*ident) => {
                    // A plain name takes a reference to its item, as the slice pattern did; ref mut a &mut.
                    // 이름은 원소의 참조를 받는다. ref mut 면 &mut.
                    let (taken, mutable) = match by_ref {
                        ByRef::Yes(_, m) => (addr_of(place, m.is_mut(), span), ast::Mutability::Not),
                        ByRef::No if mutbl.is_mut() => (place, ast::Mutability::Mut),
                        ByRef::No if by_value => (place, ast::Mutability::Not),
                        ByRef::No => (addr_of(place, false, span), ast::Mutability::Not),
                    };
                    let plain = ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode(ByRef::No, mutable), *ident, None), span };
                    steps.push(Step::Decl(Box::new(plain), taken));
                }
                _ if by_value => self.pattern_steps_by(item, &place, steps, true),
                _ => self.pattern_steps(item, &addr_of(place, false, span), steps),
            }
        }
    }

    /// The statements of a chain or of a match, as a block (with its label after it when it has one).
    /// 체인이나 match 의 문장들을 블록으로 찍는다(라벨이 있으면 뒤에 붙인다).
    fn print_steps_block(&mut self, stmts: thin_vec::ThinVec<ast::Stmt>, sink: Sink, label: Option<&ast::Label>, span: rustc_span::Span) {
        if label.is_none() && stmts.len() == 1 {
            if let ast::StmtKind::Expr(test) | ast::StmtKind::Semi(test) = &stmts[0].kind {
                self.print_tail(test, sink);
                return;
            }
        }
        let whole = block_of(stmts, span);
        let cb = self.cbox(0);
        let ib = self.ibox(0);
        self.sink = Some(sink);
        self.print_block(&whole, cb, ib);
        if let Some(found) = label {
            self.word(" ");
            self.word(label_name(found));
            self.word(":");
        }
    }
}

/// One step of a chain of tests, as this language writes it.
/// 이 언어로 쓴 검사 체인의 한 단계.
enum Step {
    /// if(cond) { … }
    Cond(ast::Expr),
    /// switch(value) { pat => { … } _ => {} }
    Match(Box<ast::Pat>, ast::Expr),
    /// auto name = value;
    Decl(Box<ast::Pat>, ast::Expr),
    /// switch(value) { auto name => { … } }: like Decl, but what the value borrows lives on.
    Hold(String, ast::Expr),
}

/// The steps one inside the other, around the innermost block.
/// 단계들을 안쪽 블록을 감싸며 겹친다.
fn nest(steps: Vec<Step>, inner: ast::Block, span: rustc_span::Span) -> Box<ast::Block> {
    let mut body = Box::new(inner);
    for step in steps.into_iter().rev() {
        body = match step {
            Step::Cond(cond) => {
                let test = made(ast::ExprKind::If(Box::new(cond), body, None), span);
                block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Expr(Box::new(test)), span)], span)
            }
            Step::Match(pat, value) => {
                let wild = Box::new(ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Wild, span });
                let arm = |pat: Box<ast::Pat>, body: Box<ast::Block>| ast::Arm {
                    attrs: ast::AttrVec::new(),
                    pat,
                    guard: None,
                    body: Some(Box::new(made(ast::ExprKind::Block(body, None), span))),
                    span,
                    id: ast::DUMMY_NODE_ID,
                    is_placeholder: false,
                };
                // auto n takes everything: no `_ => {}` after it (rustc would call that one unreachable).
                // auto n 은 모든 것을 받으니 뒤에 `_ => {}` 가 필요 없다.
                let arms = if is_catch_all(&pat) {
                    thin_vec::thin_vec![arm(pat, body)]
                } else {
                    thin_vec::thin_vec![arm(pat, body), arm(wild, block_of(thin_vec::ThinVec::new(), span))]
                };
                let test = made(ast::ExprKind::Match(Box::new(value), arms, ast::MatchKind::Prefix), span);
                block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Expr(Box::new(test)), span)], span)
            }
            Step::Decl(pat, value) => {
                let mut stmts = thin_vec::thin_vec![let_stmt(*pat, value, span)];
                stmts.extend(body.stmts.iter().cloned());
                block_of(stmts, span)
            }
            Step::Hold(name, value) => {
                let inner = made(ast::ExprKind::Block(body, None), span);
                block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Expr(Box::new(hold(&name, value, inner, span))), span)], span)
            }
        };
    }
    return body;
}

/// The matched block: its last value goes to the sink, then goto over the rest when there is a label.
/// 맞았을 때의 블록. 마지막 값은 sink 로 가고, 라벨이 있으면 goto 로 나머지를 건너뛴다.
fn sink_into(then: &ast::Block, sink: &Sink, label: Option<&ast::Label>) -> ast::Block {
    let span = then.span;
    let mut inner = then.clone();
    if let Some(last) = inner.stmts.last_mut() {
        if let ast::StmtKind::Expr(tail) = &last.kind {
            let value = tail.clone();
            // return x as the last value leaves: nothing goes to the sink (no `y = return x`).
            // 마지막 값이 return 처럼 떠나면 sink 로 갈 것이 없다.
            let gone = leaves(&value) || matches!(&value.kind, ast::ExprKind::MacCall(mac) if diverges(mac));
            let kind = match sink {
                _ if gone => Some(value.kind.clone()),
                Sink::Return => Some(ast::ExprKind::Ret(Some(value))),
                Sink::Assign(name) => Some(ast::ExprKind::Assign(Box::new(name_expr(name, span)), value, span)),
                // yield value; : the value of the choose arm this stands in.
                Sink::Yield => Some(ast::ExprKind::Yield(ast::YieldKind::Prefix(Some(value)))),
                Sink::Drop => None,
            };
            if let Some(kind) = kind {
                last.kind = ast::StmtKind::Semi(Box::new(made(kind, span)));
            }
        }
    }
    let gone = inner.stmts.last().is_some_and(|last| match &last.kind {
        ast::StmtKind::Expr(e) | ast::StmtKind::Semi(e) => leaves(e) || matches!(&e.kind, ast::ExprKind::MacCall(mac) if diverges(mac)),
        _ => false,
    });
    if let Some(found) = label
        && !gone
    {
        inner.stmts.push(stmt_of(ast::StmtKind::Semi(Box::new(made(ast::ExprKind::Break(Some(found.clone()), None), span))), span));
    }
    return inner;
}

/// A statement that ends a block's middle part takes its ; (a value left there would read as a tail).
/// 블록 중간의 마지막 문장은 ; 를 받는다.
fn settle(stmts: &mut thin_vec::ThinVec<ast::Stmt>) {
    if let Some(last) = stmts.last_mut() {
        if let ast::StmtKind::Expr(e) = &last.kind {
            last.kind = ast::StmtKind::Semi(e.clone());
        }
    }
}

fn has_slice(pat: &ast::Pat) -> bool {
    return match &pat.kind {
        PatKind::Slice(..) => true,
        PatKind::Or(alternatives) => alternatives.iter().any(|alternative| has_slice(alternative)),
        PatKind::Paren(inner) => has_slice(inner),
        // trait_segs @ [.., last]: a name for the whole slice, with a slice pattern inside.
        PatKind::Ident(_, _, Some(sub)) => has_slice(sub),
        // &[ch]: the slice behind a reference, its items taken by value.
        PatKind::Ref(inner, ..) => has_slice(inner),
        _ => false,
    };
}

/// [a] | [b, c] with a slice in it, as its alternatives (or the pattern alone).
/// 슬라이스가 든 | 패턴은 그 갈래들로, 아니면 패턴 하나로.
fn alternatives_of(pat: &ast::Pat) -> Vec<ast::Pat> {
    return match &pat.kind {
        PatKind::Or(found) if has_slice(pat) => found.iter().cloned().collect(),
        PatKind::Paren(inner) if has_slice(inner) => alternatives_of(inner),
        _ => vec![pat.clone()],
    };
}

fn is_rest(pat: &ast::Pat) -> bool {
    return match &pat.kind {
        PatKind::Rest => true,
        PatKind::Ident(_, _, Some(sub)) => matches!(sub.kind, PatKind::Rest),
        _ => false,
    };
}

fn is_catch_all(pat: &ast::Pat) -> bool {
    return match &pat.kind {
        PatKind::Wild => true,
        PatKind::Ident(_, ident, None) => is_binding_name(*ident),
        // x0 @ xn: both names take everything.
        PatKind::Ident(_, ident, Some(sub)) => is_binding_name(*ident) && is_catch_all(sub),
        _ => false,
    };
}

/// A path or fields of one: cheap to read again, and nothing happens when it is read.
/// 경로나 그 필드. 다시 읽어도 싸고, 읽는다고 무슨 일이 일어나지 않는다.
fn is_place(e: &ast::Expr) -> bool {
    return match &e.kind {
        ast::ExprKind::Path(..) => true,
        ast::ExprKind::Field(base, _) => is_place(base),
        _ => false,
    };
}

/// Does a match need its arms tried one after another (a slice pattern, or a let in a guard)?
/// match 의 갈래를 차례로 시험해야 하는가(슬라이스 패턴이나 가드 안의 let).
pub(crate) fn needs_arm_chain(arms: &[ast::Arm]) -> bool {
    return arms.iter().any(|arm| has_slice(&arm.pat) || arm.guard.as_ref().is_some_and(|guard| has_let(&guard.cond)));
}

fn name_expr(name: &str, span: rustc_span::Span) -> ast::Expr {
    return made(ast::ExprKind::Path(None, ast::Path::from_ident(Ident::from_str_and_span(name, span))), span);
}

fn name_pat(name: &str, span: rustc_span::Span) -> ast::Pat {
    return ast::Pat { id: ast::DUMMY_NODE_ID, kind: PatKind::Ident(BindingMode::NONE, Ident::from_str_and_span(name, span), None), span };
}

fn let_stmt(pat: ast::Pat, value: ast::Expr, span: rustc_span::Span) -> ast::Stmt {
    let local = ast::Local {
        id: ast::DUMMY_NODE_ID,
        super_: None,
        pat: Box::new(pat),
        ty: None,
        kind: ast::LocalKind::Init(Box::new(value)),
        span,
        colon_sp: None,
        attrs: ast::AttrVec::new(),
        tokens: None,
    };
    return stmt_of(ast::StmtKind::Let(Box::new(local)), span);
}

fn method0(receiver: ast::Expr, name: &str, span: rustc_span::Span) -> ast::Expr {
    let call = ast::MethodCall {
        seg: ast::PathSegment::from_ident(Ident::from_str_and_span(name, span)),
        receiver: Box::new(receiver),
        args: thin_vec::ThinVec::new(),
        span,
    };
    return made(ast::ExprKind::MethodCall(Box::new(call)), span);
}

fn binary(op: ast::BinOpKind, left: ast::Expr, right: ast::Expr, span: rustc_span::Span) -> ast::Expr {
    return made(ast::ExprKind::Binary(rustc_span::respan(span, op), Box::new(left), Box::new(right)), span);
}

fn int_lit(n: usize, span: rustc_span::Span) -> ast::Expr {
    let lit = rustc_ast::token::Lit { kind: rustc_ast::token::LitKind::Integer, symbol: rustc_span::Symbol::intern(&n.to_string()), suffix: None };
    return made(ast::ExprKind::Lit(lit), span);
}

fn index(base: ast::Expr, at: ast::Expr, span: rustc_span::Span) -> ast::Expr {
    return made(ast::ExprKind::Index(Box::new(base), Box::new(at), span), span);
}

fn addr_of(e: ast::Expr, mutable: bool, span: rustc_span::Span) -> ast::Expr {
    let m = if mutable { ast::Mutability::Mut } else { ast::Mutability::Not };
    return made(ast::ExprKind::AddrOf(ast::BorrowKind::Ref, m, Box::new(e)), span);
}

/// switch(value) { auto name => body }: a name for a value whose borrowed temporaries must live on.
/// 빌린 임시값이 살아 있어야 하는 값에 이름을 붙인다.
fn hold(name: &str, value: ast::Expr, body: ast::Expr, span: rustc_span::Span) -> ast::Expr {
    let body = if matches!(body.kind, ast::ExprKind::Block(_, None)) {
        body
    } else {
        made(ast::ExprKind::Block(block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Expr(Box::new(body)), span)], span), None), span)
    };
    let arm = ast::Arm {
        attrs: ast::AttrVec::new(),
        pat: Box::new(name_pat(name, span)),
        guard: None,
        body: Some(Box::new(body)),
        span,
        id: ast::DUMMY_NODE_ID,
        is_placeholder: false,
    };
    return made(ast::ExprKind::Match(Box::new(value), thin_vec::thin_vec![arm], ast::MatchKind::Prefix), span);
}

impl<'a> State<'a> {
    /// Path { segments, ..path }: this language has no struct update, so the struct is copied whole and the
    /// fields written are set one by one; then the copy goes to the sink.
    ///   mut Path updated1 = path;  updated1.segments = segments;  return(updated1);
    /// 이 언어에는 구조체 갱신이 없다. 통째로 복사한 뒤 적은 필드만 하나씩 바꾸고, 그 사본을 sink 로 보낸다.
    pub(crate) fn print_struct_update(&mut self, se: &ast::StructExpr, sink: Sink) {
        let ast::StructRest::Base(base) = &se.rest else { return };
        let name = self.new_name("updated");
        self.word("mut ");
        self.print_path(&se.path, false, 0);
        self.word(format!(" {name} = "));
        self.print_expr(base, FixupContext::default());
        self.word(";");
        for field in se.fields.iter() {
            self.space_if_not_bol();
            self.word(format!("{name}.{} = ", field.ident));
            self.print_expr(&field.expr, FixupContext::default());
            self.word(";");
        }
        self.space_if_not_bol();
        match sink {
            Sink::Drop => self.word(format!("{name};")),
            Sink::Return => self.word(format!("return({name});")),
            Sink::Assign(place) => self.word(format!("{place} = {name};")),
            Sink::Yield => self.word(format!("yield {name};")),
        }
    }
}

/// The words of CRust that a Rust name may be spelled like, where the name would read as the word:
/// switch(x), choose(x), require x, with(…), goto x, void. Rust's own keywords get r# from rustc already.
/// Rust 이름이 같은 글자를 가질 수 있는 CRust 낱말들. Rust 자신의 키워드는 rustc 가 이미 r# 을 붙인다.
pub(crate) fn is_crs_keyword(ident: Ident) -> bool {
    return matches!(ident.name.as_str(), "switch" | "choose" | "require" | "with" | "goto" | "void");
}

/// One part of a let chain, owned: a let with its pattern, or a plain condition.
/// let 체인의 한 부분: 패턴이 있는 let, 또는 그냥 조건.
#[derive(Clone)]
enum Part {
    Let(ast::Pat, ast::Expr),
    Cond(ast::Expr),
}

impl<'a> State<'a> {
    /// 'a: { … break 'a v; … } where a value is wanted: the block's last value and every break 'a v go to
    /// the sink, and a break leaves the block with goto:
    ///   auto x; { … x = v; goto a; … x = last; } a:
    /// 값을 내는 라벨 블록. 마지막 값과 break 'a v 의 값은 sink 로 가고, break 는 goto 로 블록을 나간다.
    pub(crate) fn print_value_label_block(&mut self, blk: &ast::Block, label: &ast::Label, sink: Sink) {
        self.label_sinks.push((label.ident.name, sink.clone()));
        let cb = self.cbox(0);
        let ib = self.ibox(0);
        self.sink = Some(sink);
        self.print_block(blk, cb, ib);
        self.label_sinks.pop();
        self.word(" ");
        self.word(label_name(label));
        self.word(":");
    }

    /// break 'a v when 'a: { … } gives a value: the value goes where the block's value goes.
    /// 값을 내는 라벨 블록으로 가는 break 'a v.
    pub(crate) fn print_value_break(&mut self, label: &ast::Label, value: &ast::Expr) -> bool {
        let Some((_, sink)) = self.label_sinks.iter().rev().find(|(name, _)| *name == label.ident.name).cloned() else {
            return false;
        };
        match sink {
            Sink::Assign(name) => {
                self.word(format!("{name} = "));
                self.print_expr(value, FixupContext::default());
                self.word(format!("; goto {}", label_name(label)));
            }
            Sink::Return => {
                self.word("return(");
                self.print_expr(value, FixupContext::default());
                self.word(")");
            }
            Sink::Yield => {
                self.word_nbsp("yield");
                self.print_expr(value, FixupContext::default());
            }
            Sink::Drop => {
                self.print_expr(value, FixupContext::default());
                self.word(format!("; goto {}", label_name(label)));
            }
        }
        return true;
    }
}

impl<'a> State<'a> {
    /// loop { … break v; … } where a value is wanted: this language has no value loop, so each break v
    /// puts v where the value goes and then breaks, as C would: { x = v; break; }
    /// 값을 내는 loop 는 없다. break 값 은 값을 갈 곳에 넣고 끊는다(C 처럼).
    pub(crate) fn print_value_loop(&mut self, e: &ast::Expr, sink: Sink) {
        let mut plain = e.clone();
        let label = match &plain.kind {
            ast::ExprKind::Loop(_, label, _) => label.as_ref().map(|found| found.ident.name),
            _ => None,
        };
        let mut breaks = ValueBreaks { label, depth: 0, sink };
        if let ast::ExprKind::Loop(body, _, _) = &mut plain.kind {
            rustc_ast::mut_visit::MutVisitor::visit_block(&mut breaks, body);
        }
        self.print_tail(&plain, Sink::Drop);
    }
}

/// Turns the breaks that give the loop its value into a value set where it goes, then a plain break.
/// loop 에 값을 주는 break 를 "값을 넣고 그냥 break" 로 바꾼다.
struct ValueBreaks {
    label: Option<rustc_span::Symbol>,
    depth: usize,
    sink: Sink,
}

impl rustc_ast::mut_visit::MutVisitor for ValueBreaks {
    fn visit_expr(&mut self, e: &mut ast::Expr) {
        match &e.kind {
            ast::ExprKind::Loop(..) | ast::ExprKind::While(..) | ast::ExprKind::ForLoop(..) => {
                self.depth += 1;
                rustc_ast::mut_visit::walk_expr(self, e);
                self.depth -= 1;
                return;
            }
            ast::ExprKind::Closure(..) | ast::ExprKind::Gen(..) => return,
            _ => {}
        }
        rustc_ast::mut_visit::walk_expr(self, e);
        let span = e.span;
        let ast::ExprKind::Break(target, Some(value)) = &e.kind else { return };
        let mine = match target {
            None => self.depth == 0,
            Some(found) => Some(found.ident.name) == self.label,
        };
        if !mine {
            return;
        }
        let value = value.clone();
        let leave = made(ast::ExprKind::Break(target.clone(), None), span);
        e.kind = match &self.sink {
            Sink::Return => ast::ExprKind::Ret(Some(value)),
            Sink::Yield => ast::ExprKind::Yield(ast::YieldKind::Prefix(Some(value))),
            Sink::Assign(name) => {
                let set = made(ast::ExprKind::Assign(Box::new(name_expr(name, span)), value, span), span);
                ast::ExprKind::Block(block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Semi(Box::new(set)), span), stmt_of(ast::StmtKind::Semi(Box::new(leave)), span)], span), None)
            }
            Sink::Drop => {
                let value = *value;
                ast::ExprKind::Block(block_of(thin_vec::thin_vec![stmt_of(ast::StmtKind::Semi(Box::new(value)), span), stmt_of(ast::StmtKind::Semi(Box::new(leave)), span)], span), None)
            }
        };
    }
}

/// *value as the thing matched: (value, true), the items then being values; else (the thing, false).
/// *값 을 시험하면 (값, true): 원소는 값으로 받는다. 아니면 (그것, false).
fn behind_deref(scrutinee: &ast::Expr) -> (&ast::Expr, bool) {
    return match &scrutinee.kind {
        ast::ExprKind::Unary(ast::UnOp::Deref, inner) => (&**inner, true),
        _ => (scrutinee, false),
    };
}

fn deref_of(value: ast::Expr) -> ast::Expr {
    let span = value.span;
    return made(ast::ExprKind::Unary(ast::UnOp::Deref, Box::new(value)), span);
}

/// The new names a pattern makes (not None or a CONST).
/// 패턴이 만드는 새 이름들(None 이나 상수는 빼고).
fn binding_names(pat: &ast::Pat) -> Vec<rustc_span::Symbol> {
    let mut names = Vec::new();
    pat.walk(&mut |found| {
        if let PatKind::Ident(_, ident, _) = &found.kind
            && is_binding_name(*ident)
        {
            names.push(ident.name);
        }
        true
    });
    return names;
}

/// Does `e` use one of `names`? A macro call counts as yes: its tokens are not looked into.
/// e 가 names 중 하나를 쓰는가? 매크로 호출은 안을 보지 않으니 쓴다고 본다.
fn mentions(e: &ast::Expr, names: &[rustc_span::Symbol]) -> bool {
    struct Mentions<'n> {
        names: &'n [rustc_span::Symbol],
        found: bool,
    }
    impl<'ast> Visitor<'ast> for Mentions<'_> {
        fn visit_path(&mut self, path: &'ast ast::Path) {
            if path.segments.len() == 1 && self.names.contains(&path.segments[0].ident.name) {
                self.found = true;
            }
            rustc_ast::visit::walk_path(self, path);
        }
        fn visit_mac_call(&mut self, _mac: &'ast ast::MacCall) {
            self.found = true;
        }
    }
    let mut look = Mentions { names, found: false };
    look.visit_expr(e);
    return look.found;
}

/// The pattern with its new names left out: Ok(expr) → Ok(_), name @ Some(_) → Some(_).
/// 새 이름을 뺀 패턴.
fn without_names(pat: &ast::Pat) -> ast::Pat {
    struct Strip;
    impl rustc_ast::mut_visit::MutVisitor for Strip {
        fn visit_pat(&mut self, found: &mut ast::Pat) {
            rustc_ast::mut_visit::walk_pat(self, found);
            if let PatKind::Ident(_, ident, sub) = &found.kind
                && is_binding_name(*ident)
            {
                found.kind = match sub {
                    Some(inner) => inner.kind.clone(),
                    None => PatKind::Wild,
                };
            }
        }
    }
    let mut plain = pat.clone();
    rustc_ast::mut_visit::MutVisitor::visit_pat(&mut Strip, &mut plain);
    return plain;
}

/// Does the if let or match `e` make a new name called `name` (one that would hide it inside)?
/// if let 이나 match 가 name 과 같은 새 이름을 만드는가(안쪽에서 그것을 가린다)?
fn shadows(e: &ast::Expr, name: &str) -> bool {
    let named = |pat: &ast::Pat| binding_names(pat).iter().any(|found| found.as_str() == name);
    return match &e.kind {
        ast::ExprKind::If(cond, _, els) => {
            let mut parts = Vec::new();
            flatten_and(cond, &mut parts);
            let here = parts.iter().any(|part| matches!(&part.kind, ast::ExprKind::Let(pat, ..) if named(pat)));
            here || els.as_ref().is_some_and(|other| shadows(other, name))
        }
        ast::ExprKind::Match(_, arms, _) => arms.iter().any(|arm| named(&arm.pat)),
        ast::ExprKind::Paren(inner) => shadows(inner, name),
        _ => false,
    };
}

/// The pattern for a look through a reference: every name plain (no ref or mut, which rustc does not
/// allow there) and called name_ref, so it hides nothing the next test reads.
/// 참조를 거쳐 보는 패턴. 이름은 모두 그냥(ref, mut 없이) 이름_ref 로 바꾼다. 다음 검사가 읽는 것을 가리지 않는다.
fn seen_names(pat: &ast::Pat) -> ast::Pat {
    struct Seen;
    impl rustc_ast::mut_visit::MutVisitor for Seen {
        fn visit_pat(&mut self, found: &mut ast::Pat) {
            rustc_ast::mut_visit::walk_pat(self, found);
            if let PatKind::Ident(mode, ident, _) = &mut found.kind
                && is_binding_name(*ident)
            {
                *mode = BindingMode(ByRef::No, ast::Mutability::Not);
                *ident = Ident::from_str_and_span(&format!("{}_ref", ident.name), ident.span);
            }
        }
    }
    let mut seen = pat.clone();
    rustc_ast::mut_visit::MutVisitor::visit_pat(&mut Seen, &mut seen);
    return seen;
}

/// Each of `names` in `e` becomes name_ref: bounds.as_slice() → bounds_ref.as_slice().
/// e 안의 names 는 이름_ref 가 된다.
fn read_through(e: &mut ast::Expr, names: &[rustc_span::Symbol]) {
    struct Through<'n> {
        names: &'n [rustc_span::Symbol],
    }
    impl rustc_ast::mut_visit::MutVisitor for Through<'_> {
        fn visit_expr(&mut self, found: &mut ast::Expr) {
            rustc_ast::mut_visit::walk_expr(self, found);
            if let ast::ExprKind::Path(None, path) = &mut found.kind
                && path.segments.len() == 1
                && self.names.contains(&path.segments[0].ident.name)
            {
                let ident = &mut path.segments[0].ident;
                *ident = Ident::from_str_and_span(&format!("{}_ref", ident.name), ident.span);
            }
        }
    }
    // a && let ExprKind::Struct(expr) = &expr.kind && expr.path …: after a let that makes the name
    // again, the name is that new one and stays as it is.
    // 이름을 다시 만드는 let 뒤에서는 그 이름이 새것이니 그대로 둔다.
    fn chain(e: &mut ast::Expr, names: &mut Vec<rustc_span::Symbol>) {
        match &mut e.kind {
            ast::ExprKind::Binary(op, left, right) if op.node == ast::BinOpKind::And => {
                chain(left, names);
                chain(right, names);
            }
            ast::ExprKind::Let(pat, scrutinee, ..) => {
                rustc_ast::mut_visit::MutVisitor::visit_expr(&mut Through { names }, scrutinee);
                let made_again = binding_names(pat);
                names.retain(|name| !made_again.contains(name));
            }
            _ => rustc_ast::mut_visit::MutVisitor::visit_expr(&mut Through { names }, e),
        }
    }
    chain(e, &mut names.to_vec());
}

/// Does `e` use `names` only as the receiver of a method or the base of a field (or not at all)?
/// Those read the same through a reference. A macro call counts as no: its tokens are not looked into.
/// e 가 names 를 메서드를 받는 쪽이나 필드의 바탕으로만 쓰는가? 그런 쓰임은 참조를 거쳐도 같다.
fn only_reads_through(e: &ast::Expr, names: &[rustc_span::Symbol]) -> bool {
    struct Uses<'n> {
        names: &'n [rustc_span::Symbol],
        other: bool,
    }
    impl Uses<'_> {
        fn named(&self, e: &ast::Expr) -> bool {
            return matches!(&e.kind, ast::ExprKind::Path(None, path) if path.segments.len() == 1 && self.names.contains(&path.segments[0].ident.name));
        }
    }
    impl<'ast> Visitor<'ast> for Uses<'_> {
        fn visit_expr(&mut self, e: &'ast ast::Expr) {
            match &e.kind {
                ast::ExprKind::MethodCall(call) if self.named(&call.receiver) => {
                    for arg in call.args.iter() {
                        self.visit_expr(arg);
                    }
                }
                ast::ExprKind::Field(base, _) if self.named(base) => {}
                _ if self.named(e) => self.other = true,
                _ => rustc_ast::visit::walk_expr(self, e),
            }
        }
        fn visit_mac_call(&mut self, _mac: &'ast ast::MacCall) {
            self.other = true;
        }
    }
    let mut look = Uses { names, other: false };
    look.visit_expr(e);
    return !look.other;
}

/// The pattern with only `keep` of its names; the others become _ (or their inner shape: name @ Some(_)).
/// keep 에 든 이름만 남긴 패턴. 나머지는 _ 가 된다.
fn only_names(pat: &ast::Pat, keep: &[rustc_span::Symbol]) -> ast::Pat {
    struct Keep<'k> {
        keep: &'k [rustc_span::Symbol],
    }
    impl rustc_ast::mut_visit::MutVisitor for Keep<'_> {
        fn visit_pat(&mut self, found: &mut ast::Pat) {
            rustc_ast::mut_visit::walk_pat(self, found);
            if let PatKind::Ident(_, ident, sub) = &found.kind
                && is_binding_name(*ident)
                && !self.keep.contains(&ident.name)
            {
                found.kind = match sub {
                    Some(inner) => inner.kind.clone(),
                    None => PatKind::Wild,
                };
            }
        }
    }
    let mut kept = pat.clone();
    rustc_ast::mut_visit::MutVisitor::visit_pat(&mut Keep { keep }, &mut kept);
    return kept;
}

/// Does the block read `name`? A macro call counts as yes.
/// 블록이 name 을 읽는가? 매크로 호출은 읽는다고 본다.
fn block_mentions(block: &ast::Block, name: rustc_span::Symbol) -> bool {
    let whole = made(ast::ExprKind::Block(Box::new(block.clone()), None), block.span);
    return mentions(&whole, &[name]);
}

