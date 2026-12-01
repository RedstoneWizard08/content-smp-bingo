use super::messages::SentMessage;
use crate::state::AppState;
use axum::extract::ws::Message;
use crossbeam_channel::{unbounded, Receiver, Sender};
use eyre::Result;
use lazy_static::lazy_static;

lazy_static! {
    pub static ref GLOBAL_CHANNEL: (Sender<Message>, Receiver<Message>) = unbounded();
}

pub fn send_all_data(state: &AppState) -> Result<()> {
    GLOBAL_CHANNEL.0.send(
        SentMessage::AllData(
            state
                .user_names
                .iter()
                .filter_map(|(k, v)| Some((v.clone(), state.boards.get(k)?.clone().into())))
                .collect(),
        )
        .msg()?,
    )?;

    Ok(())
}
