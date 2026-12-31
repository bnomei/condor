//! Reversible edits to cells, entities, and fields in one LDtk level body.
//!
//! Field patches retain the previous `__value` and `realEditorValues` so undo
//! can restore both without regenerating editor data.

use serde_json::{Value, json};

use super::ldtk::FieldView;

/// Supported semantic patches against the preserved JSON tree.
#[derive(Debug, Clone, PartialEq)]
pub enum DocumentPatch {
    /// Replace one IntGrid CSV cell value (walkability/cost authoring).
    SetIntGridCell {
        level_pointer: String,
        layer_iid: String,
        index: usize,
        old: i64,
        new: i64,
    },
    /// Move an entity in pixel and grid coordinates together.
    MoveEntity {
        level_pointer: String,
        entity_iid: String,
        old_px: (i64, i64),
        new_px: (i64, i64),
        old_grid: (i64, i64),
        new_grid: (i64, i64),
    },
    /// Set a scalar or `Array<Point>` field and its `realEditorValues`.
    SetEntityField {
        level_pointer: String,
        entity_iid: String,
        field_identifier: String,
        old_value: Value,
        new_value: Value,
        old_editor: Value,
        new_editor: Value,
    },
    /// Set or clear an Agent→Goal EntityRef field pair.
    SetAgentGoalRef {
        level_pointer: String,
        agent_iid: String,
        field_identifier: String,
        old_value: Value,
        new_value: Value,
        old_editor: Value,
        new_editor: Value,
    },
}

impl DocumentPatch {
    /// Builds the compact same-level EntityRef write pair.
    ///
    /// Returns `(__value, realEditorValues)` so Agent→Goal patches keep LDtk
    /// editor state coherent. `None` clears the link to null + empty editor.
    pub fn entity_ref_values(goal_iid: Option<&str>) -> (Value, Value) {
        match goal_iid {
            Some(iid) => (
                json!({ "entityIid": iid }),
                json!([{ "id": "V_EntityRef", "params": [iid] }]),
            ),
            None => (Value::Null, json!([])),
        }
    }

    /// Derives `realEditorValues` for a supported scalar field write.
    ///
    /// Covers Int/Float/Bool/String-like and Point (`cx`/`cy` → `V_String`
    /// `"cx,cy"`). Null yields an empty array before type checking; field
    /// nullability is checked separately when validating the patch.
    pub fn scalar_editor_values(type_name: &str, value: &Value) -> Result<Value, String> {
        if value.is_null() {
            return Ok(json!([]));
        }
        let item = match type_name {
            "Int" => {
                let n = value
                    .as_i64()
                    .ok_or_else(|| "Int field requires integer".to_string())?;
                json!({ "id": "V_Int", "params": [n] })
            }
            "Float" => {
                let n = value
                    .as_f64()
                    .ok_or_else(|| "Float field requires number".to_string())?;
                json!({ "id": "V_Float", "params": [n] })
            }
            "Bool" => {
                let b = value
                    .as_bool()
                    .ok_or_else(|| "Bool field requires boolean".to_string())?;
                json!({ "id": "V_Bool", "params": [b] })
            }
            "String" | "Text" | "Multilines" | "FilePath" => {
                let s = value
                    .as_str()
                    .ok_or_else(|| "String-like field requires string".to_string())?;
                json!({ "id": "V_String", "params": [s] })
            }
            "Point" => {
                let cx = value
                    .get("cx")
                    .and_then(|v| v.as_i64())
                    .ok_or_else(|| "Point requires cx".to_string())?;
                let cy = value
                    .get("cy")
                    .and_then(|v| v.as_i64())
                    .ok_or_else(|| "Point requires cy".to_string())?;
                json!({ "id": "V_String", "params": [format!("{cx},{cy}")] })
            }
            other => return Err(format!("unsupported editable field type: {other}")),
        };
        Ok(json!([item]))
    }

    /// Derives `realEditorValues` for an `Array<Point>` field write.
    ///
    /// Each point object must carry `cx`/`cy`; order and length must match
    /// `__value` so `validate_field_write` can reject incoherent pairs.
    pub fn point_array_editor_values(points: &[Value]) -> Result<Value, String> {
        let mut items = Vec::with_capacity(points.len());
        for point in points {
            let cx = point
                .get("cx")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| "Point array item requires cx".to_string())?;
            let cy = point
                .get("cy")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| "Point array item requires cy".to_string())?;
            items.push(json!({ "id": "V_String", "params": [format!("{cx},{cy}")] }));
        }
        Ok(Value::Array(items))
    }
}

/// Checks nullability, point array bounds, and agreement between the field's
/// `__value` and `realEditorValues` before the edit enters history.
pub fn validate_field_write(
    field: &FieldView,
    value: &Value,
    editor_values: &Value,
) -> Result<(), String> {
    if value.is_null() {
        if !field.can_be_null {
            return Err(format!("field {} is not nullable", field.identifier));
        }
        if editor_values != &json!([]) {
            return Err("null field writes require empty realEditorValues".into());
        }
        return Ok(());
    }

    if field.is_array {
        if field.type_name != "Array<Point>" {
            return Err(format!(
                "array field {} is read-only unless it is Array<Point>",
                field.identifier
            ));
        }
        let points = value
            .as_array()
            .ok_or_else(|| "Array<Point> requires an array value".to_string())?;
        if field.array_min_length.is_some_and(|min| points.len() < min)
            || field.array_max_length.is_some_and(|max| points.len() > max)
        {
            return Err(format!(
                "field {} violates array length limits",
                field.identifier
            ));
        }
        let expected = DocumentPatch::point_array_editor_values(points)?;
        if &expected != editor_values {
            return Err("Point array realEditorValues must match point order and length".into());
        }
        return Ok(());
    }

    let expected = DocumentPatch::scalar_editor_values(&field.type_name, value)?;
    if &expected != editor_values {
        return Err(format!(
            "field {} realEditorValues do not match its scalar value",
            field.identifier
        ));
    }
    Ok(())
}

/// Undo/redo stack for one dirty owning document.
#[derive(Debug, Default)]
pub struct PatchHistory {
    undo: Vec<DocumentPatch>,
    redo: Vec<DocumentPatch>,
}

impl PatchHistory {
    /// Records an applied forward patch and clears the redo branch.
    ///
    /// Call only after the patch has been applied to the owning document so
    /// history stays aligned with in-memory JSON.
    pub fn push(&mut self, patch: DocumentPatch) {
        self.undo.push(patch);
        self.redo.clear();
    }

    /// Whether `pop_undo` would return a patch.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether `pop_redo` would return a patch.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Takes the most recent forward patch so the caller can invert and apply it.
    pub fn pop_undo(&mut self) -> Option<DocumentPatch> {
        self.undo.pop()
    }

    /// Takes the most recent redo patch so the caller can re-apply it.
    pub fn pop_redo(&mut self) -> Option<DocumentPatch> {
        self.redo.pop()
    }

    /// Records the original forward patch for redo after applying its inverse.
    pub fn record_undo_result(&mut self, inverted: DocumentPatch) {
        self.redo.push(inverted);
    }

    /// After a successful redo apply, restores the forward patch onto undo.
    pub fn record_redo_result(&mut self, patch: DocumentPatch) {
        self.undo.push(patch);
    }

    /// Drops both stacks (save, discard, or full reload).
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// True when both undo and redo stacks are empty.
    pub fn is_empty(&self) -> bool {
        self.undo.is_empty() && self.redo.is_empty()
    }
}

/// Writes a patch directly into the supplied level body, not the project root.
///
/// This does not select a level via `level_pointer`, check old values, or record
/// history. Use [`super::WorldSession::apply`] for a validated session edit.
pub fn apply_patch(level_value: &mut Value, patch: &DocumentPatch) -> Result<(), String> {
    match patch {
        DocumentPatch::SetIntGridCell {
            layer_iid,
            index,
            new,
            ..
        } => {
            let csv = int_grid_csv_mut(level_value, layer_iid)?;
            if *index >= csv.len() {
                return Err(format!("intGridCsv index {index} out of range"));
            }
            csv[*index] = json!(new);
            Ok(())
        }
        DocumentPatch::MoveEntity {
            entity_iid,
            new_px,
            new_grid,
            ..
        } => {
            let entity = entity_mut(level_value, entity_iid)?;
            entity["px"] = json!([new_px.0, new_px.1]);
            entity["__grid"] = json!([new_grid.0, new_grid.1]);
            Ok(())
        }
        DocumentPatch::SetEntityField {
            entity_iid,
            field_identifier,
            new_value,
            new_editor,
            ..
        }
        | DocumentPatch::SetAgentGoalRef {
            agent_iid: entity_iid,
            field_identifier,
            new_value,
            new_editor,
            ..
        } => {
            let field = field_mut(level_value, entity_iid, field_identifier)?;
            field["__value"] = new_value.clone();
            field["realEditorValues"] = new_editor.clone();
            Ok(())
        }
    }
}

/// Returns the inverse patch for undo.
pub fn invert_patch(patch: &DocumentPatch) -> DocumentPatch {
    match patch {
        DocumentPatch::SetIntGridCell {
            level_pointer,
            layer_iid,
            index,
            old,
            new,
        } => DocumentPatch::SetIntGridCell {
            level_pointer: level_pointer.clone(),
            layer_iid: layer_iid.clone(),
            index: *index,
            old: *new,
            new: *old,
        },
        DocumentPatch::MoveEntity {
            level_pointer,
            entity_iid,
            old_px,
            new_px,
            old_grid,
            new_grid,
        } => DocumentPatch::MoveEntity {
            level_pointer: level_pointer.clone(),
            entity_iid: entity_iid.clone(),
            old_px: *new_px,
            new_px: *old_px,
            old_grid: *new_grid,
            new_grid: *old_grid,
        },
        DocumentPatch::SetEntityField {
            level_pointer,
            entity_iid,
            field_identifier,
            old_value,
            new_value,
            old_editor,
            new_editor,
        } => DocumentPatch::SetEntityField {
            level_pointer: level_pointer.clone(),
            entity_iid: entity_iid.clone(),
            field_identifier: field_identifier.clone(),
            old_value: new_value.clone(),
            new_value: old_value.clone(),
            old_editor: new_editor.clone(),
            new_editor: old_editor.clone(),
        },
        DocumentPatch::SetAgentGoalRef {
            level_pointer,
            agent_iid,
            field_identifier,
            old_value,
            new_value,
            old_editor,
            new_editor,
        } => DocumentPatch::SetAgentGoalRef {
            level_pointer: level_pointer.clone(),
            agent_iid: agent_iid.clone(),
            field_identifier: field_identifier.clone(),
            old_value: new_value.clone(),
            new_value: old_value.clone(),
            old_editor: new_editor.clone(),
            new_editor: old_editor.clone(),
        },
    }
}

fn int_grid_csv_mut<'a>(
    level_value: &'a mut Value,
    layer_iid: &str,
) -> Result<&'a mut Vec<Value>, String> {
    let layers = level_value
        .get_mut("layerInstances")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| "level missing layerInstances".to_string())?;
    for layer in layers {
        if layer.get("iid").and_then(|v| v.as_str()) == Some(layer_iid) {
            return layer
                .get_mut("intGridCsv")
                .and_then(|v| v.as_array_mut())
                .ok_or_else(|| format!("layer {layer_iid} missing intGridCsv"));
        }
    }
    Err(format!("layer {layer_iid} not found"))
}

fn entity_mut<'a>(level_value: &'a mut Value, entity_iid: &str) -> Result<&'a mut Value, String> {
    let layers = level_value
        .get_mut("layerInstances")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| "level missing layerInstances".to_string())?;
    for layer in layers {
        if layer.get("__type").and_then(|v| v.as_str()) != Some("Entities") {
            continue;
        }
        let entities = layer
            .get_mut("entityInstances")
            .and_then(|v| v.as_array_mut())
            .ok_or_else(|| "entities layer missing entityInstances".to_string())?;
        for entity in entities {
            if entity.get("iid").and_then(|v| v.as_str()) == Some(entity_iid) {
                return Ok(entity);
            }
        }
    }
    Err(format!("entity {entity_iid} not found"))
}

fn field_mut<'a>(
    level_value: &'a mut Value,
    entity_iid: &str,
    field_identifier: &str,
) -> Result<&'a mut Value, String> {
    let entity = entity_mut(level_value, entity_iid)?;
    let fields = entity
        .get_mut("fieldInstances")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| format!("entity {entity_iid} missing fieldInstances"))?;
    for field in fields {
        if field.get("__identifier").and_then(|v| v.as_str()) == Some(field_identifier) {
            return Ok(field);
        }
    }
    Err(format!(
        "entity {entity_iid} missing field {field_identifier}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(type_name: &str, nullable: bool, is_array: bool) -> FieldView {
        FieldView {
            identifier: "Field".into(),
            type_name: type_name.into(),
            def_uid: 1,
            can_be_null: nullable,
            is_array,
            array_min_length: Some(1),
            array_max_length: Some(2),
            value: None,
            real_editor_values: json!([]),
        }
    }

    #[test]
    fn scalar_and_point_array_editor_values_are_checked_coherently() {
        let int = field("Int", false, false);
        assert!(
            validate_field_write(&int, &json!(4), &json!([{"id":"V_Int","params":[4]}])).is_ok()
        );
        assert!(validate_field_write(&int, &Value::Null, &json!([])).is_err());

        let points = field("Array<Point>", true, true);
        let value = json!([{"cx": 2, "cy": 3}]);
        let editor = DocumentPatch::point_array_editor_values(value.as_array().expect("array"))
            .expect("editor values");
        assert!(validate_field_write(&points, &value, &editor).is_ok());
        assert!(validate_field_write(&points, &json!([]), &json!([])).is_err());
    }
}
