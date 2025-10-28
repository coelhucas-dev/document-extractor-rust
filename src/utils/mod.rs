pub mod mime {
    use crate::error::mime::MimeDetectionError;

    pub fn detect_mime_type(bytes: &[u8]) -> Result<&'static str, MimeDetectionError> {
        infer::get(bytes)
            .map(|info| info.mime_type())
            .ok_or(MimeDetectionError)
    }
}


mod schema_transformer {
    use serde_json::{json, Map, Value};

    /// Public function: Transforms a schemars-generated Value into a
    /// Gemini-compatible "response_schema" Value.
    pub fn transform_for_gemini(mut schema: Value) -> Value {
        // 1. Get the definitions for inlining.
        // We clone them so we can modify the main schema object.
        let definitions = schema.get("definitions").cloned();
        let definitions_map = match definitions {
            Some(Value::Object(map)) => map,
            _ => Map::new(), // No definitions, just proceed.
        };

        // 2. Start the recursive transformation on the main schema.
        visit_and_transform(&mut schema, &definitions_map);

        // 3. Clean up top-level keys that Gemini rejects.
        if let Some(obj) = schema.as_object_mut() {
            obj.remove("definitions");
            obj.remove("$schema");
        }

        schema
    }

    /// The recursive "workhorse" function that walks the schema tree.
    fn visit_and_transform(node: &mut Value, definitions: &Map<String, Value>) {
        if !node.is_object() {
            // Not an object, nothing to do.
            return;
        }

        // --- 1. Inline $ref ---
        // We must do this first, as the $ref object itself needs transforming.
        if let Some(ref_path) = node.get("$ref").and_then(|v| v.as_str()) {
            if ref_path.starts_with("#/definitions/") {
                let key = &ref_path[14..];
                if let Some(definition) = definitions.get(key) {
                    // Replace this $ref node with a clone of the definition
                    *node = definition.clone();
                    // *CRITICAL*: We must now run the *entire* transform
                    // on this new node, as it might have its own
                    // $refs, nullables, etc.
                    visit_and_transform(node, definitions);
                    return; // This node has been replaced, we're done.
                }
            }
        }

        // --- If not a $ref, we continue transforming this node's keys ---
        let obj = node.as_object_mut().unwrap();

        // --- 2. Remove 'additionalProperties' ---
        obj.remove("additionalProperties");

        // --- 3. Fix `anyOf` for Option<Struct> ---
        if let Some(any_of) = obj.get("anyOf") {
            if let Some(arr) = any_of.as_array() {
                // Check for the "Option" pattern: [ {type}, {"type": "null"} ]
                if arr.len() == 2 && arr[1].get("type").and_then(|t| t.as_str()) == Some("null") {
                    let mut new_node = arr[0].clone(); // Get the "real" type
                    new_node.as_object_mut().unwrap().insert("nullable".to_string(), json!(true));
                    *node = new_node; // Replace the `anyOf` object with the new nullable object

                    // Recurse on the new node, as it might have nested $refs
                    visit_and_transform(node, definitions);
                    return; // This node has been replaced, we're done.
                }
            }
        }

        // --- 4. Fix `type: ["...", "null"]` for Option<Primitive> ---
        if let Some(type_val) = obj.get_mut("type") {
            if let Some(arr) = type_val.as_array() {
                if arr.len() == 2 && arr[1] == "null" {
                    // Set type to the first (non-null) value
                    *type_val = arr[0].clone();
                    obj.insert("nullable".to_string(), json!(true));
                }
            }
        }

        // --- 5. Recurse into children ---
        // (We already handled $ref, so we're safe to recurse)
        for (_, value) in obj.iter_mut() {
            if value.is_object() {
                // Recurse on a child object
                visit_and_transform(value, definitions);
            } else if value.is_array() {
                // Recurse on all items in a child array
                for item in value.as_array_mut().unwrap() {
                    visit_and_transform(item, definitions);
                }
            }
        }
    }
}
pub mod json_schema {
    use crate::utils::schema_transformer;
    use schemars::generate::SchemaSettings;
    use schemars::JsonSchema;
    use serde_json::Value;

    pub fn get_json_schema<T: JsonSchema>() -> serde_json::Result<Value> {
        let settings = SchemaSettings::draft07();

        let mut generator = settings.into_generator();

        let schema = generator.root_schema_for::<T>();
        let original_schema_value = serde_json::to_value(&schema)?;

        let gemini_schema_value = schema_transformer::transform_for_gemini(original_schema_value);

        Ok(gemini_schema_value)
    }
}