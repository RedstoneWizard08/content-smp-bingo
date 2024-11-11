use crate::{
    state::AppState,
    ws::{data::GLOBAL_CHANNEL, msg_handler::handle_message},
};
use axum::extract::ws::WebSocket;
use futures::{SinkExt, StreamExt};
use parking_lot::RwLock;
use std::{net::SocketAddr, sync::Arc};
use tokio::sync::Mutex;

pub async fn handle_socket(socket: WebSocket, who: SocketAddr, lock: Arc<RwLock<AppState>>) {
    let (tx, mut rx) = socket.split();
    let tx_arc = Arc::new(Mutex::new(tx));
    let tx_arc_send = tx_arc.clone();
    let user = Arc::new(Mutex::new(None));
    let local_lock = Arc::clone(&lock);

    let mut send_global_task: tokio::task::JoinHandle<()> = tokio::spawn(async move {
        while let Ok(msg) = GLOBAL_CHANNEL.1.recv() {
            if tx_arc_send.lock().await.send(msg).await.is_err() {
                return;
            }
        }
    });

    let tx_arc_recv = tx_arc.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = rx.next().await {
            match handle_message(msg, who, &tx_arc_recv, &lock, &user).await {
                Ok(it) => {
                    if it.is_break() {
                        break;
                    }
                }
                Err(err) => {
                    error!(
                        "An error occured while handling a message from {}: {}",
                        who, err
                    );
                    break;
                }
            }
        }
    });

    tokio::select! {
        _ = (&mut send_global_task) => unsafe {
            info!("Socket from {who} disconnected, aborting other tasks.");

            local_lock.force_unlock_write();
            recv_task.abort();
        },

        _ = (&mut recv_task) => unsafe {
            info!("Socket from {who} disconnected, aborting other tasks.");

            local_lock.force_unlock_write();
            send_global_task.abort();
        },
    }

    info!("Websocket context {who} destroyed");
}
