use crate::{
    identifiers::{IdentifierType, safe_identifier},
    type_utils::{convert_xml_type_to_rust, is_wider_integer},
    types::{Field, IfBranch},
};

/// Static configuration for fields that should be allowed to be dead code
/// Format: (type_name, variable_name)
pub const ALLOW_DEAD_CODE_VARIABLES: &[(&str, &str)] = &[
    ("ItemProfile", "amount"),
    ("PackedMotionCommand", "server_action_sequence"),
    ("PackedMotionCommand", "autonomous"),
    ("DataId", "dat_file_type"),
    ("DDDRevision", "dat_file_type"),
];

/// Check if a variable should be allowed to be dead code (unused)
pub fn should_allow_dead_code(type_name: &str, variable_name: &str) -> bool {
    ALLOW_DEAD_CODE_VARIABLES
        .iter()
        .any(|(t, v)| *t == type_name && *v == variable_name)
}

/// Get the allow directive if the variable should allow dead code
pub fn get_allow_unused_directive(type_name: &str, variable_name: &str) -> &'static str {
    if should_allow_dead_code(type_name, variable_name) {
        "        #[allow(unused_variables)]\n"
    } else {
        ""
    }
}

/// Merge fields from <if test="..."> <true> and <false> branches
///
/// This preserves branch information for code generation. The generated code will emit
/// if-else blocks that read and write different fields in each branch.
///
/// Fields stay in the order they're defined, since that's their order on the wire. A
/// field in both branches is merged into one, which has the true branch's type if
/// they differ, and the false branch's type is kept for reading and writing it.
pub fn merge_if_fields(true_fields: Vec<Field>, false_fields: Vec<Field>) -> Vec<Field> {
    let mut result = true_fields;
    // Where the next field that's only in the false branch goes
    let mut next = 0;

    for false_field in false_fields {
        if let Some(index) = result.iter().position(|f| f.name == false_field.name) {
            assert!(
                index >= next,
                "{} is in a different order in <true> and <false>",
                false_field.name
            );
            let field = &mut result[index];
            if field.field_type != false_field.field_type {
                assert!(
                    is_wider_integer(&field.field_type, &false_field.field_type),
                    "{} is {} in <true> and {} in <false>. Different types are only supported if both are integers, and the one in <true> has room for every value of the other",
                    field.name,
                    field.field_type,
                    false_field.field_type
                );
                field.if_false_branch_type = Some(false_field.field_type);
            }
            field.if_branch = Some(IfBranch::Both);
            next = index + 1;
        } else {
            result.insert(next, false_field);
            next += 1;
        }
    }

    result
}

pub fn generate_field_line(field: &Field, is_enum_variant: bool) -> String {
    let original_name = &field.name;
    let safe_id = safe_identifier(original_name, IdentifierType::Field);
    let mut rust_type = convert_xml_type_to_rust(&field.field_type);

    // Wrap in Option if the field is optional
    if field.is_optional {
        rust_type = format!("Option<{rust_type}>");
    }

    // Enum variant fields can't have pub visibility
    let visibility = if is_enum_variant { "" } else { "pub " };

    // Build serde attributes
    let mut serde_attrs = Vec::new();
    if safe_id.needs_rename {
        serde_attrs.push(format!("rename = \"{original_name}\""));
    }
    if field.is_optional {
        serde_attrs.push("skip_serializing_if = \"Option::is_none\"".to_string());
    }

    if !serde_attrs.is_empty() {
        format!(
            "    #[serde({})]\n    {}{}: {rust_type}",
            serde_attrs.join(", "),
            visibility,
            safe_id.name
        )
    } else {
        format!("    {}{}: {rust_type}", visibility, safe_id.name)
    }
}

/// Default derives for all generated types
pub const DEFAULT_DERIVES: &[&str] = &["Clone", "Debug", "PartialEq", "Serialize", "Deserialize"];

/// Default derives for all generated enums (includes TryFromPrimitive for safe conversion)
pub const DEFAULT_ENUM_DERIVES: &[&str] = &[
    "Clone",
    "Debug",
    "PartialEq",
    "Serialize",
    "Deserialize",
    "TryFromPrimitive",
];

/// Build derive macro string from default derives plus extra derives
#[allow(dead_code)]
pub fn build_derive_string(extra_derives: &[String]) -> String {
    let mut all_derives: Vec<String> = DEFAULT_DERIVES.iter().map(|s| s.to_string()).collect();
    all_derives.extend(extra_derives.iter().cloned());
    format!("#[derive({})]", all_derives.join(", "))
}

/// Context for field processing within conditional blocks
#[derive(Debug)]
pub struct FieldContext {
    pub in_switch: bool,
    pub current_case_values: Option<Vec<i64>>, // Parsed numeric case values
    pub in_if_true: bool,
    pub in_if_false: bool,
    pub in_maskmap: bool,
    pub if_true_fields: Vec<Field>,
    pub if_false_fields: Vec<Field>,
    /// The test condition from the current <if> block (e.g., "RecordCount > 0")
    pub current_if_condition: Option<String>,
    /// The field name being used for maskmap (e.g., "Flags")
    pub current_maskmap_field: Option<String>,
    /// The maskmap's xor value, if it has one (e.g., "0x78")
    pub current_maskmap_xor: Option<String>,
    /// The current mask value (e.g., "0x8")
    pub current_mask_value: Option<String>,
    /// Track when we're inside a field tag (to collect subfields)
    pub in_field: bool,
    /// The current field being built (accumulates subfields)
    pub current_field: Option<Field>,
    /// Track nesting level for switches (0 = outer, 1+ = nested)
    pub switch_nesting_level: usize,
    /// For nested switches: track the outer case value we're in
    pub current_outer_case_value: Option<i64>,
    /// For nested switches: accumulated fields before the nested switch
    pub nested_switch_common_fields: Vec<Field>,
    /// For nested switches: accumulated fields after the nested switch (trailing fields)
    pub nested_switch_trailing_fields: Vec<Field>,
    /// For nested switches: the FieldSet being built for a nested switch
    pub nested_field_set: Option<crate::types::FieldSet>,
    /// Whether we're currently collecting trailing fields for a nested switch
    pub collecting_nested_trailing_fields: bool,
}

/// Determine if a field is optional and which branch it belongs to based on context
/// Returns: (is_optional, if_branch)
pub fn determine_optional_and_branch(ctx: &FieldContext) -> (bool, Option<IfBranch>) {
    let is_optional = ctx.in_if_true || ctx.in_if_false || ctx.in_maskmap;
    let if_branch = if ctx.in_if_true {
        Some(IfBranch::True)
    } else if ctx.in_if_false {
        Some(IfBranch::False)
    } else {
        None
    };
    (is_optional, if_branch)
}

/// Build a Field with context-aware conditional fields
/// This handles the common pattern of populating optional_condition, mask_field, and mask_value
/// based on the current FieldContext state.
pub fn build_field_from_context(
    name: String,
    field_type: String,
    length_expression: Option<String>,
    param: Option<String>,
    ctx: &FieldContext,
) -> Field {
    let (is_optional, if_branch) = determine_optional_and_branch(ctx);

    Field {
        name,
        field_type,
        is_optional,
        length_expression,
        optional_condition: if is_optional {
            ctx.current_if_condition.clone()
        } else {
            None
        },
        mask_field: if ctx.in_maskmap {
            ctx.current_maskmap_field.clone()
        } else {
            None
        },
        mask_value: if ctx.in_maskmap {
            ctx.current_mask_value.clone()
        } else {
            None
        },
        mask_xor: if ctx.in_maskmap {
            ctx.current_maskmap_xor.clone()
        } else {
            None
        },
        if_branch,
        if_false_branch_type: None,
        subfields: Vec::new(),
        nested_field_set: None,
        param,
    }
}
