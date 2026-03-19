//! File: crates/protocol/src/channel_type.rs
//! Summary: Channel type enum shared across HTTP/WS and clients.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i16)]
#[serde(try_from = "i16", into = "i16")]
pub enum ChannelType {
    GuildText = 1,
    Dm = 2,
    GroupDm = 3,
    Announcement = 4,
}

impl TryFrom<i16> for ChannelType {
    type Error = &'static str;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(ChannelType::GuildText),
            2 => Ok(ChannelType::Dm),
            3 => Ok(ChannelType::GroupDm),
            4 => Ok(ChannelType::Announcement),
            _ => Err("invalid channel_type"),
        }
    }
}

impl From<ChannelType> for i16 {
    fn from(value: ChannelType) -> Self {
        value as i16
    }
}
