use std::collections::{BTreeMap, BTreeSet};

use crate::{
    type_utils::get_rust_type,
    types::{Field, FieldSet},
    util::format_hex_value,
};

use super::{context::ReaderContext, types::GeneratedFile};

// Re-export functions from read_generation submodules
pub use super::read_generation::expression_readers::{
    convert_condition_expression, convert_length_expression,
};
pub use super::read_generation::primitive_readers::generate_read_call;
pub use super::read_generation::{
    ConditionKey, FieldGroup, generate_field_group_reads, generate_subfield_value,
    group_consecutive_fields_by_condition,
};

/// Generate a module file (mod.rs) that declares and re-exports a list of modules
pub fn generate_module_file(modules: &[String], path: &str) -> GeneratedFile {
    let mut content = String::new();

    // Add pub mod declarations
    for module_name in modules {
        content.push_str(&format!("pub mod {};\n", module_name));
    }

    content.push('\n');

    // Add pub use re-exports (skip c2s_packet and s2c_packet as they're infrastructure not public API)
    for module_name in modules {
        if module_name != "c2s_packet" && module_name != "s2c_packet" {
            content.push_str(&format!("pub use {}::*;\n", module_name));
        }
    }

    GeneratedFile {
        path: path.to_string(),
        content,
    }
}

/// Get the reader function name for a given Rust type
pub fn get_reader_function_name(rust_type: &str) -> Option<&'static str> {
    match rust_type {
        "u8" => Some("read_u8"),
        "i8" => Some("read_i8"),
        "u16" => Some("read_u16"),
        "i16" => Some("read_i16"),
        "u32" => Some("read_u32"),
        "i32" => Some("read_i32"),
        "u64" => Some("read_u64"),
        "i64" => Some("read_i64"),
        "f32" => Some("read_f32"),
        "f64" => Some("read_f64"),
        _ => None,
    }
}

/// Get the writer function name for a given Rust type
pub fn get_writer_function_name(rust_type: &str) -> Option<&'static str> {
    match rust_type {
        "u8" => Some("write_u8"),
        "i8" => Some("write_i8"),
        "u16" => Some("write_u16"),
        "i16" => Some("write_i16"),
        "u32" => Some("write_u32"),
        "i32" => Some("write_i32"),
        "u64" => Some("write_u64"),
        "i64" => Some("write_i64"),
        "f32" => Some("write_f32"),
        "f64" => Some("write_f64"),
        _ => None,
    }
}

/// Find the field that the switch nested in a case is on
///
/// It's either one of the case's own fields, or one read before the outer switch.
pub fn find_nested_switch_field<'a>(
    field_set: &'a FieldSet,
    case_fields: &'a [Field],
    switch_field: &str,
) -> &'a Field {
    case_fields
        .iter()
        .chain(&field_set.common_fields)
        .find(|field| field.name == switch_field)
        .unwrap_or_else(|| panic!("No field for nested switch on {switch_field}"))
}

/// Generate the pattern that matches a case of a switch on a field of the given type
pub fn generate_case_pattern(
    ctx: &ReaderContext,
    switch_type: Option<&str>,
    case_value: i64,
) -> String {
    switch_type
        .and_then(|switch_type| {
            let key = (switch_type.to_string(), case_value);
            let variant_name = ctx.enum_value_map.get(&key)?;
            Some(format!("{switch_type}::{variant_name}"))
        })
        .unwrap_or_else(|| format_hex_value(case_value))
}

/// Generate a call that writes the value of a switch, using its field's own type
pub fn generate_switch_value_write(
    ctx: &ReaderContext,
    switch_type: &str,
    case_value: i64,
) -> String {
    let parent_type = ctx.enum_parent_map.get(switch_type);
    let rust_type = get_rust_type(parent_type.map_or(switch_type, String::as_str));
    let write_fn = get_writer_function_name(rust_type)
        .unwrap_or_else(|| panic!("Unsupported switch type: {switch_type}"));

    let key = (switch_type.to_string(), case_value);
    match ctx.enum_value_map.get(&key) {
        Some(variant_name) => {
            format!("{write_fn}(writer, {switch_type}::{variant_name} as {rust_type})?")
        }
        None => format!("{write_fn}(writer, {case_value})?"),
    }
}

/// Generate a variant name from a case value
/// Negative values become TypeNeg{abs}, positive become Type{HEX}
pub fn generate_variant_name(value: i64) -> String {
    if value < 0 {
        format!("TypeNeg{}", value.abs())
    } else {
        format!("Type{:X}", value)
    }
}

/// Generate ACDataType implementation for enum/bitflag types
pub fn generate_acdata_type_impl(
    type_name: &str,
    parent_type: &str,
    conversion: &str, // Either "from_bits_retain" or "try_from"
) -> String {
    let rust_type = get_rust_type(parent_type);

    if let Some(read_fn) = get_reader_function_name(rust_type) {
        let conversion_expr = if conversion == "try_from" {
            format!("{type_name}::try_from(value)?")
        } else {
            format!("{type_name}::{conversion}(value)")
        };

        format!(
            "impl crate::readers::ACDataType for {type_name} {{\n    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn std::error::Error>> {{\n        let value = crate::readers::{read_fn}(reader)?;\n        Ok({conversion_expr})\n    }}\n}}\n\n"
        )
    } else {
        String::new()
    }
}

/// Generate ACWritable implementation for enum/bitflag types
pub fn generate_acwritable_impl(
    type_name: &str,
    parent_type: &str,
    is_bitflags: bool, // true for bitflags, false for regular enums
) -> String {
    let rust_type = get_rust_type(parent_type);

    if let Some(write_fn) = get_writer_function_name(rust_type) {
        let value_expr = if is_bitflags {
            // Bitflags: use .bits() to get the underlying value
            "self.bits()".to_string()
        } else {
            // Regular enum: clone and cast to the parent type
            // We need clone() because enums don't implement Copy
            format!("self.clone() as {}", rust_type)
        };

        format!(
            "impl crate::writers::ACWritable for {type_name} {{\n    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {{\n        crate::writers::{write_fn}(writer, {value_expr})?;\n        Ok(())\n    }}\n}}\n\n"
        )
    } else {
        String::new()
    }
}

/// Get the values of the cases of a type's switch, in order
///
/// Each value has its own variant, even if another has the same fields. The value
/// isn't stored, so a shared variant would lose it.
pub fn get_case_values(field_set: &FieldSet) -> BTreeSet<i64> {
    let variant_values = field_set.variant_fields.iter().flat_map(BTreeMap::keys);
    let nested_values = field_set.nested_switches.iter().flat_map(BTreeMap::keys);
    variant_values.chain(nested_values).copied().collect()
}

/// Applies a <maskmap>'s xor attribute to the expression for the field it checks
pub fn xor_mask_field(xor: Option<&str>, mask_field_expr: String) -> String {
    match xor {
        Some(xor) => format!("({mask_field_expr} ^ {xor})"),
        None => mask_field_expr,
    }
}
