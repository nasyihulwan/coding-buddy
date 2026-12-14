//! Local web board: serves the UI and pushes lessons over a WebSocket.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use serde_json::{Value, json};
use tokio::sync::{Mutex, broadcast};

const INDEX_HTML: &str = include_str!("../web/index.html");
const HISTORY_LIMIT: usize = 100;

pub struct Board {
    pub port: u16,
    tx: broadcast::Sender<String>,
    history: Mutex<Vec<Value>>,
    clients: AtomicUsize,
    opened_once: AtomicBool,
}

impl Board {
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }

    pub fn clients(&self) -> usize {
        self.clients.load(Ordering::SeqCst)
    }

    pub async fn push_lesson(&self, lesson: Value) -> usize {
        let mut h = self.history.lock().await;
        h.push(lesson.clone());
        let n = h.len();
        if n > HISTORY_LIMIT {
            h.drain(0..n - HISTORY_LIMIT);
        }
        drop(h);
        let _ = self
            .tx
            .send(json!({"type": "lesson", "lesson": lesson}).to_string());
        n
    }

    pub async fn clear(&self) {
        self.history.lock().await.clear();
        let _ = self.tx.send(json!({"type": "clear"}).to_string());
    }

    /// Open the browser unless a tab is connected (or `force`). Returns
    /// whether a browser was launched.
    pub fn maybe_open_browser(&self, force: bool) -> bool {
        if std::env::var_os("CODING_BUDDY_NO_BROWSER").is_some() {
            return false;
        }
        if !force && self.clients() > 0 {
            return false;
        }
        // Without `force`, only auto-open once per server run so a closed
        // tab is not reopened on every lesson.
        if !force && self.opened_once.swap(true, Ordering::SeqCst) {
            return false;
        }
        self.opened_once.store(true, Ordering::SeqCst);
        match webbrowser::open(&self.url()) {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("could not open browser: {e}");
                false
            }
        }
    }
}

/// Bind the board on 127.0.0.1, trying `CODING_BUDDY_PORT` (default 7878)
/// and the next 30 ports, so several Claude sessions can each have one.
pub async fn start() -> anyhow::Result<Arc<Board>> {
    let base: u16 = std::env::var("CODING_BUDDY_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(7878);
    let mut listener = None;
    for port in base..base.saturating_add(31) {
        if let Ok(l) = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).await {
            listener = Some(l);
            break;
        }
    }
    let listener = match listener {
        Some(l) => l,
        None => tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await?,
    };
    let port = listener.local_addr()?.port();
    let (tx, _) = broadcast::channel(64);
    let board = Arc::new(Board {
        port,
        tx,
        history: Mutex::new(Vec::new()),
        clients: AtomicUsize::new(0),
        opened_once: AtomicBool::new(false),
    });

    let app = Router::new()
        .route("/", get(|| async { Html(INDEX_HTML) }))
        .route("/health", get(|| async { "ok" }))
        .route("/ws", get(ws_handler))
        .with_state(board.clone());

    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("board server stopped: {e}");
        }
    });
    tracing::info!("board listening on http://127.0.0.1:{port}/");
    Ok(board)
}

async fn ws_handler(ws: WebSocketUpgrade, State(board): State<Arc<Board>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| client(socket, board))
}

async fn client(mut socket: WebSocket, board: Arc<Board>) {
    board.clients.fetch_add(1, Ordering::SeqCst);
    let mut rx = board.tx.subscribe();
    let history = board.history.lock().await.clone();
    let hello = json!({"type": "history", "lessons": history}).to_string();
    if socket.send(Message::Text(hello.into())).await.is_ok() {
        loop {
            tokio::select! {
                msg = rx.recv() => match msg {
                    Ok(text) => {
                        if socket.send(Message::Text(text.into())).await.is_err() { break; }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                },
                incoming = socket.recv() => match incoming {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                },
            }
        }
    }
    board.clients.fetch_sub(1, Ordering::SeqCst);
}
