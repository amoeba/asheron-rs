use serde::{Serialize, Deserialize};
use crate::readers::ACReader;
use crate::writers::ACWriter;
#[allow(unused_imports)]
use crate::readers::*;
#[allow(unused_imports)]
use crate::writers::*;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use crate::enums::*;
#[allow(unused_imports)]
use super::*;
#[cfg(feature = "tracing")]
#[allow(unused_imports)]
use tracing::{span, Level};

// Send or receive a message using Turbine Chat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType1 {
    #[serde(rename = "MessageSize")]
    pub message_size: u32,
    #[serde(rename = "TargetType")]
    pub target_type: i32,
    #[serde(rename = "TargetId")]
    pub target_id: i32,
    #[serde(rename = "TransportType")]
    pub transport_type: i32,
    #[serde(rename = "TransportId")]
    pub transport_id: i32,
    #[serde(rename = "Cookie")]
    pub cookie: i32,
    #[serde(rename = "PayloadSize")]
    pub payload_size: u32,
    pub blob_dispatch_type: CommunicationTurbineChatType1BlobDispatchTypeVariant,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType1BlobDispatchTypeVariantType1 {
    #[serde(rename = "RoomId")]
    pub room_id: u32,
    #[serde(rename = "DisplayName")]
    pub display_name: WString,
    #[serde(rename = "Text")]
    pub text: WString,
    #[serde(rename = "ExtraDataSize")]
    pub extra_data_size: u32,
    #[serde(rename = "SpeakerId")]
    pub speaker_id: ObjectId,
    #[serde(rename = "HResult")]
    pub h_result: i32,
    #[serde(rename = "ChatType")]
    pub chat_type: ChatType,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "BlobDispatchType")]
pub enum CommunicationTurbineChatType1BlobDispatchTypeVariant {
    #[serde(rename = "0x01")]
    Type1(CommunicationTurbineChatType1BlobDispatchTypeVariantType1),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType3 {
    #[serde(rename = "MessageSize")]
    pub message_size: u32,
    #[serde(rename = "TargetType")]
    pub target_type: i32,
    #[serde(rename = "TargetId")]
    pub target_id: i32,
    #[serde(rename = "TransportType")]
    pub transport_type: i32,
    #[serde(rename = "TransportId")]
    pub transport_id: i32,
    #[serde(rename = "Cookie")]
    pub cookie: i32,
    #[serde(rename = "PayloadSize")]
    pub payload_size: u32,
    pub blob_dispatch_type: CommunicationTurbineChatType3BlobDispatchTypeVariant,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType3BlobDispatchTypeVariantType2 {
    #[serde(rename = "ContextId")]
    pub context_id: u32,
    #[serde(rename = "ResponseId")]
    pub response_id: u32,
    #[serde(rename = "MethodId")]
    pub method_id: u32,
    #[serde(rename = "RoomId")]
    pub room_id: u32,
    #[serde(rename = "Text")]
    pub text: WString,
    #[serde(rename = "ExtraDataSize")]
    pub extra_data_size: u32,
    #[serde(rename = "SpeakerId")]
    pub speaker_id: ObjectId,
    #[serde(rename = "HResult")]
    pub h_result: i32,
    #[serde(rename = "ChatType")]
    pub chat_type: ChatType,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "BlobDispatchType")]
pub enum CommunicationTurbineChatType3BlobDispatchTypeVariant {
    #[serde(rename = "0x02")]
    Type2(CommunicationTurbineChatType3BlobDispatchTypeVariantType2),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType5 {
    #[serde(rename = "MessageSize")]
    pub message_size: u32,
    #[serde(rename = "TargetType")]
    pub target_type: i32,
    #[serde(rename = "TargetId")]
    pub target_id: i32,
    #[serde(rename = "TransportType")]
    pub transport_type: i32,
    #[serde(rename = "TransportId")]
    pub transport_id: i32,
    #[serde(rename = "Cookie")]
    pub cookie: i32,
    #[serde(rename = "PayloadSize")]
    pub payload_size: u32,
    pub blob_dispatch_type: CommunicationTurbineChatType5BlobDispatchTypeVariant,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType5BlobDispatchTypeVariantType1 {
    #[serde(rename = "ContextId")]
    pub context_id: u32,
    #[serde(rename = "ResponseId")]
    pub response_id: u32,
    #[serde(rename = "MethodId")]
    pub method_id: u32,
    #[serde(rename = "HResult")]
    pub h_result: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTurbineChatType5BlobDispatchTypeVariantType2 {
    #[serde(rename = "ContextId")]
    pub context_id: u32,
    #[serde(rename = "ResponseId")]
    pub response_id: u32,
    #[serde(rename = "MethodId")]
    pub method_id: u32,
    #[serde(rename = "HResult")]
    pub h_result: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "BlobDispatchType")]
pub enum CommunicationTurbineChatType5BlobDispatchTypeVariant {
    #[serde(rename = "0x01")]
    Type1(CommunicationTurbineChatType5BlobDispatchTypeVariantType1),
    #[serde(rename = "0x02")]
    Type2(CommunicationTurbineChatType5BlobDispatchTypeVariantType2),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Communication_TurbineChat")]
#[serde(tag = "Type")]
pub enum CommunicationTurbineChat {
    Type1(CommunicationTurbineChatType1),
    Type3(CommunicationTurbineChatType3),
    Type5(CommunicationTurbineChatType5),
}

impl CommunicationTurbineChatType1 {
    #[allow(clippy::too_many_arguments)]
    pub fn read(reader: &mut dyn ACReader, message_size: uint, blob_dispatch_type: uint, target_type: int, target_id: int, transport_type: int, transport_id: int, cookie: int, payload_size: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType1").entered();

        let blob_dispatch_type = CommunicationTurbineChatType1BlobDispatchTypeVariant::read(reader, blob_dispatch_type)?;

        Ok(Self {
            message_size,
            target_type,
            target_id,
            transport_type,
            transport_id,
            cookie,
            payload_size,
            blob_dispatch_type,
        })
    }
}

impl CommunicationTurbineChatType1BlobDispatchTypeVariant {
    pub fn read(reader: &mut dyn ACReader, blob_dispatch_type: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType1BlobDispatchTypeVariant").entered();

        match blob_dispatch_type {
            0x01 => {
                let room_id = read_u32(reader)?;
                let display_name = read_wstring(reader).map(WString)?;
                let text = read_wstring(reader).map(WString)?;
                let extra_data_size = read_u32(reader)?;
                let speaker_id = ObjectId::read(reader)?;
                let h_result = read_i32(reader)?;
                let chat_type = ChatType::try_from(read_u32(reader)?)?;
                Ok(Self::Type1(CommunicationTurbineChatType1BlobDispatchTypeVariantType1 {
                    room_id,
                    display_name,
                    text,
                    extra_data_size,
                    speaker_id,
                    h_result,
                    chat_type,
                }))
            },
            _ => Err(format!("Unknown {} value: {:?}", "blob_dispatch_type", blob_dispatch_type).into()),
        }
    }
}


impl CommunicationTurbineChatType3 {
    #[allow(clippy::too_many_arguments)]
    pub fn read(reader: &mut dyn ACReader, message_size: uint, blob_dispatch_type: uint, target_type: int, target_id: int, transport_type: int, transport_id: int, cookie: int, payload_size: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType3").entered();

        let blob_dispatch_type = CommunicationTurbineChatType3BlobDispatchTypeVariant::read(reader, blob_dispatch_type)?;

        Ok(Self {
            message_size,
            target_type,
            target_id,
            transport_type,
            transport_id,
            cookie,
            payload_size,
            blob_dispatch_type,
        })
    }
}

impl CommunicationTurbineChatType3BlobDispatchTypeVariant {
    pub fn read(reader: &mut dyn ACReader, blob_dispatch_type: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType3BlobDispatchTypeVariant").entered();

        match blob_dispatch_type {
            0x02 => {
                let context_id = read_u32(reader)?;
                let response_id = read_u32(reader)?;
                let method_id = read_u32(reader)?;
                let room_id = read_u32(reader)?;
                let text = read_wstring(reader).map(WString)?;
                let extra_data_size = read_u32(reader)?;
                let speaker_id = ObjectId::read(reader)?;
                let h_result = read_i32(reader)?;
                let chat_type = ChatType::try_from(read_u32(reader)?)?;
                Ok(Self::Type2(CommunicationTurbineChatType3BlobDispatchTypeVariantType2 {
                    context_id,
                    response_id,
                    method_id,
                    room_id,
                    text,
                    extra_data_size,
                    speaker_id,
                    h_result,
                    chat_type,
                }))
            },
            _ => Err(format!("Unknown {} value: {:?}", "blob_dispatch_type", blob_dispatch_type).into()),
        }
    }
}


impl CommunicationTurbineChatType5 {
    #[allow(clippy::too_many_arguments)]
    pub fn read(reader: &mut dyn ACReader, message_size: uint, blob_dispatch_type: uint, target_type: int, target_id: int, transport_type: int, transport_id: int, cookie: int, payload_size: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType5").entered();

        let blob_dispatch_type = CommunicationTurbineChatType5BlobDispatchTypeVariant::read(reader, blob_dispatch_type)?;

        Ok(Self {
            message_size,
            target_type,
            target_id,
            transport_type,
            transport_id,
            cookie,
            payload_size,
            blob_dispatch_type,
        })
    }
}

impl CommunicationTurbineChatType5BlobDispatchTypeVariant {
    pub fn read(reader: &mut dyn ACReader, blob_dispatch_type: uint) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChatType5BlobDispatchTypeVariant").entered();

        match blob_dispatch_type {
            0x01 => {
                let context_id = read_u32(reader)?;
                let response_id = read_u32(reader)?;
                let method_id = read_u32(reader)?;
                let h_result = read_i32(reader)?;
                Ok(Self::Type1(CommunicationTurbineChatType5BlobDispatchTypeVariantType1 {
                    context_id,
                    response_id,
                    method_id,
                    h_result,
                }))
            },
            0x02 => {
                let context_id = read_u32(reader)?;
                let response_id = read_u32(reader)?;
                let method_id = read_u32(reader)?;
                let h_result = read_i32(reader)?;
                Ok(Self::Type2(CommunicationTurbineChatType5BlobDispatchTypeVariantType2 {
                    context_id,
                    response_id,
                    method_id,
                    h_result,
                }))
            },
            _ => Err(format!("Unknown {} value: {:?}", "blob_dispatch_type", blob_dispatch_type).into()),
        }
    }
}


impl CommunicationTurbineChat {
    pub fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "CommunicationTurbineChat").entered();

        let message_size = read_u32(reader)?;
        let type_ = TurbineChatType::try_from(read_u32(reader)?)?;
        let blob_dispatch_type = read_u32(reader)?;
        let target_type = read_i32(reader)?;
        let target_id = read_i32(reader)?;
        let transport_type = read_i32(reader)?;
        let transport_id = read_i32(reader)?;
        let cookie = read_i32(reader)?;
        let payload_size = read_u32(reader)?;

        match type_ {
            TurbineChatType::ServerToClientMessage => {
                let variant_struct = CommunicationTurbineChatType1::read(reader, message_size, blob_dispatch_type, target_type, target_id, transport_type, transport_id, cookie, payload_size)?;
                Ok(Self::Type1(variant_struct))
            },
            TurbineChatType::ClientToServerMessage => {
                let variant_struct = CommunicationTurbineChatType3::read(reader, message_size, blob_dispatch_type, target_type, target_id, transport_type, transport_id, cookie, payload_size)?;
                Ok(Self::Type3(variant_struct))
            },
            TurbineChatType::AckClientToServerMessage => {
                let variant_struct = CommunicationTurbineChatType5::read(reader, message_size, blob_dispatch_type, target_type, target_id, transport_type, transport_id, cookie, payload_size)?;
                Ok(Self::Type5(variant_struct))
            },
        }
    }
}

impl crate::readers::ACDataType for CommunicationTurbineChat {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn std::error::Error>> {
        CommunicationTurbineChat::read(reader)
    }
}

impl CommunicationTurbineChatType1 {
    #[allow(clippy::too_many_arguments)]
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType1").entered();

        write_u32(writer, self.message_size)?;
        write_u32(writer, TurbineChatType::ServerToClientMessage as u32)?;
        // Write nested switch value
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType1BlobDispatchTypeVariant::Type1(_) => write_u32(writer, 1)?,
        }
        write_i32(writer, self.target_type)?;
        write_i32(writer, self.target_id)?;
        write_i32(writer, self.transport_type)?;
        write_i32(writer, self.transport_id)?;
        write_i32(writer, self.cookie)?;
        write_u32(writer, self.payload_size)?;
        // Write nested switch variant fields
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType1BlobDispatchTypeVariant::Type1(variant_struct) => {
                write_u32(writer, variant_struct.room_id)?;
                write_wstring(writer, &variant_struct.display_name.0)?;
                write_wstring(writer, &variant_struct.text.0)?;
                write_u32(writer, variant_struct.extra_data_size)?;
                variant_struct.speaker_id.write(writer)?;
                write_i32(writer, variant_struct.h_result)?;
                write_u32(writer, variant_struct.chat_type.clone() as u32)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType1 {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType1::write(self, writer)
    }
}

impl CommunicationTurbineChatType1BlobDispatchTypeVariant {
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType1BlobDispatchTypeVariant").entered();

        match self {
            Self::Type1(variant_struct) => {
                write_u32(writer, variant_struct.room_id)?;
                write_wstring(writer, &variant_struct.display_name.0)?;
                write_wstring(writer, &variant_struct.text.0)?;
                write_u32(writer, variant_struct.extra_data_size)?;
                variant_struct.speaker_id.write(writer)?;
                write_i32(writer, variant_struct.h_result)?;
                write_u32(writer, variant_struct.chat_type.clone() as u32)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType1BlobDispatchTypeVariant {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType1BlobDispatchTypeVariant::write(self, writer)
    }
}


impl CommunicationTurbineChatType3 {
    #[allow(clippy::too_many_arguments)]
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType3").entered();

        write_u32(writer, self.message_size)?;
        write_u32(writer, TurbineChatType::ClientToServerMessage as u32)?;
        // Write nested switch value
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType3BlobDispatchTypeVariant::Type2(_) => write_u32(writer, 2)?,
        }
        write_i32(writer, self.target_type)?;
        write_i32(writer, self.target_id)?;
        write_i32(writer, self.transport_type)?;
        write_i32(writer, self.transport_id)?;
        write_i32(writer, self.cookie)?;
        write_u32(writer, self.payload_size)?;
        // Write nested switch variant fields
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType3BlobDispatchTypeVariant::Type2(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_u32(writer, variant_struct.room_id)?;
                write_wstring(writer, &variant_struct.text.0)?;
                write_u32(writer, variant_struct.extra_data_size)?;
                variant_struct.speaker_id.write(writer)?;
                write_i32(writer, variant_struct.h_result)?;
                write_u32(writer, variant_struct.chat_type.clone() as u32)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType3 {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType3::write(self, writer)
    }
}

impl CommunicationTurbineChatType3BlobDispatchTypeVariant {
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType3BlobDispatchTypeVariant").entered();

        match self {
            Self::Type2(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_u32(writer, variant_struct.room_id)?;
                write_wstring(writer, &variant_struct.text.0)?;
                write_u32(writer, variant_struct.extra_data_size)?;
                variant_struct.speaker_id.write(writer)?;
                write_i32(writer, variant_struct.h_result)?;
                write_u32(writer, variant_struct.chat_type.clone() as u32)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType3BlobDispatchTypeVariant {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType3BlobDispatchTypeVariant::write(self, writer)
    }
}


impl CommunicationTurbineChatType5 {
    #[allow(clippy::too_many_arguments)]
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType5").entered();

        write_u32(writer, self.message_size)?;
        write_u32(writer, TurbineChatType::AckClientToServerMessage as u32)?;
        // Write nested switch value
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType5BlobDispatchTypeVariant::Type1(_) => write_u32(writer, 1)?,
            CommunicationTurbineChatType5BlobDispatchTypeVariant::Type2(_) => write_u32(writer, 2)?,
        }
        write_i32(writer, self.target_type)?;
        write_i32(writer, self.target_id)?;
        write_i32(writer, self.transport_type)?;
        write_i32(writer, self.transport_id)?;
        write_i32(writer, self.cookie)?;
        write_u32(writer, self.payload_size)?;
        // Write nested switch variant fields
        match &self.blob_dispatch_type {
            CommunicationTurbineChatType5BlobDispatchTypeVariant::Type1(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_i32(writer, variant_struct.h_result)?;
            },
            CommunicationTurbineChatType5BlobDispatchTypeVariant::Type2(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_i32(writer, variant_struct.h_result)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType5 {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType5::write(self, writer)
    }
}

impl CommunicationTurbineChatType5BlobDispatchTypeVariant {
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChatType5BlobDispatchTypeVariant").entered();

        match self {
            Self::Type1(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_i32(writer, variant_struct.h_result)?;
            },
            Self::Type2(variant_struct) => {
                write_u32(writer, variant_struct.context_id)?;
                write_u32(writer, variant_struct.response_id)?;
                write_u32(writer, variant_struct.method_id)?;
                write_i32(writer, variant_struct.h_result)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChatType5BlobDispatchTypeVariant {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChatType5BlobDispatchTypeVariant::write(self, writer)
    }
}


impl CommunicationTurbineChat {
    pub fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "CommunicationTurbineChat").entered();


        match self {
            Self::Type1(variant_struct) => {
                CommunicationTurbineChatType1::write(variant_struct, writer)?;
            },
            Self::Type3(variant_struct) => {
                CommunicationTurbineChatType3::write(variant_struct, writer)?;
            },
            Self::Type5(variant_struct) => {
                CommunicationTurbineChatType5::write(variant_struct, writer)?;
            },
        }
        Ok(())
    }
}

impl crate::writers::ACWritable for CommunicationTurbineChat {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        CommunicationTurbineChat::write(self, writer)
    }
}

