use crate::board::FullBingoBoard;
use anyhow::Result;
use axum::extract::ws::Message;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ParsedMessage {
    Login(String),
    ChangeUsername(String),
    Toggle(usize),
    GetCards,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SentMessage {
    AllData(HashMap<String, FullBingoBoard>),
    Board(FullBingoBoard),
    Handshake(String),
    Error(String),
}

impl SentMessage {
    pub fn msg(&self) -> Result<Message> {
        Ok(Message::Text(serde_json::to_string(self)?))
    }
}
