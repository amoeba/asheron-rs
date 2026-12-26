use log::debug;

use crate::{
    field_gen::FieldContext,
    types::{Field, FieldSet},
};

/// Route a field to the appropriate collection based on context (if/switch/common)
/// This handles if-true/if-false branches as well as switch cases and common fields
pub fn route_field(field: Field, current_field_set: &mut Option<FieldSet>, ctx: &mut FieldContext) {
    // If we're in an <if> block, collect fields separately
    if ctx.in_if_true {
        ctx.if_true_fields.push(field);
        debug!("Added field to if_true_fields");
        return;
    } else if ctx.in_if_false {
        ctx.if_false_fields.push(field);
        debug!("Added field to if_false_fields");
        return;
    }

    // Otherwise, add to the field set using the existing logic
    add_field_to_set(field, current_field_set, ctx);
}

/// Add a case to the current switch, before any fields, so it's kept if it has none
pub fn add_case(
    case_values: &[i64],
    current_field_set: &mut Option<FieldSet>,
    ctx: &mut FieldContext,
) {
    let field_set = if ctx.switch_nesting_level > 1 {
        ctx.nested_field_set.as_mut()
    } else {
        current_field_set.as_mut()
    };
    if let Some(variant_fields) = field_set.and_then(|set| set.variant_fields.as_mut()) {
        for value in case_values {
            variant_fields.entry(*value).or_default();
        }
        debug!("Added cases {case_values:?}");
    }
}

/// Add a field to a field set (internal routing for switch/common fields)
fn add_field_to_set(
    field: Field,
    current_field_set: &mut Option<FieldSet>,
    ctx: &mut FieldContext,
) {
    // The nested switch has ended, but the case it's in hasn't
    if ctx.collecting_nested_trailing_fields {
        ctx.nested_switch_trailing_fields.push(field);
        debug!("Added field to nested switch trailing fields");
        return;
    }

    // If we're in a nested switch, route fields to the nested FieldSet instead
    if ctx.switch_nesting_level > 1 {
        if let Some(ref mut nested) = ctx.nested_field_set {
            if let Some(ref case_vals) = ctx.current_case_values {
                // We're in a nested case
                if let Some(variant_fields) = &mut nested.variant_fields {
                    for case_val in case_vals {
                        variant_fields
                            .entry(*case_val)
                            .or_insert_with(Vec::new)
                            .push(field.clone());
                        debug!("Added field to nested switch case {case_val} (Empty event)");
                    }
                }
            } else {
                // Before the nested switch
                nested.common_fields.push(field.clone());
                ctx.nested_switch_common_fields.push(field);
                debug!("Added field to nested switch common fields (Empty event)");
            }
        }
        return;
    }

    // Normal field processing
    if let Some(field_set) = current_field_set {
        if ctx.in_switch {
            if let (Some(case_vals), Some(variant_fields)) =
                (&ctx.current_case_values, &mut field_set.variant_fields)
            {
                // Add the same field to all values in this case
                for case_val in case_vals {
                    variant_fields
                        .entry(*case_val)
                        .or_insert_with(Vec::new)
                        .push(field.clone());
                    debug!("Added field to variant case {case_val}");
                }
            }
        } else {
            field_set.common_fields.push(field);
            debug!("Added field to common_fields");
        }
    }
}
