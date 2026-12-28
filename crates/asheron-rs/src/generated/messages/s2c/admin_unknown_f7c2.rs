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

// Purpose unknown, so the name is made up. In captures, always the first message from a new server, and only around weekly maintenance
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Admin_UnknownF7C2")]
pub struct AdminUnknownF7C2 {
    #[serde(rename = "Unknown")]
    pub unknown: u32,
}

impl crate::readers::ACDataType for AdminUnknownF7C2 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "read", r#type = "AdminUnknownF7C2").entered();

        #[cfg(feature = "tracing")]
        let _field_span_unknown = {
            let pos = reader.stream_position().unwrap_or(0);
            tracing::span!(tracing::Level::TRACE, "field", name = "Unknown", position = pos).entered()
        };
        let unknown = read_u32(reader)?;
        #[cfg(feature = "tracing")]
        drop(_field_span_unknown);

        Ok(Self {
            unknown,
        })
    }
}

impl crate::writers::ACWritable for AdminUnknownF7C2 {
    fn write(&self, writer: &mut dyn ACWriter) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(feature = "tracing")]
        let _span = tracing::span!(tracing::Level::DEBUG, "write", r#type = "AdminUnknownF7C2").entered();

        write_u32(writer, self.unknown)?;
        Ok(())
    }
}

