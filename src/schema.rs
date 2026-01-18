//! JSON Schema validation utilities

use jsonschema::{Draft, JSONSchema};
use serde_json::Value;

use crate::error::{AppError, AppResult};

/// Validate data against a JSON Schema
pub fn validate_against_schema(schema: &Value, data: &Value) -> AppResult<()> {
    if schema.is_null() || (schema.is_object() && schema.as_object().unwrap().is_empty()) {
        return Ok(());
    }

    let compiled = JSONSchema::options()
        .with_draft(Draft::Draft7)
        .compile(schema)
        .map_err(|e| AppError::Validation(format!("Invalid schema: {}", e)))?;

    let result = compiled.validate(data);

    if let Err(errors) = result {
        let error_messages: Vec<String> = errors
            .map(|e| format!("{} at {}", e, e.instance_path))
            .collect();

        return Err(AppError::Validation(format!(
            "Schema validation failed: {}",
            error_messages.join("; ")
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_validate_empty_schema() {
        let schema = json!({});
        let data = json!({"any": "data"});

        assert!(validate_against_schema(&schema, &data).is_ok());
    }

    #[test]
    fn test_validate_null_schema() {
        let schema = Value::Null;
        let data = json!({"any": "data"});

        assert!(validate_against_schema(&schema, &data).is_ok());
    }

    #[test]
    fn test_validate_valid_data() {
        let schema = json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" },
                "count": { "type": "integer" }
            },
            "required": ["title"]
        });

        let data = json!({
            "title": "Hello",
            "count": 42
        });

        assert!(validate_against_schema(&schema, &data).is_ok());
    }

    #[test]
    fn test_validate_missing_required() {
        let schema = json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" }
            },
            "required": ["title"]
        });

        let data = json!({
            "other": "value"
        });

        let result = validate_against_schema(&schema, &data);
        assert!(result.is_err());

        let error = result.unwrap_err().to_string();
        assert!(error.contains("title"));
    }

    #[test]
    fn test_validate_wrong_type() {
        let schema = json!({
            "type": "object",
            "properties": {
                "count": { "type": "integer" }
            }
        });

        let data = json!({
            "count": "not a number"
        });

        let result = validate_against_schema(&schema, &data);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_complex_schema() {
        let schema = json!({
            "type": "object",
            "properties": {
                "title": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 100
                },
                "tags": {
                    "type": "array",
                    "items": { "type": "string" }
                },
                "metadata": {
                    "type": "object",
                    "properties": {
                        "author": { "type": "string" }
                    }
                }
            },
            "required": ["title"]
        });

        let valid_data = json!({
            "title": "My Article",
            "tags": ["tech", "rust"],
            "metadata": {
                "author": "John"
            }
        });

        assert!(validate_against_schema(&schema, &valid_data).is_ok());

        let invalid_data = json!({
            "title": "",
            "tags": [123]
        });

        assert!(validate_against_schema(&schema, &invalid_data).is_err());
    }
}
