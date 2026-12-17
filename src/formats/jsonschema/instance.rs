// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;

use super::super::json::{Value, parse_value};
use super::super::util::{parse_structured, strip_bom};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceError {
    Schema(String),
    Instance(String),
}

impl fmt::Display for InstanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Schema(message) => write!(formatter, "schema: {message}"),
            Self::Instance(message) => write!(formatter, "instance: {message}"),
        }
    }
}

impl std::error::Error for InstanceError {}

pub fn validate_instance(
    schema_text: &str,
    instance_text: &str,
) -> Result<Vec<String>, InstanceError> {
    let schema_text = strip_bom(schema_text);
    let instance_text = strip_bom(instance_text);
    let schema = parse_structured(schema_text).map_err(InstanceError::Schema)?;
    let instance = parse_value(instance_text, false).map_err(InstanceError::Instance)?;
    let mut errors = Vec::new();
    validate_value(&schema, &instance, "$", &mut errors);
    Ok(errors)
}

fn validate_value(schema: &Value, value: &Value, path: &str, errors: &mut Vec<String>) {
    match schema {
        Value::Bool(true) => return,
        Value::Bool(false) => {
            errors.push(format!("{path}: value is not allowed by false schema"));
            return;
        }
        Value::Object(_) => {}
        _ => return,
    }
    if let Some(constant) = schema.get("const")
        && constant != value
    {
        errors.push(format!("{path}: expected constant {}", render(constant)));
    }
    if let Some(enumeration) = schema.get("enum").and_then(Value::as_array)
        && !enumeration.contains(value)
    {
        errors.push(format!("{path}: value is not in the allowed enum"));
    }
    if let Some(expected) = schema.get("type") {
        let types = type_names(expected);
        if !types.is_empty() && !types.iter().any(|name| matches_type(name, value)) {
            errors.push(format!("{path}: expected type {}", types.join(" or ")));
        }
    }
    if let Value::Object(entries) = value {
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !entries.iter().any(|(name, _)| name == key) {
                    errors.push(format!("{path}: missing required property '{key}'"));
                }
            }
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        if let Some(properties) = properties {
            for (key, subschema) in properties {
                if let Some((_, child)) = entries.iter().find(|(name, _)| name == key) {
                    validate_value(subschema, child, &format!("{path}.{key}"), errors);
                }
            }
        }
        if schema.get("additionalProperties") == Some(&Value::Bool(false)) {
            for (key, _) in entries {
                let known = properties
                    .is_some_and(|properties| properties.iter().any(|(name, _)| name == key));
                if !known {
                    errors.push(format!("{path}: unexpected property '{key}'"));
                }
            }
        }
    }
    if let Value::Array(items) = value
        && let Some(items_schema) = schema.get("items")
        && items_schema.as_array().is_none()
    {
        for (index, child) in items.iter().enumerate() {
            validate_value(items_schema, child, &format!("{path}[{index}]"), errors);
        }
    }
    if let Value::String(text) = value {
        let length = text.chars().count() as u64;
        if let Some(min) = schema.get("minLength").and_then(non_negative_integer)
            && length < min
        {
            errors.push(format!("{path}: shorter than minLength {min}"));
        }
        if let Some(max) = schema.get("maxLength").and_then(non_negative_integer)
            && length > max
        {
            errors.push(format!("{path}: longer than maxLength {max}"));
        }
    }
    if let Value::Number(number) = value
        && number.is_finite()
    {
        if let Some(min) = schema.get("minimum").and_then(as_number)
            && *number < min
        {
            errors.push(format!("{path}: below minimum {min}"));
        }
        if let Some(max) = schema.get("maximum").and_then(as_number)
            && *number > max
        {
            errors.push(format!("{path}: above maximum {max}"));
        }
    }
}

fn type_names(value: &Value) -> Vec<&str> {
    match value {
        Value::String(name) => vec![name.as_str()],
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

fn matches_type(name: &str, value: &Value) -> bool {
    match name {
        "object" => matches!(value, Value::Object(_)),
        "array" => matches!(value, Value::Array(_)),
        "string" => matches!(value, Value::String(_)),
        "number" => matches!(value, Value::Number(_)),
        "integer" => matches!(
            value,
            Value::Number(number) if number.is_finite() && number.fract() == 0.0
        ),
        "boolean" => matches!(value, Value::Bool(_)),
        "null" => matches!(value, Value::Null),
        _ => true,
    }
}

fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) if number.is_finite() => Some(*number),
        _ => None,
    }
}

fn non_negative_integer(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) if number.is_finite() && *number >= 0.0 && number.fract() == 0.0 => {
            Some(*number as u64)
        }
        _ => None,
    }
}

fn render(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(value) => format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(render).collect::<Vec<_>>().join(",")
        ),
        Value::Object(entries) => format!(
            "{{{}}}",
            entries
                .iter()
                .map(|(key, value)| format!(
                    "{}:{}",
                    render(&Value::String(key.clone())),
                    render(value)
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_required_and_extra_properties() {
        let schema = r#"{
            "type": "object",
            "required": ["name"],
            "additionalProperties": false,
            "properties": { "name": { "type": "string" } }
        }"#;
        let errors = validate_instance(schema, r#"{ "name": 1, "extra": true }"#).expect("valid");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("expected type string"))
        );
        assert!(
            errors
                .iter()
                .any(|error| error.contains("unexpected property 'extra'"))
        );
    }

    #[test]
    fn validates_enums_and_constants() {
        let errors = validate_instance(r#"{ "enum": ["a", "b"] }"#, r#""c""#).expect("valid");
        assert_eq!(errors, vec!["$: value is not in the allowed enum"]);
        let errors = validate_instance(r#"{ "const": 1 }"#, r#"2"#).expect("valid");
        assert_eq!(errors, vec!["$: expected constant 1"]);
    }

    #[test]
    fn accepts_matching_documents() {
        let schema = r#"{
            "type": "object",
            "required": ["name", "tags"],
            "properties": {
                "name": { "type": "string", "minLength": 1, "maxLength": 10 },
                "tags": { "type": "array", "items": { "type": "string" } },
                "count": { "type": "integer", "minimum": 0, "maximum": 5 }
            }
        }"#;
        let document = r#"{ "name": "demo", "tags": ["a", "b"], "count": 3 }"#;
        assert_eq!(
            validate_instance(schema, document).expect("valid"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn validates_nested_paths_and_bounds() {
        let schema = r#"{
            "type": "object",
            "properties": {
                "tags": { "type": "array", "items": { "type": "string", "minLength": 2 } },
                "count": { "minimum": 1, "maximum": 3 }
            }
        }"#;
        let errors = validate_instance(schema, r#"{ "tags": ["x"], "count": 5 }"#).expect("valid");
        assert!(errors.iter().any(|error| error.starts_with("$.tags[0]:")));
        assert!(errors.iter().any(|error| error.starts_with("$.count:")));
    }

    #[test]
    fn validates_additional_properties_without_properties_map() {
        let errors = validate_instance(r#"{ "additionalProperties": false }"#, r#"{ "a": 1 }"#)
            .expect("valid");
        assert_eq!(errors, vec!["$: unexpected property 'a'"]);
    }

    #[test]
    fn supports_boolean_schemas() {
        assert!(
            validate_instance("true", "{\"a\":1}")
                .expect("valid")
                .is_empty()
        );
        assert_eq!(
            validate_instance("false", "1").expect("valid"),
            vec!["$: value is not allowed by false schema"]
        );
    }

    #[test]
    fn validates_yaml_schemas() {
        let schema = "type: object\nrequired:\n  - name\nproperties:\n  name:\n    type: string\n";
        assert!(
            validate_instance(schema, r#"{"name": "ok"}"#)
                .expect("valid")
                .is_empty()
        );
        let errors = validate_instance(schema, "{}").expect("valid");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("missing required property 'name'"))
        );
    }

    #[test]
    fn reports_parse_errors_by_side() {
        assert!(matches!(
            validate_instance("{", "{}"),
            Err(InstanceError::Schema(_))
        ));
        assert!(matches!(
            validate_instance("{}", "{"),
            Err(InstanceError::Instance(_))
        ));
    }
}
