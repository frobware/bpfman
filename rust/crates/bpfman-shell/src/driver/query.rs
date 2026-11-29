//! Embedded jq evaluation at the shell's effect boundary.

use bpfman_shell_runtime::{QueryInput, QueryRequest, Value};
use bpfman_shell_syntax::canonical_number;
use jaq_core::{
    Compiler, Ctx, Cv, Error, Exn, RunPtr, ValXs, Vars, data,
    load::{Arena, File, Loader},
    native::{Filter, bome, run as native, v},
};
use jaq_json::{Rc, Val, read};
use jaq_std::ValT;
use serde_json::Value as Json;
use std::ops::Range;

use super::{bpfman::project, files::to_json};

type Data = data::JustLut<Val>;

pub(super) fn run(request: QueryRequest) -> Result<Vec<Value>, String> {
    let defs = jaq_core::defs()
        .chain(jaq_std::defs())
        .chain(jaq_json::defs())
        .filter(|def| !matches!(def.name, "debug" | "stderr" | "halt_error"));
    let custom: [Filter<RunPtr<Data>>; 6] = [
        ("fromjson", v(0), from_json),
        ("tojson", v(0), serialize_json),
        ("env", v(0), empty_environment),
        ("halt", v(1), halt_with_status),
        ("halt_error", v(1), halt_with_status),
        ("halt_error", v(0), |_| {
            Box::new(std::iter::once(Err(Exn::halt(5))))
        }),
    ];
    let functions = jaq_core::funs()
        .chain(jaq_std::funs())
        .chain(jaq_json::funs())
        .filter(|(name, _, _)| {
            !matches!(
                *name,
                "fromjson" | "tojson" | "env" | "debug_empty" | "stderr_empty" | "halt"
            )
        })
        .chain(custom.into_iter().map(native::<Data>));

    let arena = Arena::default();
    let source = File {
        code: request.filter.as_str(),
        path: (),
    };
    let modules = Loader::new(defs)
        .load(&arena, source)
        .map_err(|error| format!("jq: parse filter: {error:?}"))?;
    let filter = Compiler::default()
        .with_funs(functions)
        .compile(modules)
        .map_err(|error| format!("jq: compile filter: {error:?}"))?;

    let input = match request.input {
        QueryInput::JsonText(text) => {
            // Validate strict JSON while retaining the original numeric tokens for jaq.
            serde_json::from_str::<Json>(&text)
                .map_err(|error| format!("jq: input is not valid JSON: {error}"))?;
            text
        }
        QueryInput::Value(value) => to_json(&value)?.to_string(),
    };
    if !number_tokens(&input).all(|span| checked_number(&input[span]).is_some()) {
        return Err("jq: input contains a number out of range".to_owned());
    }
    let input =
        read_ordered_json(input.as_bytes()).map_err(|error| format!("jq: input: {error}"))?;

    let context = Ctx::<Data>::new(&filter.lut, Vars::new([]));
    filter
        .id
        .run((context, input))
        .map(|result| {
            let value = result.map_err(|exception| match exception.get_err() {
                Ok(error) => format!("jq: {error}"),
                Err(exception) => match exception.get_halt() {
                    Ok(code) => format!("jq: halt error (status {code})"),
                    Err(_) => "jq: unexpected filter control flow".to_owned(),
                },
            })?;
            project(jaq_to_shell_json(&value)?).map_err(|error| format!("jq: JSON output: {error}"))
        })
        .collect()
}

// Scan syntactically valid JSON so overwritten object members are checked too.
fn number_tokens(text: &str) -> impl Iterator<Item = Range<usize>> {
    let mut chars = text.char_indices().peekable();
    std::iter::from_fn(move || {
        while let Some((start, ch)) = chars.next() {
            match ch {
                '"' => {
                    while let Some((_, ch)) = chars.next() {
                        match ch {
                            '"' => break,
                            '\\' => {
                                chars.next();
                            }
                            _ => {}
                        }
                    }
                }
                '-' | '0'..='9' => {
                    while chars.peek().is_some_and(|&(_, ch)| {
                        matches!(ch, '0'..='9' | '.' | 'e' | 'E' | '+' | '-')
                    }) {
                        chars.next();
                    }
                    let end = chars.peek().map_or(text.len(), |&(index, _)| index);
                    return Some(start..end);
                }
                _ => {}
            }
        }
        None
    })
}

fn checked_number(text: &str) -> Option<String> {
    if text.contains(['.', 'e', 'E']) && !text.parse::<f64>().is_ok_and(f64::is_finite) {
        return None;
    }
    canonical_number(text)
}

fn parse_json(text: &[u8]) -> Result<Val, String> {
    serde_json::from_slice::<Json>(text).map_err(|error| error.to_string())?;
    read_ordered_json(text).map_err(|error| error.to_string())
}

fn read_ordered_json(text: &[u8]) -> Result<Val, read::Error> {
    let mut value = read::parse_single(text)?;
    sort_object_keys(&mut value);
    Ok(value)
}

// Keep object order deterministic when reading directly into jaq.
fn sort_object_keys(value: &mut Val) {
    match value {
        Val::Arr(items) => Rc::make_mut(items).iter_mut().for_each(sort_object_keys),
        Val::Obj(fields) => {
            let fields = Rc::make_mut(fields);
            fields.sort_keys();
            fields.values_mut().for_each(sort_object_keys);
        }
        _ => {}
    }
}

fn jaq_to_json(value: &Val) -> Result<Json, String> {
    let text = value.to_string();
    let json = serde_json::from_str(&text).map_err(|error| format!("jq: JSON output: {error}"))?;
    if !number_tokens(&text).all(|span| checked_number(&text[span]).is_some()) {
        return Err("jq: JSON output contains a number out of range".to_owned());
    }
    Ok(json)
}

// Check the engine spelling before serde can rewrite it and before projection.
fn jaq_to_shell_json(value: &Val) -> Result<Json, String> {
    let text = value.to_string();
    let mut normalized = String::with_capacity(text.len());
    let mut end = 0;
    for span in number_tokens(&text) {
        let number = checked_number(&text[span.clone()])
            .ok_or("jq: JSON output contains a number out of range")?;
        normalized.push_str(&text[end..span.start]);
        normalized.push_str(&number);
        end = span.end;
    }
    normalized.push_str(&text[end..]);
    serde_json::from_str(&normalized).map_err(|error| format!("jq: JSON output: {error}"))
}

fn from_json(cv: Cv<'_, Data>) -> ValXs<'_, Val> {
    let result = match &cv.1 {
        Val::TStr(text) => parse_json(text.as_ref()).ok(),
        _ => None,
    }
    .ok_or_else(|| Error::str(format_args!("fromjson cannot be applied to {}", cv.1)));
    bome(result)
}

fn serialize_json(cv: Cv<'_, Data>) -> ValXs<'_, Val> {
    let result = jaq_to_json(&cv.1)
        .and_then(|value| serde_json::to_string(&value).map_err(|error| error.to_string()))
        .map(Val::from)
        .map_err(Error::str);
    bome(result)
}

fn empty_environment(_: Cv<'_, Data>) -> ValXs<'_, Val> {
    bome(Ok(Val::obj(Default::default())))
}

fn halt_with_status(mut cv: Cv<'_, Data>) -> ValXs<'_, Val> {
    let status = cv.0.pop_var().as_f64().filter(|status| {
        (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(status) && status.fract() == 0.0
    });
    Box::new(std::iter::once(Err(match status {
        Some(status) => Exn::halt(status as i32),
        None => Error::str("halt status must be a signed 32-bit integer").into(),
    })))
}
