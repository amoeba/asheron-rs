use crate::{
    generation::{
        context::ReaderContext,
        helpers::{ConditionKey, group_consecutive_fields_by_condition},
        write_generation::{
            expression_writers::convert_condition_expression, generate_conditional_write_call,
            generate_write_call,
        },
    },
    type_utils::get_rust_type,
    types::{Field, FieldSet, IfBranch, ProtocolType},
};

/// Generate a writer for a simple struct (no variants)
pub fn generate_struct_writer_impl(
    ctx: &ReaderContext,
    _protocol_type: &ProtocolType,
    type_name: &str,
    field_set: &FieldSet,
) -> String {
    let mut out = String::new();

    // Add ACWritable implementation with the writing logic inlined
    out.push_str(&format!("impl crate::writers::ACWritable for {} {{\n    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {{\n",
        type_name
    ));

    // Add struct-level tracing span
    out.push_str("        #[cfg(feature = \"tracing\")]\n");
    out.push_str(&format!("        let _span = tracing::span!(tracing::Level::DEBUG, \"write\", r#type = \"{}\").entered();\n\n", type_name));

    // Generate writes for each field
    for group in group_consecutive_fields_by_condition(&field_set.common_fields) {
        if let ConditionKey::IfTest(condition) = &group.condition
            && group
                .fields
                .iter()
                .any(|field| field.in_branch(IfBranch::False).is_some())
        {
            generate_if_else_writes(ctx, &mut out, condition, &group.fields, field_set);
            continue;
        }
        for field in group.fields {
            // The write_call might include its own conditional blocks for optional fields
            let write_call = generate_write_call(ctx, field, &field_set.common_fields);
            // Multi-line conditional writes don't need a semicolon
            let end = if write_call.contains('\n') { "" } else { ";" };
            out.push_str(&format!("        {}{}\n", write_call, end));
        }
    }

    out.push_str("        Ok(())\n");
    out.push_str("    }\n");
    out.push_str("}\n\n");

    out
}

/// Generate writes for an <if test="condition"> with both <true> and <false> branches
fn generate_if_else_writes(
    ctx: &ReaderContext,
    out: &mut String,
    condition: &str,
    fields: &[&Field],
    field_set: &FieldSet,
) {
    let all_fields = &field_set.common_fields;
    let condition = convert_condition_expression(condition, all_fields);
    out.push_str(&format!("        if {} {{\n", condition));
    for branch in [IfBranch::True, IfBranch::False] {
        if branch == IfBranch::False {
            out.push_str("        } else {\n");
        }
        for merged in fields {
            let Some(field) = merged.in_branch(branch.clone()) else {
                continue;
            };
            let mut write_call = generate_conditional_write_call(ctx, &field, all_fields);
            if field.field_type != merged.field_type {
                // The struct has the true branch's larger type
                let rust_type = get_rust_type(&field.field_type);
                write_call =
                    write_call.replace("*value", &format!("{}::try_from(*value)?", rust_type));
            }
            out.push_str(&format!("            {}\n", write_call));
        }
    }
    out.push_str("        }\n");
}
