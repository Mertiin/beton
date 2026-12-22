//! Auto-generated inspector fields from component JSON.

use serde_json::{Map, Number, Value};

/// Editable leaf shown in the inspector.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldKind {
    Number { path: Vec<String>, value: f64 },
    Bool { path: Vec<String>, value: bool },
    String { path: Vec<String>, value: String },
    /// Fixed-size numeric array shown as X/Y/Z rows; `index` selects the axis.
    VecNumber {
        path: Vec<String>,
        index: usize,
        value: f64,
        len: usize,
    },
}

/// Walk a JSON value into flat editable fields.
pub fn fields_from_value(root: &Value) -> Vec<FieldKind> {
    let mut out = Vec::new();
    walk(root, Vec::new(), &mut out);
    out
}

fn walk(value: &Value, path: Vec<String>, out: &mut Vec<FieldKind>) {
    match value {
        Value::Number(n) => {
            if let Some(v) = n.as_f64() {
                out.push(FieldKind::Number { path, value: v });
            }
        }
        Value::Bool(b) => out.push(FieldKind::Bool {
            path,
            value: *b,
        }),
        Value::String(s) => out.push(FieldKind::String {
            path,
            value: s.clone(),
        }),
        Value::Array(arr) if arr.iter().all(|v| v.is_number()) && (2..=3).contains(&arr.len()) => {
            let len = arr.len();
            for (i, item) in arr.iter().enumerate() {
                if let Some(v) = item.as_f64() {
                    out.push(FieldKind::VecNumber {
                        path: path.clone(),
                        index: i,
                        value: v,
                        len,
                    });
                }
            }
        }
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            for key in keys {
                let mut child = path.clone();
                child.push(key.clone());
                if let Some(v) = map.get(&key) {
                    walk(v, child, out);
                }
            }
        }
        Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let mut child = path.clone();
                child.push(i.to_string());
                walk(item, child, out);
            }
        }
        Value::Null => {}
    }
}

/// Write `new_value` at `path` inside `root`, returning the updated tree.
pub fn set_path(root: &Value, path: &[String], new_value: Value) -> Result<Value, String> {
    if path.is_empty() {
        return Ok(new_value);
    }
    let mut root = root.clone();
    set_path_mut(&mut root, path, new_value)?;
    Ok(root)
}

fn set_path_mut(node: &mut Value, path: &[String], new_value: Value) -> Result<(), String> {
    if path.is_empty() {
        *node = new_value;
        return Ok(());
    }
    let head = &path[0];
    let rest = &path[1..];
    match node {
        Value::Object(map) => {
            let entry = map
                .entry(head.clone())
                .or_insert(Value::Null);
            set_path_mut(entry, rest, new_value)
        }
        Value::Array(arr) => {
            let idx: usize = head
                .parse()
                .map_err(|_| format!("bad array index `{head}`"))?;
            while arr.len() <= idx {
                arr.push(Value::Null);
            }
            set_path_mut(&mut arr[idx], rest, new_value)
        }
        _ => {
            // Promote to object when drilling into a scalar path.
            let mut map = Map::new();
            map.insert(head.clone(), Value::Null);
            *node = Value::Object(map);
            if let Value::Object(map) = node {
                set_path_mut(map.get_mut(head).unwrap(), rest, new_value)
            } else {
                Err("failed to promote value".into())
            }
        }
    }
}

/// Set one axis of a numeric array at `path`.
pub fn set_vec_axis(root: &Value, path: &[String], index: usize, value: f64) -> Result<Value, String> {
    let mut root = root.clone();
    let mut cursor = &mut root;
    for key in path {
        match cursor {
            Value::Object(map) => {
                cursor = map
                    .entry(key.clone())
                    .or_insert(Value::Array(vec![]));
            }
            _ => return Err("vec path missing object".into()),
        }
    }
    match cursor {
        Value::Array(arr) => {
            while arr.len() <= index {
                arr.push(Value::from(0.0));
            }
            arr[index] = Value::Number(Number::from_f64(value).unwrap_or_else(|| Number::from(0)));
            Ok(root)
        }
        _ => Err("vec path is not an array".into()),
    }
}

/// Parse a typed number field buffer (digits, `.`, `-`).
pub fn parse_number_buffer(buf: &str) -> Option<f64> {
    let t = buf.trim();
    if t.is_empty() || t == "-" || t == "." || t == "-." {
        return None;
    }
    t.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fields_and_round_trip_edit() {
        let v = json!({
            "speed": 1.5,
            "enabled": true,
            "label": "hi",
            "linear": [3.0, 0.0, 0.0]
        });
        let fields = fields_from_value(&v);
        assert!(fields.iter().any(|f| matches!(f, FieldKind::Number { value, .. } if (*value - 1.5).abs() < 1e-6)));
        assert!(fields.iter().any(|f| matches!(f, FieldKind::Bool { value: true, .. })));
        assert!(fields.iter().any(|f| matches!(f, FieldKind::String { value, .. } if value == "hi")));
        assert_eq!(
            fields
                .iter()
                .filter(|f| matches!(f, FieldKind::VecNumber { .. }))
                .count(),
            3
        );

        let edited = set_path(&v, &["speed".into()], json!(2.25)).unwrap();
        assert_eq!(edited["speed"], 2.25);
        let edited = set_vec_axis(&edited, &["linear".into()], 0, 9.0).unwrap();
        assert_eq!(edited["linear"][0], 9.0);
        assert_eq!(parse_number_buffer(" -3.5 "), Some(-3.5));
        assert!(parse_number_buffer("-").is_none());
    }
}
