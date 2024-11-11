use super::messages::SentMessage;
use crate::state::AppState;
use anyhow::Result;
use axum::extract::ws::Message;
use crossbeam_channel::{unbounded, Receiver, Sender};
use lazy_static::lazy_static;
use std::collections::HashMap;

lazy_static! {
    pub static ref GLOBAL_CHANNEL: (Sender<Message>, Receiver<Message>) = unbounded();
}

pub fn send_all_data(state: &AppState) -> Result<()> {
    let users = state
        .users
        .iter()
        .map(|(k, v)| (v.clone(), k.clone()))
        .collect::<HashMap<_, _>>();

    GLOBAL_CHANNEL.0.send(
        SentMessage::AllData(
            state
                .boards
                .iter()
                .filter_map(|(k, v)| Some((users.get(k)?.clone(), v.clone().into())))
                .collect(),
        )
        .msg()?,
    )?;

    Ok(())
}
