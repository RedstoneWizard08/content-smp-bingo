use super::{
    data::send_all_data,
    errors::TOGGLE_OUT_OF_RANGE_ERROR,
    messages::{ParsedMessage, SentMessage},
};
use crate::{
    board::{BingoBoard, BINGO_SIZE},
    cards::AVAIL_CARDS,
    state::AppState,
    util::Stringify,
};
use axum::extract::ws::{Message, WebSocket};
use eyre::Result;
use futures::{stream::SplitSink, SinkExt};
use parking_lot::RwLock;
use std::{net::SocketAddr, ops::ControlFlow, sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

pub async fn handle_message(
    msg: Message,
    who: SocketAddr,
    user: Uuid,
    tx: &Arc<Mutex<SplitSink<WebSocket, Message>>>,
    state: &Arc<RwLock<AppState>>,
) -> Result<ControlFlow<(), ()>, String> {
    handle_message_inner(msg, who, user, tx, state)
        .await
        .stringify()
}

async fn handle_message_inner(
    msg: Message,
    _who: SocketAddr,
    user: Uuid,
    tx: &Arc<Mutex<SplitSink<WebSocket, Message>>>,
    state: &Arc<RwLock<AppState>>,
) -> Result<ControlFlow<(), ()>> {
    match msg {
        Message::Text(txt) => match serde_json::from_str::<ParsedMessage>(&txt) {
            Ok(it) => {
                let mut tx_lock = tx.lock().await;
                let mut state_lock = state.write();

                match it {
                    ParsedMessage::GetCards => {
                        // We want to clone these so we re-insert them at the end if they're missing.

                        if let Some(uuid) = state_lock.users.get(&user).cloned() {
                            let board = state_lock
                                .boards
                                .get(&uuid)
                                .cloned()
                                .map(|v| Ok(v))
                                .unwrap_or_else(|| BingoBoard::randomized(AVAIL_CARDS.clone()))?;

                            state_lock.users.insert(user, uuid.clone());
                            state_lock.boards.insert(uuid, board.clone());

                            tx_lock
                                .send(SentMessage::Board(board.into()).msg()?)
                                .await?;

                            send_all_data(&state_lock)?;
                            state_lock.save()?;
                        } else {
                            tx_lock.send(SentMessage::LogInRequired.msg()?).await?;
                        }
                    }

                    ParsedMessage::Login => {
                        // We want to clone these so we re-insert them at the end if they're missing.

                        if let Some(uuid) = state_lock.users.get(&user).cloned() {
                            let name = state_lock.user_names.get(&uuid).cloned().unwrap();

                            tx_lock.send(SentMessage::Handshake(name).msg()?).await?;
                        } else {
                            tx_lock.send(SentMessage::LogInRequired.msg()?).await?;
                        }
                    }

                    ParsedMessage::Toggle(id) => {
                        // We want to clone these so we re-insert them at the end if they're missing.

                        if let Some(uuid) = state_lock.users.get(&user).cloned() {
                            let mut board = state_lock
                                .boards
                                .get(&uuid)
                                .cloned()
                                .map(|v| Ok(v))
                                .unwrap_or_else(|| BingoBoard::randomized(AVAIL_CARDS.clone()))?;

                            if id < BINGO_SIZE {
                                // We don't have to check out of bounds, since they're both bounded arrays.
                                board.states[id] = !board.states[id];

                                state_lock.users.insert(user, uuid.clone());
                                state_lock.boards.insert(uuid, board.clone());

                                tx_lock
                                    .send(SentMessage::Board(board.into()).msg()?)
                                    .await?;

                                send_all_data(&state_lock)?;
                                state_lock.save()?;
                            } else {
                                tx_lock
                                    .send(
                                        SentMessage::Error(TOGGLE_OUT_OF_RANGE_ERROR.into())
                                            .msg()?,
                                    )
                                    .await?;
                            }
                        } else {
                            tx_lock.send(SentMessage::LogInRequired.msg()?).await?;
                        }
                    }

                    ParsedMessage::Reset => {
                        if let Some(uuid) = state_lock.users.get(&user).cloned() {
                            // We want to clone these so we re-insert them at the end if they're missing.

                            let board = BingoBoard::randomized(AVAIL_CARDS.clone())?;

                            state_lock.users.insert(user, uuid.clone());
                            state_lock.boards.insert(uuid, board.clone());

                            tx_lock
                                .send(SentMessage::Board(board.into()).msg()?)
                                .await?;

                            send_all_data(&state_lock)?;
                            state_lock.save()?;
                        } else {
                            tx_lock.send(SentMessage::LogInRequired.msg()?).await?;
                        }
                    }
                }
            }

            Err(_) => println!("Got arbitrary text: {}", txt),
        },

        it => println!("Got unhandled message: {:?}", it),
    }

    Ok(ControlFlow::Continue(()))
}
