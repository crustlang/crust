use std::borrow::Cow;

pub use rustc_error_messages::FluentArgs;
use rustc_error_messages::{DiagArgMap, DiagArgName, IntoDiagArg, langid, register_functions};
use tracing::{debug, trace};

use crate::fluent_bundle::FluentResource;
use crate::{DiagArg, DiagMessage, Style, fluent_bundle};

/// Convert diagnostic arguments (a rustc internal type that exists to implement
/// `Encodable`/`Decodable`) into `FluentArgs` which is necessary to perform formatting.
fn to_fluent_args<'iter>(iter: impl Iterator<Item = DiagArg<'iter>>) -> FluentArgs<'static> {
    let mut args = if let Some(size) = iter.size_hint().1 {
        FluentArgs::with_capacity(size)
    } else {
        FluentArgs::new()
    };

    for (k, v) in iter {
        args.set(k.clone(), v.clone());
    }

    args
}

/// Convert `DiagMessage`s to a string
pub fn format_diag_messages(messages: &[(DiagMessage, Style)], args: &DiagArgMap) -> String {
    messages.iter().map(|(m, _)| format_diag_message(m, args)).collect::<String>()
}

/// Convert a `DiagMessage` to a string
pub fn format_diag_message<'a>(message: &'a DiagMessage, args: &DiagArgMap) -> Cow<'a, str> {
    match message {
        DiagMessage::Str(msg) => Cow::Borrowed(msg),
        DiagMessage::Inline(msg) => format_fluent_str(msg, args),
    }
}

fn format_fluent_str(message: &str, args: &DiagArgMap) -> Cow<'static, str> {
    // crust: the reader's language first (crust_lang.rs). A translation that does not format falls back to
    // the English message, so a bad line in a table never stops the compiler.
    // crust: 읽는 사람의 언어 먼저. 번역이 틀을 깨뜨리면 영어로 돌아가서, 표가 틀려도 컴파일러는 멈추지 않는다.
    if let Some(found) = crate::crust_lang::translated(message)
        && let Ok(done) = try_format_fluent_str(found, args)
    {
        return Cow::Owned(done);
    }
    match try_format_fluent_str(message, args) {
        Ok(done) => Cow::Owned(done),
        Err(errs) => panic!("Fluent errors while formatting message: {errs}"),
    }
}

// The formatting itself; Err when the template does not parse or a value is missing.
// 실제로 틀을 채우는 곳. 틀을 못 읽거나 값이 빠지면 Err.
fn try_format_fluent_str(message: &str, args: &DiagArgMap) -> Result<String, String> {
    trace!(?message, ?args);
    const GENERATED_MSG_ID: &str = "generated_msg";
    let resource = FluentResource::try_new(format!("{GENERATED_MSG_ID} = {message}\n"))
        .map_err(|(_, errs)| format!("{errs:?}"))?;
    let mut bundle = fluent_bundle::FluentBundle::new(vec![langid!("en-US")]);
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).map_err(|errs| format!("{errs:?}"))?;
    register_functions(&mut bundle);
    let message = bundle.get_message(GENERATED_MSG_ID).ok_or("no message")?;
    let value = message.value().ok_or("no value")?;
    let args = to_fluent_args(args.iter());

    let mut errs = vec![];
    let formatted = bundle.format_pattern(value, Some(&args), &mut errs).to_string();
    debug!(?formatted, ?errs);
    if errs.is_empty() {
        return Ok(formatted);
    }

    return Err(format!("{errs:?}"));
}

pub trait DiagMessageAddArg {
    fn arg(self, name: impl Into<DiagArgName>, arg: impl IntoDiagArg) -> EagerDiagMessageBuilder;
}

pub struct EagerDiagMessageBuilder {
    fluent_str: Cow<'static, str>,
    args: DiagArgMap,
}

impl DiagMessageAddArg for EagerDiagMessageBuilder {
    fn arg(
        mut self,
        name: impl Into<DiagArgName>,
        arg: impl IntoDiagArg,
    ) -> EagerDiagMessageBuilder {
        let name = name.into();
        let value = arg.into_diag_arg(&mut None);
        debug_assert!(
            !self.args.contains_key(&name) || self.args.get(&name) == Some(&value),
            "arg {} already exists",
            name
        );
        self.args.insert(name, value);
        self
    }
}

impl DiagMessageAddArg for DiagMessage {
    fn arg(self, name: impl Into<DiagArgName>, arg: impl IntoDiagArg) -> EagerDiagMessageBuilder {
        let DiagMessage::Inline(fluent_str) = self else {
            panic!("Tried to eagerly format an already formatted message")
        };
        EagerDiagMessageBuilder { fluent_str, args: Default::default() }.arg(name, arg)
    }
}

impl EagerDiagMessageBuilder {
    pub fn format(self) -> DiagMessage {
        DiagMessage::Str(format_fluent_str(&self.fluent_str, &self.args))
    }
}
