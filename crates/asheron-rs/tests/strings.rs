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
fn string32l_packs_lengths_from_128_into_two_bytes() {
    for (length, prefix) in [
        (127, &b"\x80\0\0\0\x7f"[..]),
        (128, b"\x82\0\0\0\x80\x80"),
        (255, b"\x01\x01\0\0\x80\xff"),
        (256, b"\x02\x01\0\0\x81\0"),
    ] {
        let bytes = [prefix, &vec![b'a'; length]].concat();
        let value = String32L::read(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(value, String32L("a".repeat(length)));
        assert_eq!(write(&value), bytes);
    }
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

/// Retail logins have this layout, with a longer ticket
#[test]
fn login_ticket_is_a_string32l() {
    let ticket = "t".repeat(200);
    let mut bytes = b"\x04\x001802\0\0\
        \xe6\0\0\0\x02\0\0\x40\0\0\0\0\x0a\x49\x27\x6b\
        \x04\0root\0\0\0\0\0\0\
        \xca\0\0\0\x80\xc8"
        .to_vec();
    bytes.extend(ticket.as_bytes());
    let header = LoginRequestHeader::read(&mut Cursor::new(&bytes)).unwrap();
    assert_eq!(write(&header), bytes);
    let LoginRequestHeader::Type40000002(login) = header else {
        panic!("expected a ticket login, got {header:?}");
    };
    assert_eq!(login.account, "root");
    assert_eq!(login.gls_ticket, String32L(ticket));
}

#[test]
fn window_title_is_a_wstring() {
    // Key, unknown, title source and title, then the two fields after it
    let bytes = b"\x8d\0\0\x10\0\0\0\0\x01\x04C\0h\0a\0t\0\x02\0\0\0\x03\0";
    let property = WindowProperty::read(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(write(&property), bytes);

    let WindowProperty::Type1000008D(window) = property else {
        panic!("expected a window title, got {property:?}");
    };
    assert_eq!((window.unknown_1b, window.unknown_1c), (2, 3));
    let TitleSource::Type1(title) = window.title_source else {
        panic!("expected a literal title, got {:?}", window.title_source);
    };
    assert_eq!(title.value_a, WString("Chat".to_string()));
}

/// The bytes ACE sends for the same message, except for its placeholder sizes
/// and IDs
#[test]
fn turbine_chat_uses_wstrings() {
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
    let read = CommunicationTurbineChat::read(&mut Cursor::new(expected)).unwrap();
    assert_eq!(read, message);
}

/// The packed length has 15 bits
#[test]
fn text_too_long_for_its_length_is_an_error() {
    let longest = "a".repeat(0x7fff);
    let too_long = "a".repeat(0x8000);
    for (longest, too_long) in [
        (
            &WString(longest.clone()) as &dyn ACWritable,
            &WString(too_long.clone()) as &dyn ACWritable,
        ),
        (&String32L(longest), &String32L(too_long)),
    ] {
        let mut writer = Cursor::new(Vec::new());
        assert!(longest.write(&mut writer).is_ok());
        assert!(too_long.write(&mut writer).is_err());
    }
}
