//! Coding Buddy MCP server: stdio MCP tools for Claude Code plus a local web
//! board (transcript, browser text-to-speech, animated visuals).

mod board;
mod lesson;

use std::sync::Arc;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::stdio,
};
use serde_json::json;

use board::Board;
use lesson::{OpenBoardRequest, ShowLessonRequest};

#[derive(Clone)]
struct Buddy {
    board: Arc<Board>,
    tool_router: ToolRouter<Self>,
}

#[tool_router(router = tool_router)]
impl Buddy {
    fn new(board: Arc<Board>) -> Self {
        Self {
            board,
            tool_router: Self::tool_router(),
        }
    }

    /// Open the Coding Buddy board (local web page) in the learner's browser
    /// and return its URL. Call once at the start of a tutoring session.
    #[tool(name = "open_board")]
    async fn open_board(&self, Parameters(req): Parameters<OpenBoardRequest>) -> String {
        let opened = self.board.maybe_open_browser(req.force_open);
        json!({
            "url": self.board.url(),
            "browser_opened": opened,
            "tabs_connected": self.board.clients(),
            "hint": "If no tab is connected, ask the learner to open the url and click 'Aktifkan suara' once so text-to-speech may play."
        })
        .to_string()
    }

    /// Show one lesson step on the board: Markdown transcript (read aloud by
    /// browser TTS) plus optional animated visuals (rust_memory, plot,
    /// physics, code). Keep each step short; send several steps rather than
    /// one wall of text. Also give the learner a brief summary in the
    /// terminal reply.
    #[tool(name = "show_lesson")]
    async fn show_lesson(&self, Parameters(req): Parameters<ShowLessonRequest>) -> Result<String, String> {
        let visuals = req.visuals.len();
        let value = serde_json::to_value(&req).map_err(|e| e.to_string())?;
        let n = self.board.push_lesson(value).await;
        let opened = self.board.maybe_open_browser(false);
        Ok(json!({
            "shown": true,
            "step": n,
            "visuals": visuals,
            "url": self.board.url(),
            "tabs_connected": self.board.clients(),
            "browser_opened": opened,
        })
        .to_string())
    }

    /// Clear the board's transcript history (start a new topic).
    #[tool(name = "clear_board")]
    async fn clear_board(&self) -> String {
        self.board.clear().await;
        json!({"cleared": true}).to_string()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Buddy {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("coding-buddy", env!("CARGO_PKG_VERSION"))
                    .with_title("Coding Buddy"),
            )
            .with_instructions(format!(
                "Coding Buddy board for tutoring Rust, math and physics. The board runs at {}. \
                 Use show_lesson to put each explanation step on the board with visuals; \
                 the learner hears it via browser text-to-speech.",
                self.board.url()
            ))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout belongs to the MCP protocol: log to stderr only.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("CODING_BUDDY_LOG")
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    if std::env::args().any(|a| a == "--version") {
        println!("coding-buddy-server {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let board = board::start().await?;
    let service = Buddy::new(board).serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
