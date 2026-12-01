use crate::board::FullBingoBoard;
use axum::extract::ws::Message;
use eyre::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ParsedMessage {
    Toggle(usize),
    GetCards,
    Reset,
    Login,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SentMessage {
    AllData(HashMap<String, FullBingoBoard>),
    Board(FullBingoBoard),
    Handshake(String),
    Error(String),
    LogInRequired,
}

impl SentMessage {
    pub fn msg(&self) -> Result<Message> {
        Ok(Message::Text(serde_json::to_string(self)?.into()))
    }
}
