//! CRust: says the type at each `auto`, for the tool that writes types out (crust/tools/auto-types.mjs).
//! CRust: `auto` 자리마다 실제 타입을 알려 준다. 타입을 적어 주는 도구가 받아 쓴다.
//!
//! Nothing is said without the setting CRUST_AUTO_TYPES=<longest type to write>. With it, every `auto name` in
//! a .crs file is looked at once its type is known, and the type is written the way the module would write it:
//! each name as the module can say it (its own item, an import, `module::Name` through an imported module, or
//! the whole path when the module has no shorter one).
//!   - a type no longer than the limit is to be written out: `Type name`;
//!   - a longer one is written with the typedefs the module has (its own, or the ones it imports), for the
//!     whole type or for parts of it;
//!   - one still too long keeps its `auto` and is only told about, so a person can give it a name;
//!   - a type with no name to write (a closure, an impl) or one this language writes another way (an array, a
//!     function pointer) keeps its `auto`.
//! With CRUST_AUTO_TYPES_LOG=<file> the findings go to that file, one JSON object a line, and nothing is printed:
//! this way the tool works the same under rustc, cargo and x.py.

use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::OnceLock;

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::{self as hir, HirId};
use rustc_infer::infer::DefineOpaqueTypes;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt};
use rustc_span::{BytePos, Ident, Span, kw, sym};

use crate::FnCtxt;

struct Settings {
    limit: usize,
    log: Option<PathBuf>,
}

fn settings() -> Option<&'static Settings> {
    static SETTINGS: OnceLock<Option<Settings>> = OnceLock::new();
    SETTINGS
        .get_or_init(|| {
            let limit = std::env::var("CRUST_AUTO_TYPES").ok()?.parse().ok()?;
            let log = std::env::var_os("CRUST_AUTO_TYPES_LOG").map(PathBuf::from);
            Some(Settings { limit, log })
        })
        .as_ref()
}

pub(crate) fn auto_type<'tcx>(
    fcx: &FnCtxt<'_, 'tcx>,
    ident: Ident,
    hir_id: HirId,
    ty: Option<Ty<'tcx>>,
) {
    let Some(settings) = settings() else { return };
    let Some(ty) = ty else { return };
    if ty.has_infer() || ty.references_error() {
        return;
    }
    let Some(place) = place_of(fcx, ident) else { return };

    let module = fcx.tcx.parent_module(hir_id).to_local_def_id();
    let scope = scope_of(fcx.tcx, module);
    let fits = |text: &String| text.chars().count() <= settings.limit;
    // First with the plain names. Only a type too long that way is tried with the typedefs.
    let plain = Writer { fcx, scope: &scope, module: module.to_def_id(), span: ident.span, typedefs: false };
    let Some(name) = plain.ty(ty) else { return };
    let (written, long) = if fits(&name) {
        (Some(name), None)
    } else {
        let short = Writer { typedefs: true, ..plain }.ty(ty).unwrap_or(name);
        if fits(&short) { (Some(short), None) } else { (None, Some(short)) }
    };

    match (&settings.log, written, long) {
        (Some(log), Some(text), _) => tell(fcx, log, place, "text", &text),
        (Some(log), None, Some(long)) => tell(fcx, log, place, "long", &long),
        (None, Some(text), _) => {
            let forced = rustc_errors::Level::Warning(Some(
                rustc_errors::EmissionOverride::Forced { lint_id: None },
            ));
            rustc_errors::Diag::new(fcx.tcx.dcx(), forced, format!("`auto` here is `{text}`"))
                .with_span(ident.span)
                .with_span_suggestion_verbose(
                    place,
                    "write the type",
                    text,
                    rustc_errors::Applicability::MachineApplicable,
                )
                .emit();
        }
        _ => {}
    }
}

/// The longest type the fix of the "becomes a reference" warning writes out. A longer one keeps its `auto`.
const MARK_LIMIT: usize = 40;

/// The type of a name as its module can write it, for the fix of the "becomes a reference" warning: the plain
/// names first, then the module's typedefs when that is too long. None when the type has no name to write
/// there or stays too long.
pub(crate) fn written_type<'tcx>(
    fcx: &FnCtxt<'_, 'tcx>,
    ident: Ident,
    hir_id: HirId,
    ty: Ty<'tcx>,
) -> Option<String> {
    if ty.has_infer() || ty.references_error() {
        return None;
    }
    let module = fcx.tcx.parent_module(hir_id).to_local_def_id();
    let scope = scope_of(fcx.tcx, module);
    let fits = |text: &String| text.chars().count() <= MARK_LIMIT;
    let plain =
        Writer { fcx, scope: &scope, module: module.to_def_id(), span: ident.span, typedefs: false };
    let name = plain.ty(ty)?;
    if fits(&name) {
        return Some(name);
    }
    Writer { typedefs: true, ..plain }.ty(ty).filter(fits)
}

/// With CRUST_REF_MARKS_LOG=<file>, the fix of a "becomes a reference" warning goes to that file as a line of
/// JSON ({"file", "start", "end", "text"}), so a tool can write the marks into a whole build
/// (crust/tools/mark-refs.mjs). The warning itself is given as always.
pub(crate) fn tell_mark(fcx: &FnCtxt<'_, '_>, place: Span, fix: &str) {
    // The name of the log is read through the compiler's own tracked lookup, not std::env. With incremental
    // compilation a body whose code has not changed is not checked again: its warnings are only repeated from
    // what was kept, and nothing would be told here. A tracked variable whose value has changed makes the
    // bodies that asked for it be checked again, so a new log name is enough for the tool to hear of all.
    if let Ok(log) = fcx.tcx.env_var("CRUST_REF_MARKS_LOG") {
        tell(fcx, &PathBuf::from(log), place, "text", fix);
    }
}

/// Where the `auto` in front of this name stands, when the name is in a .crs file and has one: the bytes to
/// replace by the type (the `auto`, with a `&` or `&mut` mark in front of it).
fn place_of(fcx: &FnCtxt<'_, '_>, ident: Ident) -> Option<Span> {
    if ident.span.from_expansion() {
        return None;
    }
    let source_map = fcx.tcx.sess.source_map();
    let crs = source_map
        .span_to_filename(ident.span)
        .into_local_path()
        .is_some_and(|path| path.extension().is_some_and(|found| found == "crs"));
    if !crs {
        return None;
    }
    let before = source_map.span_to_prev_source(ident.span).ok()?;
    let trimmed = before.trim_end();
    let rest = trimmed.strip_suffix("auto")?;
    if rest.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    // `&auto x` and `&mut auto x`: the mark goes with the auto, since the type written has it
    let bare = rest.trim_end();
    let marked = ["&mut", "& mut", "&"].iter().find_map(|mark| bare.strip_suffix(mark));
    let kept = marked.map_or(rest.len(), |front| front.len());
    let lo = ident.span.lo() - BytePos((before.len() - kept) as u32);
    let hi = ident.span.lo() - BytePos((before.len() - trimmed.len()) as u32);
    Some(ident.span.with_lo(lo).with_hi(hi))
}

/// One finding for the tool, a line of JSON: {"file", "start", "end", and "text" (the type to write) or "long"
/// (a type too long to write)}. The line goes out in one write, so compilers that run side by side do not mix
/// their lines up.
fn tell(fcx: &FnCtxt<'_, '_>, log: &PathBuf, span: Span, key: &str, value: &str) {
    let source_map = fcx.tcx.sess.source_map();
    let start = source_map.lookup_byte_offset(span.lo());
    let end = source_map.lookup_byte_offset(span.hi());
    let Some(path) = start.sf.name.clone().into_local_path() else { return };
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().map(|dir| dir.join(&path)).unwrap_or(path)
    };
    let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let line = format!(
        "{{\"file\":\"{}\",\"start\":{},\"end\":{},\"{}\":\"{}\"}}\n",
        quoted(&path.to_string_lossy()),
        start.pos.0,
        end.pos.0,
        key,
        quoted(value),
    );
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// What a module can say: the name it has for each type, and its typedefs.
struct Scope {
    names: FxHashMap<DefId, String>,
    /// the shortest name first
    typedefs: Vec<(String, DefId)>,
}

thread_local! {
    /// A module is asked about once for every `auto` in it, so what it can say is worked out once.
    static SCOPES: RefCell<FxHashMap<LocalDefId, Rc<Scope>>> = RefCell::new(FxHashMap::default());
}

fn scope_of(tcx: TyCtxt<'_>, module: LocalDefId) -> Rc<Scope> {
    if let Some(known) = SCOPES.with(|scopes| scopes.borrow().get(&module).cloned()) {
        return known;
    }
    let scope = Rc::new(read_scope(tcx, module));
    SCOPES.with(|scopes| scopes.borrow_mut().insert(module, scope.clone()));
    scope
}

/// Reads the names off the module's items: its own types, and what its `use` lines bring in.
fn read_scope(tcx: TyCtxt<'_>, module: LocalDefId) -> Scope {
    let named = |kind: DefKind| {
        matches!(
            kind,
            DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TyAlias | DefKind::ForeignTy
        )
    };
    let here = module.to_def_id();
    let children = |module: DefId| match module.as_local() {
        Some(local) => tcx.module_children_local(local),
        None => tcx.module_children(module),
    };
    let types_in = |module: DefId, front: &str, into: &mut Vec<(String, DefId)>| {
        for child in children(module) {
            // only what this module may name: a private type of another module is left out
            if let Res::Def(kind, found) = child.res
                && named(kind)
                && child.vis.is_accessible_from(here, tcx)
            {
                into.push((format!("{front}{}", child.ident), found));
            }
        }
    };
    // by name (its own items and `use a::Name;`), by `use a::*;`, and through a module (`use a::m;` gives m::Name)
    let mut direct: Vec<(String, DefId)> = Vec::new();
    let mut starred: Vec<(String, DefId)> = Vec::new();
    let mut through: Vec<(String, DefId)> = Vec::new();

    let module_id = rustc_span::def_id::LocalModId::new_unchecked(module);
    for id in tcx.hir_module_free_items(module_id) {
        let item = tcx.hir_item(id);
        let own = item.owner_id.to_def_id();
        match item.kind {
            hir::ItemKind::Use(tree) => {
                // `use a::{b, c::*};` holds more imports inside: each is looked at
                let mut open = vec![tree];
                while let Some(tree) = open.pop() {
                    let found = match tree.prefix.res.type_ns {
                        Some(Res::Def(kind, found)) => Some((kind, found)),
                        _ => None,
                    };
                    match (tree.kind, found) {
                        (hir::UseKind::Nested { items }, _) => {
                            open.extend(items.iter().map(|(inner, _, _)| *inner));
                        }
                        (hir::UseKind::Single(name), Some((DefKind::Mod, found))) => {
                            // `use a::m::{self};` brings the module in by its own name, m
                            let name = if name.name == kw::SelfLower {
                                tree.prefix.segments.iter().rev().map(|part| part.ident).find(|part| part.name != kw::SelfLower)
                            } else {
                                Some(name)
                            };
                            if let Some(name) = name {
                                types_in(found, &format!("{name}::"), &mut through);
                            }
                        }
                        (hir::UseKind::Single(name), Some((kind, found))) if named(kind) => {
                            direct.push((name.to_string(), found));
                        }
                        (hir::UseKind::Glob, Some((DefKind::Mod, found))) => {
                            types_in(found, "", &mut starred);
                        }
                        _ => {}
                    }
                }
            }
            // a module of its own: `inner::Name`
            hir::ItemKind::Mod(..) => {
                types_in(own, &format!("{}::", tcx.item_name(own)), &mut through);
            }
            _ if named(tcx.def_kind(own)) => direct.push((tcx.item_name(own).to_string(), own)),
            _ => {}
        }
    }
    direct.retain(|(name, _)| name != "_");

    // The weakest way to say a name goes in first, and a stronger one takes its place.
    let mut names: FxHashMap<DefId, String> = FxHashMap::default();
    for (name, found) in &through {
        let shorter = names.get(found).is_none_or(|had| name.len() < had.len());
        if shorter {
            names.insert(*found, name.clone());
        }
    }
    // The names every module has, unless the module gave the word to something else.
    let taken: FxHashSet<&str> =
        direct.iter().chain(starred.iter()).map(|(name, _)| name.as_str()).collect();
    let everywhere = [
        ("Option", tcx.get_diagnostic_item(sym::Option)),
        ("Result", tcx.get_diagnostic_item(sym::Result)),
        ("Vec", tcx.get_diagnostic_item(sym::Vec)),
        ("String", tcx.lang_items().string()),
        ("Box", tcx.lang_items().owned_box()),
    ];
    for (name, found) in everywhere {
        if let Some(found) = found
            && !taken.contains(name)
        {
            names.insert(found, String::from(name));
        }
    }
    for (name, found) in starred.iter().chain(direct.iter()) {
        names.insert(*found, name.clone());
    }

    let mut typedefs: Vec<(String, DefId)> = direct
        .into_iter()
        .chain(starred)
        .chain(through)
        .filter(|(_, found)| tcx.def_kind(*found) == DefKind::TyAlias)
        .collect();
    // The shortest way to write it wins; the same length goes by name, so the answer does not change by run.
    typedefs.sort_by(|a, b| (a.0.len(), &a.0).cmp(&(b.0.len(), &b.0)));
    typedefs.dedup();
    Scope { names, typedefs }
}

/// Writes a type the way the module would write it.
#[derive(Clone, Copy)]
struct Writer<'a, 'tcx> {
    fcx: &'a FnCtxt<'a, 'tcx>,
    scope: &'a Scope,
    /// the module the type is written in
    module: DefId,
    span: Span,
    /// whether a typedef of the module may stand for the type, or for a part of it
    typedefs: bool,
}

impl<'a, 'tcx> Writer<'a, 'tcx> {
    /// The type as text, or None when it has no name to write here.
    fn ty(&self, ty: Ty<'tcx>) -> Option<String> {
        match ty.kind() {
            ty::Bool | ty::Char | ty::Int(_) | ty::Uint(_) | ty::Float(_) | ty::Str => {
                Some(ty.to_string())
            }
            ty::Param(param) => {
                let name = param.name.to_string();
                // `impl Trait` in a parameter list is a type with no name
                if name.starts_with("impl ") { None } else { Some(name) }
            }
            _ => {
                if self.typedefs
                    && let Some(text) = self.by_typedef(ty)
                {
                    return Some(text);
                }
                match ty.kind() {
                    ty::Adt(def, args) => self.path(def.did(), args),
                    ty::Foreign(found) => self.name(found),
                    ty::Ref(_, inner, mutability) => {
                        Some(format!("&{}{}", mutability.prefix_str(), self.ty(inner)?))
                    }
                    ty::RawPtr(inner, mutability) => {
                        Some(format!("*{} {}", mutability.ptr_str(), self.ty(inner)?))
                    }
                    ty::Slice(inner) => Some(format!("[{}]", self.ty(inner)?)),
                    ty::Tuple(parts) => {
                        let mut texts = Vec::with_capacity(parts.len());
                        for part in parts.iter() {
                            texts.push(self.ty(part)?);
                        }
                        Some(match texts.len() {
                            1 => format!("({},)", texts[0]),
                            _ => format!("({})", texts.join(", ")),
                        })
                    }
                    // An array and a function pointer are written another way in this language; the rest (a
                    // closure, an impl, a dyn, a type of a trait) are left to auto.
                    _ => None,
                }
            }
        }
    }

    /// `Name` or `Name<'_, T>`: the arguments a type takes by default are left out, as people leave them out.
    fn path(&self, found: DefId, args: ty::GenericArgs<'tcx>) -> Option<String> {
        let tcx = self.fcx.tcx;
        let shown = tcx.generics_of(found).own_args_no_defaults(tcx, args.as_slice());
        Some(format!("{}{}", self.name(found)?, self.args(shown)?))
    }

    /// What goes in the `< >`, or nothing when there is none.
    fn args(&self, args: &[ty::GenericArg<'tcx>]) -> Option<String> {
        let mut texts = Vec::with_capacity(args.len());
        for arg in args {
            match arg.kind() {
                ty::GenericArgKind::Lifetime(_) => texts.push(String::from("'_")),
                ty::GenericArgKind::Type(inner) => texts.push(self.ty(inner)?),
                ty::GenericArgKind::Const(_) => return None,
            }
        }
        Some(if texts.is_empty() { String::new() } else { format!("<{}>", texts.join(", ")) })
    }

    /// The name the module has for a type. With none, the whole path: `crate::a::Name` or `other::a::Name`.
    fn name(&self, found: DefId) -> Option<String> {
        if let Some(name) = self.scope.names.get(&found) {
            return Some(name.clone());
        }
        let tcx = self.fcx.tcx;
        // The whole path can only be written when every step of it may be named from here.
        let mut step = found;
        loop {
            if !tcx.visibility(step).is_accessible_from(self.module, tcx) {
                return None;
            }
            match tcx.opt_parent(step) {
                Some(parent) if tcx.def_kind(parent) == DefKind::Mod && !parent.is_crate_root() => step = parent,
                _ => break,
            }
        }
        let path = rustc_middle::ty::print::with_crate_prefix!(
            rustc_middle::ty::print::with_no_trimmed_paths!(tcx.def_path_str(found))
        );
        // a type made inside a function or a block has no path that can be written
        if path.contains('{') || path.contains('<') { None } else { Some(path) }
    }

    /// The first typedef of the module that names this type: `Name`, `Name<'_, T>` or `module::Name`.
    fn by_typedef(&self, ty: Ty<'tcx>) -> Option<String> {
        self.scope.typedefs.iter().find_map(|(name, typedef)| {
            self.named_by(*typedef, ty).map(|args| format!("{name}{args}"))
        })
    }

    /// Whether the typedef names this type, and with what in its `< >`. The typedef's parameters are left open,
    /// its type is set equal to ours, and what the parameters became is read back.
    fn named_by(&self, typedef: DefId, ty: Ty<'tcx>) -> Option<String> {
        let fcx = self.fcx;
        let tcx = fcx.tcx;
        // A quick look first: the two must be the same kind of type, and the same struct when they are one.
        let shape = tcx.type_of(typedef).skip_binder();
        let alike = match (shape.kind(), ty.kind()) {
            // `typedef T Same<T>;` would name every type: of no use here
            (ty::Param(_) | ty::Alias(..), _) => false,
            (ty::Adt(theirs, _), ty::Adt(ours, _)) => theirs.did() == ours.did(),
            (theirs, ours) => std::mem::discriminant(&theirs) == std::mem::discriminant(&ours),
        };
        if !alike {
            return None;
        }
        fcx.probe(|_| {
            let args = fcx.fresh_args_for_item(self.span, typedef);
            let theirs = tcx.type_of(typedef).instantiate(tcx, args).skip_norm_wip();
            let cause = fcx.misc(self.span);
            // what else would have to hold is not asked: the tool builds the code again with the type written in
            let _rest =
                fcx.eq_raw(&cause, fcx.param_env, DefineOpaqueTypes::No, theirs, ty).ok()?;
            let args = fcx.deeply_resolve_ignoring_regions(args);
            if args.iter().any(|arg| arg.has_non_region_infer()) {
                return None;
            }
            self.args(args.as_slice())
        })
    }
}
