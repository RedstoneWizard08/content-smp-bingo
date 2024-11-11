use super::{
    data::send_all_data,
    errors::{
        CHANGE_NAME_EXISTING_ERROR, CHANGE_NAME_LOGGED_OUT_ERROR, GET_CARDS_LOGGED_OUT_ERROR,
        LOGIN_ALREADY_LOGGED_IN_ERROR, TOGGLE_LOGGED_OUT_ERROR, TOGGLE_OUT_OF_RANGE_ERROR,
    },
    messages::{ParsedMessage, SentMessage},
};
use crate::{
    board::{BingoBoard, BINGO_SIZE},
    cards::AVAIL_CARDS,
    state::AppState,
    util::Stringify,
};
use anyhow::Result;
use axum::extract::ws::{Message, WebSocket};
use futures::{stream::SplitSink, SinkExt};
use parking_lot::RwLock;
use std::{net::SocketAddr, ops::ControlFlow, sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

pub async fn handle_message(
    msg: Message,
    who: SocketAddr,
    tx: &Arc<Mutex<SplitSink<WebSocket, Message>>>,
    state: &Arc<RwLock<AppState>>,
    user: &Arc<Mutex<Option<String>>>,
) -> Result<ControlFlow<(), ()>, String> {
    handle_message_inner(msg, who, tx, state, user)
        .await
        .stringify()
}

async fn handle_message_inner(
    msg: Message,
    _who: SocketAddr,
    tx: &Arc<Mutex<SplitSink<WebSocket, Message>>>,
    state: &Arc<RwLock<AppState>>,
    user: &Arc<Mutex<Option<String>>>,
) -> Result<ControlFlow<(), ()>> {
    match msg {
        Message::Text(txt) => match serde_json::from_str::<ParsedMessage>(&txt) {
            Ok(it) => {
                let mut tx_lock = tx.lock().await;
                let mut state_lock = state.write();
                let mut user_lock = user.lock().await;

                match it {
                    ParsedMessage::GetCards => {
                        if user_lock.is_none() {
                            tx_lock
                                .send(SentMessage::Error(GET_CARDS_LOGGED_OUT_ERROR.into()).msg()?)
                                .await?;
                        } else {
                            let user = user_lock.clone().unwrap();

                            // We want to clone these so we re-insert them at the end if they're missing.

                            let uuid = state_lock
                                .users
                                .get(&user)
                                .cloned()
                                .unwrap_or(Uuid::new_v4());

                            let board = state_lock
                                .boards
                                .get(&uuid)
                                .cloned()
                                .map(|v| Ok(v))
                                .unwrap_or_else(|| BingoBoard::randomized(AVAIL_CARDS.clone()))?;

                            state_lock.users.insert(user, uuid);
                            state_lock.boards.insert(uuid, board.clone());

                            tx_lock
                                .send(SentMessage::Board(board.into()).msg()?)
                                .await?;

                            send_all_data(&state_lock)?;
                            state_lock.save(None)?;
                        }
                    }

                    ParsedMessage::Toggle(id) => {
                        if user_lock.is_none() {
                            tx_lock
                                .send(SentMessage::Error(TOGGLE_LOGGED_OUT_ERROR.into()).msg()?)
                                .await?;
                        } else {
                            let user = user_lock.clone().unwrap();

                            // We want to clone these so we re-insert them at the end if they're missing.

                            let uuid = state_lock
                                .users
                                .get(&user)
                                .cloned()
                                .unwrap_or(Uuid::new_v4());

                            let mut board = state_lock
                                .boards
                                .get(&uuid)
                                .cloned()
                                .map(|v| Ok(v))
                                .unwrap_or_else(|| BingoBoard::randomized(AVAIL_CARDS.clone()))?;

                            if id < BINGO_SIZE {
                                // We don't have to check out of bounds, since they're both bounded arrays.
                                board.states[id] = !board.states[id];

                                state_lock.users.insert(user, uuid);
                                state_lock.boards.insert(uuid, board.clone());

                                tx_lock
                                    .send(SentMessage::Board(board.into()).msg()?)
                                    .await?;

                                send_all_data(&state_lock)?;
                                state_lock.save(None)?;
                            } else {
                                tx_lock
                                    .send(
                                        SentMessage::Error(TOGGLE_OUT_OF_RANGE_ERROR.into())
                                            .msg()?,
                                    )
                                    .await?;
                            }
                        }
                    }

                    ParsedMessage::ChangeUsername(new_user) => {
                        if user_lock.is_none() {
                            tx_lock
                                .send(
                                    SentMessage::Error(CHANGE_NAME_LOGGED_OUT_ERROR.into())
                                        .msg()?,
                                )
                                .await?;
                        } else {
                            if state_lock.users.contains_key(&new_user) {
                                tx_lock
                                    .send(
                                        SentMessage::Error(CHANGE_NAME_EXISTING_ERROR.into())
                                            .msg()?,
                                    )
                                    .await?;
                            } else {
                                let prev_user = user_lock.clone().unwrap();

                                let uuid = state_lock
                                    .users
                                    .remove(&prev_user)
                                    .unwrap_or(Uuid::new_v4());

                                let board = state_lock
                                    .boards
                                    .remove(&uuid)
                                    .map(|v| Ok(v))
                                    .unwrap_or_else(|| {
                                        BingoBoard::randomized(AVAIL_CARDS.clone())
                                    })?;

                                state_lock.users.insert(prev_user, uuid);
                                state_lock.boards.insert(uuid, board);

                                *user_lock = Some(new_user);

                                send_all_data(&state_lock)?;
                                state_lock.save(None)?;
                            }
                        }
                    }

                    ParsedMessage::Login(username) => {
                        if user_lock.is_some() {
                            tx_lock
                                .send(
                                    SentMessage::Error(LOGIN_ALREADY_LOGGED_IN_ERROR.into())
                                        .msg()?,
                                )
                                .await?;
                        } else {
                            if !state_lock.users.contains_key(&username) {
                                state_lock.users.insert(username.clone(), Uuid::new_v4());
                            }

                            let uuid = state_lock.users.get(&username).unwrap().clone();

                            if !state_lock.boards.contains_key(&uuid) {
                                state_lock.boards.insert(
                                    uuid.clone(),
                                    BingoBoard::randomized(AVAIL_CARDS.clone())?,
                                );
                            }

                            send_all_data(&state_lock)?;
                            state_lock.save(None)?;

                            *user_lock = Some(username.clone());

                            tx_lock
                                .send(SentMessage::Handshake(username).msg()?)
                                .await?;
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
