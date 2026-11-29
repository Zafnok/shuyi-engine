//! What changed from one JSON value to another, as a JSON Patch (RFC
//! 6902): the session's `scene_patch` with `answer: "new"`, the changes
//! from the last scene's data an answer carried to the one now.
//!
//! [`json_patch`] compares objects key by key and arrays index by index
//! (a longer array adds at its end, a shorter one removes from it), and
//! replaces anything else that differs. [`apply`] plays a patch on a
//! value, as a client that follows the answers does.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One change of a JSON Patch (RFC 6902): what it does, at `path`, a JSON
/// Pointer (RFC 6901) into the value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum PatchOp {
    /// A key added to an object, or a value added to an array at an index.
    Add {
        /// Where.
        path: String,
        /// The value added.
        value: Value,
    },
    /// The key or the array's value at `path` removed.
    Remove {
        /// Where.
        path: String,
    },
    /// The value at `path` replaced.
    Replace {
        /// Where.
        path: String,
        /// The value now.
        value: Value,
    },
}

/// The changes that make `before` into `after`, in order; none when they
/// are equal.
pub fn json_patch(before: &Value, after: &Value) -> Vec<PatchOp> {
    let mut patch = Vec::new();
    diff(&mut patch, String::new(), before, after);
    patch
}

/// `token` escaped as RFC 6901 says: `~` as `~0`, `/` as `~1`.
pub fn escape(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

/// Adds to `ops` the changes from `before` to `after`, both at `path`.
fn diff(ops: &mut Vec<PatchOp>, path: String, before: &Value, after: &Value) {
    match (before, after) {
        _ if before == after => {}
        (Value::Object(was), Value::Object(now)) => {
            for (key, old) in was {
                let at = format!("{path}/{}", escape(key));
                match now.get(key) {
                    Some(new) => diff(ops, at, old, new),
                    None => ops.push(PatchOp::Remove { path: at }),
                }
            }
            for (key, new) in now.iter().filter(|(key, _)| !was.contains_key(*key)) {
                ops.push(PatchOp::Add {
                    path: format!("{path}/{}", escape(key)),
                    value: new.clone(),
                });
            }
        }
        (Value::Array(was), Value::Array(now)) => {
            for (i, (old, new)) in was.iter().zip(now).enumerate() {
                diff(ops, format!("{path}/{i}"), old, new);
            }
            for (i, new) in now.iter().enumerate().skip(was.len()) {
                ops.push(PatchOp::Add {
                    path: format!("{path}/{i}"),
                    value: new.clone(),
                });
            }
            // From the end, so each index is still where it was.
            for i in (now.len()..was.len()).rev() {
                ops.push(PatchOp::Remove {
                    path: format!("{path}/{i}"),
                });
            }
        }
        _ => ops.push(PatchOp::Replace {
            path,
            value: after.clone(),
        }),
    }
}

/// `patch` played on `value`, in order; or why a change can't be, and
/// `value` as the changes before it left it.
pub fn apply(value: &mut Value, patch: &[PatchOp]) -> Result<(), String> {
    patch.iter().try_for_each(|op| apply_one(value, op))
}

/// `op` played on `value`.
fn apply_one(value: &mut Value, op: &PatchOp) -> Result<(), String> {
    let (path, new) = match op {
        PatchOp::Add { path, value } | PatchOp::Replace { path, value } => (path, Some(value)),
        PatchOp::Remove { path } => (path, None),
    };
    let Some((parent, last)) = path.rsplit_once('/') else {
        return match (path.is_empty(), new) {
            (true, Some(new)) => {
                *value = new.clone();
                Ok(())
            }
            (true, None) => Err("remove: the whole value can't be removed".to_owned()),
            (false, _) => Err(format!("`{path}` is no JSON Pointer")),
        };
    };
    let key = last.replace("~1", "/").replace("~0", "~");
    let Some(parent) = value.pointer_mut(parent) else {
        return Err(format!("{path}: nothing at `{parent}`"));
    };
    let missing = || format!("{path}: nothing there");
    match (parent, op) {
        (Value::Object(map), PatchOp::Add { value, .. }) => {
            map.insert(key, value.clone());
        }
        (Value::Object(map), PatchOp::Replace { value, .. }) => {
            *map.get_mut(&key).ok_or_else(missing)? = value.clone();
        }
        (Value::Object(map), PatchOp::Remove { .. }) => {
            map.remove(&key).ok_or_else(missing)?;
        }
        (Value::Array(items), op) => {
            let len = items.len();
            let at = if key == "-" {
                len
            } else {
                key.parse::<usize>()
                    .map_err(|_| format!("{path}: `{key}` is no index"))?
            };
            match op {
                PatchOp::Add { value, .. } if at <= len => items.insert(at, value.clone()),
                PatchOp::Replace { value, .. } if at < len => items[at] = value.clone(),
                PatchOp::Remove { .. } if at < len => {
                    items.remove(at);
                }
                _ => return Err(format!("{path}: index {at} of an array of {len}")),
            }
        }
        _ => {
            return Err(format!(
                "{path}: its parent is neither an object nor an array"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
