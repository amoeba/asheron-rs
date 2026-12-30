use std::collections::BTreeMap;

use log::debug;
use quick_xml::{Reader, events::Event};

use crate::{
    field_gen::{FieldContext, merge_if_fields},
    generation::GenerateSource,
    types::{FieldSet, NestedSwitch, ProtocolCategory, ProtocolEnum, ProtocolType},
    xml::{
        tags::{
            process_align_tag::process_align_tag, process_case_tag::process_case_tag,
            process_enum_start_tag::process_enum_start_tag,
            process_enum_value_tag::process_enum_value_tag, process_field_tag::process_field_tag,
            process_subfield_tag::process_subfield_tag, process_switch_tag::process_switch_tag,
            process_table_tag::process_table_tag, process_type_tag::process_type_tag,
            process_vector_tag::process_vector_tag,
        },
        utils::{add_case, create_field_from_tag::create_field_from_tag, route_field},
    },
};

/// Result type for XML parsing with named fields
pub struct ParseResult {
    pub enums: Vec<ProtocolEnum>,
    pub common_types: Vec<ProtocolType>,
    pub game_action_types: Vec<ProtocolType>,
    pub game_event_types: Vec<ProtocolType>,
    pub c2s_types: Vec<ProtocolType>,
    pub s2c_types: Vec<ProtocolType>,
    pub packet_types: Vec<ProtocolType>,
}

/// Parse XML content and extract protocol types and enums
pub fn parse_xml_content(xml: &str, source: GenerateSource) -> ParseResult {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();

    // Collections for each XML section
    let mut enum_types: Vec<ProtocolEnum> = Vec::new();
    let mut common_types: Vec<ProtocolType> = Vec::new();
    let mut game_action_types: Vec<ProtocolType> = Vec::new();
    let mut game_event_types: Vec<ProtocolType> = Vec::new();
    let mut c2s_types: Vec<ProtocolType> = Vec::new();
    let mut s2c_types: Vec<ProtocolType> = Vec::new();
    let mut packet_types: Vec<ProtocolType> = Vec::new();

    let mut current_type: Option<ProtocolType> = None;
    let mut current_enum: Option<ProtocolEnum> = None;
    let mut current_field_set: Option<FieldSet> = None;
    let mut current_direction = ProtocolCategory::None;

    // Track <if> and <maskmap> state
    let mut _in_if = false;

    // Context for field processing
    let mut field_ctx = FieldContext {
        in_switch: false,
        current_case_values: None,
        in_if_true: false,
        in_if_false: false,
        in_maskmap: false,
        if_true_fields: Vec::new(),
        if_false_fields: Vec::new(),
        current_if_condition: None,
        current_maskmap_field: None,
        current_maskmap_xor: None,
        current_mask_value: None,
        in_field: false,
        current_field: None,
        switch_nesting_level: 0,
        current_outer_case_value: None,
        nested_switch_common_fields: Vec::new(),
        nested_switch_trailing_fields: Vec::new(),
        nested_field_set: None,
        collecting_nested_trailing_fields: false,
    };

    loop {
        let event = reader.read_event_into(&mut buf);

        match event {
            Ok(Event::Start(e)) => {
                let tag_name =
                    std::str::from_utf8(e.name().0).expect("Failed to to decode tag name");

                if tag_name == "enums" {
                    current_direction = ProtocolCategory::Enums;
                    debug!("Entered enums section");
                } else if tag_name == "types" {
                    current_direction = ProtocolCategory::Types;
                    debug!("Entered types section");
                } else if tag_name == "gameactions" {
                    current_direction = ProtocolCategory::GameActions;
                    debug!("Entered gameactions section");
                } else if tag_name == "gameevents" {
                    current_direction = ProtocolCategory::GameEvents;
                    debug!("Entered gameevents section");
                } else if tag_name == "c2s" {
                    current_direction = ProtocolCategory::C2S;
                    debug!("Entered c2s section");
                } else if tag_name == "s2c" {
                    current_direction = ProtocolCategory::S2C;
                    debug!("Entered s2c section");
                } else if tag_name == "packets" {
                    current_direction = match source {
                        GenerateSource::Protocol => ProtocolCategory::Packets,
                        GenerateSource::Network => ProtocolCategory::Network,
                    };
                    debug!("Entered packets section (source: {:?})", source);
                } else if tag_name == "type" {
                    let types_vec = match current_direction {
                        ProtocolCategory::Types => &mut common_types,
                        ProtocolCategory::GameActions => &mut game_action_types,
                        ProtocolCategory::GameEvents => &mut game_event_types,
                        ProtocolCategory::C2S => &mut c2s_types,
                        ProtocolCategory::S2C => &mut s2c_types,
                        ProtocolCategory::Packets | ProtocolCategory::Network => &mut packet_types,
                        ProtocolCategory::Enums | ProtocolCategory::None => &mut common_types,
                    };
                    process_type_tag(
                        &e,
                        false,
                        types_vec,
                        &mut current_type,
                        &mut current_field_set,
                    );
                } else if tag_name == "enum" {
                    process_enum_start_tag(&e, &mut current_enum);
                } else if tag_name == "field" {
                    // Start of a field tag with potential subfields
                    field_ctx.in_field = true;
                    field_ctx.current_field = create_field_from_tag(&e, &field_ctx);
                    debug!("Started field tag with potential subfields");
                } else if tag_name == "subfield" {
                    // Process subfield and add to current field
                    if let Some(subfield) = process_subfield_tag(&e)
                        && let Some(ref mut field) = field_ctx.current_field
                    {
                        field.subfields.push(subfield);
                        debug!("Added subfield to current field");
                    }
                } else if tag_name == "align" {
                    // Process alignment requirement - add alignment marker
                    if let Some(mut align_field) = process_align_tag(&e) {
                        // Mark as internal so it won't be added to struct definition
                        align_field.name = format!("__alignment_marker_{}", align_field.name);
                        route_field(align_field, &mut current_field_set, &mut field_ctx);
                        debug!("Added alignment field");
                    }
                } else if tag_name == "switch" {
                    if field_ctx.switch_nesting_level == 0 {
                        // Outer switch
                        field_ctx.in_switch = process_switch_tag(&e, &mut current_field_set);
                        field_ctx.switch_nesting_level = 1;
                    } else {
                        // Nested switch within a case
                        field_ctx.switch_nesting_level += 1;
                        let mut switch_name: Option<String> = None;
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"name" {
                                switch_name = Some(attr.unescape_value().unwrap().into_owned());
                            }
                        }
                        if let Some(name) = switch_name {
                            // Create a new FieldSet for this nested switch
                            let nested = FieldSet {
                                switch_field: Some(name),
                                common_fields: Vec::new(),
                                variant_fields: Some(BTreeMap::new()),
                                nested_switches: None,
                            };
                            field_ctx.nested_field_set = Some(nested);
                        }
                        debug!(
                            "Entered nested switch at level {}",
                            field_ctx.switch_nesting_level
                        );
                    }
                } else if tag_name == "case" {
                    field_ctx.current_case_values = process_case_tag(&e);
                    if let Some(case_values) = field_ctx.current_case_values.clone() {
                        add_case(&case_values, &mut current_field_set, &mut field_ctx);
                    }
                    // If this is an outer-level case that might have a nested switch, track the case value
                    // Only set current_outer_case_value when we're at the outer switch level (level 1)
                    if field_ctx.switch_nesting_level == 1
                        && let Some(ref case_vals) = field_ctx.current_case_values
                        && !case_vals.is_empty()
                    {
                        field_ctx.current_outer_case_value = Some(case_vals[0]);
                    }
                } else if tag_name == "if" {
                    _in_if = true;
                    // Parse the test attribute
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"test" {
                            field_ctx.current_if_condition =
                                Some(attr.unescape_value().unwrap().into_owned());
                        }
                    }
                    debug!(
                        "Entered <if> block with condition {:?}",
                        field_ctx.current_if_condition
                    );
                } else if tag_name == "true" {
                    field_ctx.in_if_true = true;
                    field_ctx.if_true_fields.clear();
                    debug!("Entered <true> block");
                } else if tag_name == "false" {
                    field_ctx.in_if_false = true;
                    field_ctx.if_false_fields.clear();
                    debug!("Entered <false> block");
                } else if tag_name == "maskmap" {
                    field_ctx.in_maskmap = true;
                    // Parse the name attribute (the field to check) and the xor attribute
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"name" {
                            field_ctx.current_maskmap_field =
                                Some(attr.unescape_value().unwrap().into_owned());
                        } else if attr.key.as_ref() == b"xor" {
                            field_ctx.current_maskmap_xor =
                                Some(attr.unescape_value().unwrap().into_owned());
                        }
                    }
                    debug!(
                        "Entered <maskmap> block for field {:?}",
                        field_ctx.current_maskmap_field
                    );
                } else if tag_name == "mask" {
                    // Parse the value attribute (the bitmask value)
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"value" {
                            field_ctx.current_mask_value =
                                Some(attr.unescape_value().unwrap().into_owned());
                        }
                    }
                    debug!(
                        "Entered <mask> block with value {:?}",
                        field_ctx.current_mask_value
                    );
                }
            }
            Ok(Event::Empty(e)) => {
                let tag_name =
                    std::str::from_utf8(e.name().0).expect("Failed to to decode tag name");

                if tag_name == "type" {
                    let types_vec = match current_direction {
                        ProtocolCategory::Types => &mut common_types,
                        ProtocolCategory::GameActions => &mut game_action_types,
                        ProtocolCategory::GameEvents => &mut game_event_types,
                        ProtocolCategory::C2S => &mut c2s_types,
                        ProtocolCategory::S2C => &mut s2c_types,
                        ProtocolCategory::Packets | ProtocolCategory::Network => &mut packet_types,
                        ProtocolCategory::Enums | ProtocolCategory::None => &mut common_types,
                    };
                    process_type_tag(
                        &e,
                        true,
                        types_vec,
                        &mut current_type,
                        &mut current_field_set,
                    );
                } else if tag_name == "field" {
                    process_field_tag(&e, &mut current_field_set, &mut field_ctx);
                } else if tag_name == "case" {
                    if let Some(case_values) = process_case_tag(&e) {
                        add_case(&case_values, &mut current_field_set, &mut field_ctx);
                    }
                } else if tag_name == "subfield" {
                    // Process subfield and add to current field (for Event::Empty tags)
                    if let Some(subfield) = process_subfield_tag(&e)
                        && let Some(ref mut field) = field_ctx.current_field
                    {
                        field.subfields.push(subfield);
                        debug!("Added subfield to current field (empty tag)");
                    }
                } else if tag_name == "vector" {
                    process_vector_tag(&e, &mut current_field_set, &mut field_ctx);
                } else if tag_name == "table" {
                    process_table_tag(&e, &mut current_field_set, &mut field_ctx);
                } else if tag_name == "align" {
                    // Process alignment requirement (as Empty event for self-closing tags)
                    if let Some(mut align_field) = process_align_tag(&e) {
                        // Mark as internal so it won't be added to struct definition
                        align_field.name = format!("__alignment_marker_{}", align_field.name);
                        route_field(align_field, &mut current_field_set, &mut field_ctx);
                        debug!("Added alignment field (empty tag)");
                    }
                } else if tag_name == "value" {
                    process_enum_value_tag(&e, &mut current_enum);
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"type" {
                    // Close out type
                    if let Some(mut ty) = current_type.take() {
                        ty.category = current_direction;
                        if !ty.is_primitive {
                            ty.fields = current_field_set.take();
                            // Extract hash bounds for HashMap key types
                            ty.extract_hash_bounds();
                        }
                        let types_vec = match current_direction {
                            ProtocolCategory::Types => &mut common_types,
                            ProtocolCategory::GameActions => &mut game_action_types,
                            ProtocolCategory::GameEvents => &mut game_event_types,
                            ProtocolCategory::C2S => &mut c2s_types,
                            ProtocolCategory::S2C => &mut s2c_types,
                            ProtocolCategory::Packets | ProtocolCategory::Network => {
                                &mut packet_types
                            }
                            ProtocolCategory::Enums | ProtocolCategory::None => &mut common_types,
                        };
                        types_vec.push(ty);
                        debug!("DONE with type in {} section", current_direction);
                    }
                    field_ctx.in_switch = false;
                    field_ctx.current_case_values = None;
                } else if e.name().as_ref() == b"enum" {
                    // Close out enum
                    if let Some(mut en) = current_enum.take() {
                        en.category = current_direction.as_non_none();
                        enum_types.push(en);
                    }
                } else if e.name().as_ref() == b"enums" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited enums section");
                } else if e.name().as_ref() == b"types" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited types section");
                } else if e.name().as_ref() == b"gameactions" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited gameactions section");
                } else if e.name().as_ref() == b"gameevents" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited gameevents section");
                } else if e.name().as_ref() == b"c2s" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited c2s section");
                } else if e.name().as_ref() == b"s2c" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited s2c section");
                } else if e.name().as_ref() == b"packets" {
                    current_direction = ProtocolCategory::None;
                    debug!("Exited packets section");
                } else if e.name().as_ref() == b"field" {
                    // End of field tag - finalize and add the field
                    if field_ctx.in_field {
                        if let Some(field) = field_ctx.current_field.take() {
                            debug!("Finalizing field with {} subfields", field.subfields.len());

                            route_field(field, &mut current_field_set, &mut field_ctx);
                        }
                        field_ctx.in_field = false;
                    }
                } else if e.name().as_ref() == b"switch" {
                    if field_ctx.switch_nesting_level == 1 {
                        // Closing outer switch
                        field_ctx.in_switch = false;
                        field_ctx.switch_nesting_level = 0;
                        debug!("Exited outer switch");
                    } else if field_ctx.switch_nesting_level > 1 {
                        // Closing nested switch - mark that we're now collecting trailing fields
                        field_ctx.switch_nesting_level -= 1;
                        field_ctx.collecting_nested_trailing_fields = true;
                        debug!("Exited nested switch, now collecting trailing fields");
                    }
                } else if e.name().as_ref() == b"case" {
                    // If we have a nested switch that we were collecting trailing fields for, finalize it now
                    if field_ctx.collecting_nested_trailing_fields
                        && let (Some(outer_case), Some(nested)) = (
                            field_ctx.current_outer_case_value,
                            field_ctx.nested_field_set.take(),
                        )
                    {
                        if let Some(ref mut outer_field_set) = current_field_set {
                            if outer_field_set.nested_switches.is_none() {
                                outer_field_set.nested_switches = Some(BTreeMap::new());
                            }
                            if let Some(ref mut nested_switches) = outer_field_set.nested_switches {
                                let switch_obj = NestedSwitch {
                                    switch_field: nested.switch_field.clone().unwrap_or_default(),
                                    common_fields: field_ctx.nested_switch_common_fields.clone(),
                                    trailing_fields: field_ctx
                                        .nested_switch_trailing_fields
                                        .clone(),
                                    variant_fields: nested.variant_fields.unwrap_or_default(),
                                };
                                nested_switches.insert(outer_case, switch_obj);
                                debug!(
                                    "Stored nested switch for case {} with {} trailing fields",
                                    outer_case,
                                    field_ctx.nested_switch_trailing_fields.len()
                                );
                            }
                        }
                        field_ctx.nested_switch_common_fields.clear();
                        field_ctx.nested_switch_trailing_fields.clear();
                        field_ctx.collecting_nested_trailing_fields = false;
                    }
                    field_ctx.current_case_values = None;
                } else if e.name().as_ref() == b"if" {
                    // Merge if_true and if_false fields and add to current_field_set
                    let merged_fields = merge_if_fields(
                        std::mem::take(&mut field_ctx.if_true_fields),
                        std::mem::take(&mut field_ctx.if_false_fields),
                    );

                    if let Some(field_set) = &mut current_field_set {
                        for field in merged_fields {
                            if field_ctx.in_switch {
                                if let (Some(case_vals), Some(variant_fields)) = (
                                    &field_ctx.current_case_values,
                                    &mut field_set.variant_fields,
                                ) {
                                    // Add field to all current case values
                                    for case_val in case_vals {
                                        variant_fields
                                            .entry(*case_val)
                                            .or_insert_with(Vec::new)
                                            .push(field.clone());
                                    }
                                }
                            } else {
                                field_set.common_fields.push(field);
                            }
                        }
                    }

                    _in_if = false;
                    field_ctx.current_if_condition = None;
                    debug!("Exited <if> block");
                } else if e.name().as_ref() == b"true" {
                    field_ctx.in_if_true = false;
                    debug!("Exited <true> block");
                } else if e.name().as_ref() == b"false" {
                    field_ctx.in_if_false = false;
                    debug!("Exited <false> block");
                } else if e.name().as_ref() == b"maskmap" {
                    field_ctx.in_maskmap = false;
                    field_ctx.current_maskmap_field = None;
                    field_ctx.current_maskmap_xor = None;
                    debug!("Exited <maskmap> block");
                } else if e.name().as_ref() == b"mask" {
                    field_ctx.current_mask_value = None;
                    debug!("Exited <mask> block");
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => panic!("error at position {}: {}", reader.buffer_position(), e),
            _ => {}
        }
        buf.clear();
    }

    ParseResult {
        enums: enum_types,
        common_types,
        game_action_types,
        game_event_types,
        c2s_types,
        s2c_types,
        packet_types,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generation::read_generation::generate_subfield_value, types::FieldSet};

    /// Parse the fields of a type with this XML in it
    fn parse_fields(xml: &str) -> FieldSet {
        let xml = format!(r#"<types><type name="Test">{xml}</type></types>"#);
        let mut result = parse_xml_content(&xml, GenerateSource::Protocol);
        result.common_types.remove(0).fields.unwrap()
    }

    #[test]
    fn cases_without_fields_are_kept() {
        for case in [
            r#"<case value="0" />"#,
            r#"<case value="0"></case>"#,
            r#"<case value="0"><!-- Nothing --></case>"#,
        ] {
            let fields = parse_fields(&format!(
                r#"<field type="int" name="Kind" />
                <switch name="Kind">
                    {case}
                    <case value="1"><field type="uint" name="Id" /></case>
                </switch>"#
            ));
            let lengths: Vec<_> = fields
                .variant_fields
                .unwrap()
                .iter()
                .map(|(value, fields)| (*value, fields.len()))
                .collect();
            assert_eq!(lengths, [(0, 0), (1, 1)], "{case}");
        }
    }

    /// The field has the type of <true>. The code for <false> uses `from` to read
    /// its own type, and `try_from` to write it.
    #[test]
    fn branches_only_have_types_that_convert_to_each_other() {
        /// Only compiles if the generated code would.
        fn convert<True: From<False>, False: TryFrom<True>>() {}
        let mut allowed = Vec::new();
        macro_rules! allow {
            ($($name:literal $large:ty: $($small_name:literal $small:ty),+;)+) => {
                $($(
                    convert::<$large, $small>();
                    allowed.push(($name, $small_name));
                )+)+
            };
        }
        allow! {
            "short" i16: "byte" u8, "sbyte" i8;
            "ushort" u16: "byte" u8;
            "int" i32: "byte" u8, "sbyte" i8, "short" i16, "ushort" u16;
            "uint" u32: "byte" u8, "ushort" u16;
            "long" i64: "byte" u8, "sbyte" i8, "short" i16, "ushort" u16, "int" i32, "uint" u32;
            "ulong" u64: "byte" u8, "ushort" u16, "uint" u32;
        }

        let types = [
            "byte", "sbyte", "short", "ushort", "int", "uint", "long", "ulong", "float", "double",
            "bool", "string", "ObjectId",
        ];
        for in_true in types {
            for in_false in types {
                let xml = format!(
                    r#"<field type="int" name="Kind" />
                    <if test="Kind == 1">
                        <true><field type="{in_true}" name="Amount" /></true>
                        <false><field type="{in_false}" name="Amount" /></false>
                    </if>"#
                );
                let result = std::panic::catch_unwind(|| parse_fields(&xml));
                let expected = in_true == in_false || allowed.contains(&(in_true, in_false));
                assert_eq!(result.is_ok(), expected, "{in_true}, {in_false}");
                if let Err(error) = result {
                    let error = error.downcast::<String>().unwrap();
                    for part in ["Amount", in_true, in_false] {
                        assert!(error.contains(part), "{error}");
                    }
                }
            }
        }
    }

    /// Only the field is converted, not the same letters in a number
    #[test]
    fn signed_subfields_convert_their_field_first() {
        let fields = parse_fields(
            r#"<field type="uint" name="Dead">
                <subfield type="int" name="High" value="(Dead &amp; 0xdead) &gt;&gt; 8" />
            </field>"#,
        );
        let value =
            generate_subfield_value(&fields.common_fields[0].subfields[0], &fields.common_fields);
        assert_eq!(value, "((dead as i32) & 0xdead) >> 8");
    }

    fn subfield_value(subfield_type: &str, value: &str) -> String {
        let fields = parse_fields(&format!(
            r#"<field type="ushort" name="Size">
                <subfield type="{subfield_type}" name="BodySize" value="{value}" />
            </field>
            <field type="ushort" name="Extra" />"#
        ));
        generate_subfield_value(&fields.common_fields[0].subfields[0], &fields.common_fields)
    }

    /// The field comes from the data being read, so it can be too small
    #[test]
    fn subfields_that_subtract_return_an_error_instead_of_overflowing() {
        let checked =
            r#"size.checked_sub(16).ok_or_else(|| format!("Size - 16 with a Size of {size}"))?"#;
        for value in ["Size - 16", "Size-16"] {
            assert_eq!(subfield_value("ushort", value), checked);
        }
        assert_eq!(
            subfield_value("uint", "Size - 16"),
            format!("({checked}) as u32")
        );
    }

    #[test]
    fn other_subtractions_in_subfields_are_rejected() {
        for value in [
            "Size - Extra",
            "Size - 16 - 1",
            "(Size - 16) &amp; 0xF",
            "16 - Size",
        ] {
            let result = std::panic::catch_unwind(|| subfield_value("ushort", value));
            let error = result.expect_err(value).downcast::<String>().unwrap();
            assert!(error.contains("Unsupported subfield value"), "{error}");
        }
    }
}
