//! Tests that each kind of string uses its own wire format

use asheron_rs::enums::ChatType;
use asheron_rs::messages::s2c::{
    CommunicationTurbineChat, CommunicationTurbineChatType1,
    CommunicationTurbineChatType1BlobDispatchTypeVariant as Dispatch,
    CommunicationTurbineChatType1BlobDispatchTypeVariantType1 as SendToRoom,
};
use asheron_rs::types::{
    LoginRequestHeader, ObjectId, String32L, WString, WindowProperty,
    WindowPropertyType1000008DTitleSourceVariant as TitleSource,
};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

fn write(value: &impl ACWritable) -> Vec<u8> {
    let mut writer = Cursor::new(Vec::new());
    value.write(&mut writer).unwrap();
    writer.into_inner()
}

#[test]
fn string32l_has_a_u32_length() {
    let bytes = b"\x05\0\0\0\x04root";
    let value = String32L::read(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(value, String32L("root".to_string()));
    assert_eq!(write(&value), bytes);
}

#[test]
fn wstring_is_utf16() {
    let bytes = b"\x03H\0i\0\x3a\x26"; // U+263A
    let value = WString::read(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(value, WString("Hi\u{263a}".to_string()));
    assert_eq!(write(&value), bytes);
}

/// The header of a login request sent by the retail client
#[test]
fn login_password_is_a_string32l() {
    let bytes = b"\x04\x001802\0\0\
        \x21\0\0\0\x02\0\0\0\0\0\0\0\x0a\x49\x27\x6b\
        \x04\0root\0\0\0\0\0\0\
        \x05\0\0\0\x04root";
    let header = LoginRequestHeader::read(&mut Cursor::new(bytes)).unwrap();
    let LoginRequestHeader::Type2(login) = header else {
        panic!("expected a password login, got {header:?}");
    };
    assert_eq!(login.account, "root");
    assert_eq!(login.password, String32L("root".to_string()));
}

#[test]
fn window_title_is_a_wstring() {
    let bytes = b"\x8d\0\0\x10\0\0\0\0\x01\x04C\0h\0a\0t\0";
    let property = WindowProperty::read(&mut Cursor::new(bytes)).unwrap();
    let WindowProperty::Type1000008D(window) = property else {
        panic!("expected a window title, got {property:?}");
    };
    let TitleSource::Type1(title) = window.title_source else {
        panic!("expected a literal title, got {:?}", window.title_source);
    };
    assert_eq!(title.value_a, WString("Chat".to_string()));
}

/// The bytes ACE sends for the same message, except for its placeholder sizes
/// and IDs
#[test]
fn turbine_chat_is_written_with_wstrings() {
    let message = CommunicationTurbineChat::Type1(CommunicationTurbineChatType1 {
        message_size: 0,
        target_type: 1,
        target_id: 0,
        transport_type: 1,
        transport_id: 0,
        cookie: 0,
        payload_size: 0,
        blob_dispatch_type: Dispatch::Type1(SendToRoom {
            room_id: 2,
            display_name: WString("Bob".to_string()),
            text: WString("Hello".to_string()),
            extra_data_size: 12,
            speaker_id: ObjectId(0x5000_0001),
            h_result: 0,
            chat_type: ChatType::try_from(2).unwrap(),
        }),
    });

    let mut expected = Vec::new();
    // Size, type, dispatch type, target, transport, cookie, size and room
    expected.extend(
        [0u32, 1, 1, 1, 0, 1, 0, 0, 0, 2]
            .map(u32::to_le_bytes)
            .concat(),
    );
    expected.extend(b"\x03B\0o\0b\0");
    expected.extend(b"\x05H\0e\0l\0l\0o\0");
    // Extra data size, speaker, result and chat type
    expected.extend([12, 0x5000_0001, 0, 2].map(u32::to_le_bytes).concat());
    assert_eq!(write(&message), expected);
}
