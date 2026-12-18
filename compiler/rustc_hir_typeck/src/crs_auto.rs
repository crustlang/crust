//! CRust: says the type at each `auto`, for the tool that writes types out (crust/tools/auto-types.mjs).
//! CRust: `auto` 자리마다 실제 타입을 알려 준다. 타입을 적어 주는 도구가 받아 쓴다.
//!
//! Nothing is said without the setting CRUST_AUTO_TYPES=<longest type to write>. With it, every `auto name` in
//! a .crs file is looked at once its type is known:
//!   - a type with a name no longer than the limit is to be written out: `Type name`;
//!   - a longer one is written by its typedef when the module has one for it (its own, or one it imports);
//!   - a longer one with no typedef keeps its `auto` and is only told about, so a person can name it;
//!   - a type with no name to write (a closure, an impl) or one this language writes another way (an array, a
//!     function pointer) keeps its `auto`.
//! With CRUST_AUTO_TYPES_LOG=<file> the findings go to that file, one JSON object a line, and nothing is printed:
//! this way the tool works the same under rustc, cargo and x.py.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::DefId;
use rustc_hir::{self as hir, HirId};
use rustc_infer::infer::DefineOpaqueTypes;
use rustc_middle::ty::{self, Ty, TypeVisitableExt};
use rustc_span::{BytePos, Ident, Span};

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

/// The place of an `auto` in its file: the bytes to replace (the `auto`, with a `&` or `&mut` mark in front of
/// it) by the type.
struct Place {
    span: Span,
}

pub(crate) fn auto_type<'tcx>(
    fcx: &FnCtxt<'_, 'tcx>,
    ident: Ident,
    hir_id: HirId,
    ty: Option<Ty<'tcx>>,
) {
    let Some(settings) = settings() else { return };
    let Some(ty) = ty else { return };
    let Some(place) = place_of(fcx, ident) else { return };

    let name = rustc_middle::ty::print::with_forced_trimmed_paths!(ty.to_string());
    let named = !ty.has_infer()
        && !ty.references_error()
        && !["; ", "fn(", "{", "impl ", "!", "@"].iter().any(|part| name.contains(part));
    if !named {
        return;
    }
    let fits = |text: &String| text.chars().count() <= settings.limit;
    let written = if fits(&name) {
        Some(name.clone())
    } else {
        typedef_for(fcx, hir_id, ty, ident.span).filter(fits)
    };

    match (&settings.log, written) {
        (Some(log), Some(text)) => tell(fcx, log, place.span, "text", &text),
        (Some(log), None) => tell(fcx, log, place.span, "long", &name),
        (None, Some(text)) => {
            let forced = rustc_errors::Level::Warning(Some(
                rustc_errors::EmissionOverride::Forced { lint_id: None },
            ));
            rustc_errors::Diag::new(fcx.tcx.dcx(), forced, format!("`auto` here is `{text}`"))
                .with_span(ident.span)
                .with_span_suggestion_verbose(
                    place.span,
                    "write the type",
                    text,
                    rustc_errors::Applicability::MachineApplicable,
                )
                .emit();
        }
        (None, None) => {}
    }
}

/// Where the `auto` in front of this name stands, when the name is in a .crs file and has one.
fn place_of(fcx: &FnCtxt<'_, '_>, ident: Ident) -> Option<Place> {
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
    Some(Place { span: ident.span.with_lo(lo).with_hi(hi) })
}

/// One finding for the tool, a line of JSON: {"file", "start", "end", and "text" (the type to write) or "long"
/// (a type too long to write, with no typedef)}. The line goes out in one write, so compilers that run side by
/// side do not mix their lines up.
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

/// The typedef of this module that names the type, written as the module would write it: `Name`, `Name<'_, T>`
/// or `module::Name`. The typedefs looked at are the module's own ones and the ones it imports (by name, through
/// a module it imports, or by `*`).
fn typedef_for<'tcx>(
    fcx: &FnCtxt<'_, 'tcx>,
    hir_id: HirId,
    ty: Ty<'tcx>,
    span: Span,
) -> Option<String> {
    let tcx = fcx.tcx;
    let module = tcx.parent_module(hir_id);
    let mut known: Vec<(String, DefId)> = Vec::new();
    let children = |module: DefId| match module.as_local() {
        Some(local) => tcx.module_children_local(local),
        None => tcx.module_children(module),
    };
    let typedefs_in = |module: DefId, front: &str, known: &mut Vec<(String, DefId)>| {
        for child in children(module) {
            if let Res::Def(DefKind::TyAlias, found) = child.res {
                known.push((format!("{front}{}", child.ident), found));
            }
        }
    };

    for id in tcx.hir_module_free_items(module) {
        let item = tcx.hir_item(id);
        let own = item.owner_id.to_def_id();
        match item.kind {
            hir::ItemKind::Use(tree) => {
                // `use a::{b, c::*};` holds more imports inside: each is looked at
                let mut open = vec![tree];
                while let Some(tree) = open.pop() {
                    let found = match tree.prefix.res.type_ns {
                        Some(Res::Def(what, found)) => Some((what, found)),
                        _ => None,
                    };
                    match (tree.kind, found) {
                        (hir::UseKind::Nested { items }, _) => {
                            open.extend(items.iter().map(|(inner, _, _)| *inner));
                        }
                        (hir::UseKind::Single(name), Some((DefKind::TyAlias, found))) => {
                            known.push((name.to_string(), found));
                        }
                        (hir::UseKind::Single(name), Some((DefKind::Mod, found))) => {
                            typedefs_in(found, &format!("{name}::"), &mut known);
                        }
                        (hir::UseKind::Glob, Some((DefKind::Mod, found))) => {
                            typedefs_in(found, "", &mut known);
                        }
                        _ => {}
                    }
                }
            }
            _ if tcx.def_kind(own) == DefKind::TyAlias => {
                known.push((tcx.item_name(own).to_string(), own));
            }
            _ => {}
        }
    }

    // The shortest way to write it wins; the same length goes by name, so the answer does not change by run.
    known.sort_by(|a, b| (a.0.len(), &a.0).cmp(&(b.0.len(), &b.0)));
    known.dedup();
    known.into_iter().find_map(|(name, typedef)| {
        named_by(fcx, typedef, ty, span).map(|args| format!("{name}{args}"))
    })
}

/// Whether the typedef names this type, and with what in its `< >`: `<'_, T>`, or nothing when it takes none.
/// The typedef's parameters are left open, its type is set equal to ours, and what the parameters became is
/// read back.
fn named_by<'tcx>(
    fcx: &FnCtxt<'_, 'tcx>,
    typedef: DefId,
    ty: Ty<'tcx>,
    span: Span,
) -> Option<String> {
    let tcx = fcx.tcx;
    fcx.probe(|_| {
        let args = fcx.fresh_args_for_item(span, typedef);
        let theirs = tcx.type_of(typedef).instantiate(tcx, args).skip_norm_wip();
        // `typedef T Same<T>;` would name every type: of no use here
        if theirs.is_ty_var() {
            return None;
        }
        let cause = fcx.misc(span);
        // what else would have to hold is not asked: the tool compiles the file again with the type written in
        let _rest = fcx.eq_raw(&cause, fcx.param_env, DefineOpaqueTypes::No, theirs, ty).ok()?;
        let args = fcx.deeply_resolve_ignoring_regions(args);
        let mut parts: Vec<String> = Vec::new();
        for arg in args.iter() {
            match arg.kind() {
                ty::GenericArgKind::Lifetime(_) => parts.push(String::from("'_")),
                _ if arg.has_non_region_infer() => return None,
                _ => parts.push(rustc_middle::ty::print::with_forced_trimmed_paths!(arg.to_string())),
            }
        }
        Some(if parts.is_empty() { String::new() } else { format!("<{}>", parts.join(", ")) })
    })
}
