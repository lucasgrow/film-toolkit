//! Template expansion engine.

use serde_json::{Map, Value};

use crate::errors::{Error, Result};

/// Expand a template by substituting `$slot.X` and `$for_each` constructs.
///
/// # Scalar substitution
///
/// A string equal to `"$slot.name"` is replaced by `slots["name"]` (preserving
/// type — scalar becomes scalar, array becomes array, object becomes object).
/// Nested paths (`$slot.a.b`) are supported.
///
/// # Array expansion (`$for_each`)
///
/// An object with exactly three keys `{"$for_each": "$slot.items", "as": "c", "template": {...}}`
/// expands into an array: each entry of `slots["items"]` is bound to `$c` and
/// the inner template is expanded once per entry.
///
/// # Errors
///
/// Returns [`Error::TemplateSlotMissing`] if any referenced slot path is absent.
pub fn expand_template(template: &Value, slots: &Value) -> Result<Value> {
    expand_with(template, slots, &Map::new())
}

fn expand_with(template: &Value, slots: &Value, locals: &Map<String, Value>) -> Result<Value> {
    match template {
        Value::String(s) => expand_string(s, slots, locals),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let expanded = expand_with(item, slots, locals)?;
                out.push(expanded);
            }
            Ok(Value::Array(out))
        }
        Value::Object(obj) => {
            if let Some(expanded) = try_expand_for_each(obj, slots, locals)? {
                return Ok(expanded);
            }
            let mut out = Map::new();
            for (k, v) in obj {
                out.insert(k.clone(), expand_with(v, slots, locals)?);
            }
            Ok(Value::Object(out))
        }
        other => Ok(other.clone()),
    }
}

fn try_expand_for_each(
    obj: &Map<String, Value>,
    slots: &Value,
    locals: &Map<String, Value>,
) -> Result<Option<Value>> {
    let Some(src_ref) = obj.get("$for_each") else {
        return Ok(None);
    };
    let Some(as_name) = obj.get("as").and_then(|v| v.as_str()) else {
        return Err(Error::SchemaInvalid(
            "$for_each requires a string \"as\" field".to_string(),
        ));
    };
    let Some(inner) = obj.get("template") else {
        return Err(Error::SchemaInvalid(
            "$for_each requires a \"template\" field".to_string(),
        ));
    };
    let Some(src_path) = src_ref.as_str() else {
        return Err(Error::SchemaInvalid(
            "$for_each source must be a \"$slot.path\" string".to_string(),
        ));
    };
    let source = resolve_placeholder(src_path, slots, locals)?;
    let array = source.as_array().ok_or_else(|| {
        Error::SchemaInvalid(format!(
            "$for_each source {src_path} must resolve to an array"
        ))
    })?;

    let mut result = Vec::with_capacity(array.len());
    for item in array {
        let mut new_locals = locals.clone();
        new_locals.insert(as_name.to_string(), item.clone());
        result.push(expand_with(inner, slots, &new_locals)?);
    }
    Ok(Some(Value::Array(result)))
}

fn expand_string(s: &str, slots: &Value, locals: &Map<String, Value>) -> Result<Value> {
    if s.starts_with('$') && !s.contains(char::is_whitespace) {
        return resolve_placeholder(s, slots, locals);
    }
    Ok(Value::String(s.to_string()))
}

fn resolve_placeholder(
    placeholder: &str,
    slots: &Value,
    locals: &Map<String, Value>,
) -> Result<Value> {
    let path = placeholder
        .strip_prefix('$')
        .ok_or_else(|| Error::SchemaInvalid(format!("expected $ prefix: {placeholder}")))?;
    let mut segments = path.split('.');
    let Some(head) = segments.next() else {
        return Err(Error::SchemaInvalid(format!(
            "empty placeholder: {placeholder}"
        )));
    };
    let mut current: &Value = if head == "slot" {
        slots
    } else if let Some(local) = locals.get(head) {
        local
    } else {
        return Err(Error::TemplateSlotMissing {
            slot: head.to_string(),
        });
    };

    for seg in segments {
        current = current.get(seg).ok_or_else(|| Error::TemplateSlotMissing {
            slot: format!("{head}.{seg}"),
        })?;
    }
    Ok(current.clone())
}
