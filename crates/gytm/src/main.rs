mod app;
mod config;
mod event;
mod helper;
mod notification;
mod state;
mod theme;
mod view;
mod worker;

use crate::app::{ApiLoadingKind, App};
use crate::config::Config;
use crate::state::{ClientState, Persist, PlayerState, QueueState};
use crate::worker::spawn_api_worker;
use crossterm::event::{Event, EventStream};
use futures_util::StreamExt;
use gytm_core::api::{ApiRequest, ApiResponse, YtmClient, YtmService};
use gytm_core::error::{YResult, log_to_file};
use gytm_core::player::{MpvClient, MpvCommand, MpvEvent};
use ratatui::DefaultTerminal;
use std::{env, time::Duration};
use tokio::{
    sync::mpsc::{self},
    time::MissedTickBehavior,
};

#[cfg(feature = "dhat")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[tokio::main]
async fn main() -> YResult<()> {
    // Dhat
    #[cfg(feature = "dhat")]
    let _profiler = dhat::Profiler::builder()
        .file_name("dhat-heap.json")
        .build();

    let mut mpv_client = MpvClient::default();
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "quit" {
        mpv_client.shutdown();
        QueueState::delete().ok();
        println!("Exited gytm");
        std::process::exit(0);
    }
    // Setup Player State
    let player_state = PlayerState::load()?;

    // Setup CLient State
    let client_state = ClientState::load()?;

    // Queue State
    let queue_state = QueueState::load()?;

    // Config
    let config = Config::load();

    // Setup API client
    let (tx_api_req, rx_api_req) = mpsc::unbounded_channel::<ApiRequest>();
    let (tx_api_res, rx_api_res) = mpsc::unbounded_channel::<ApiResponse>();
    let mut app = App::new(player_state, client_state, queue_state, &config, tx_api_req);

    println!("󱘖 Connecting to YouTube Music...");
    let ytm_client = match app.client_state.to_context() {
        Ok(context) => YtmClient::new(&context).await,
        Err(_) => YtmClient::default().await,
    };
    let ytm_client = match ytm_client {
        Ok(d) => d,
        Err(e) => {
            log_to_file(&e);
            std::process::exit(1);
        }
    };
    let is_logged_out = ytm_client.sapisid.is_none();

    let ytm_service = YtmService::new(ytm_client);
    spawn_api_worker(rx_api_req, tx_api_res, ytm_service);

    let (tx_mpv, rx_mpv) = mpsc::channel::<MpvEvent>(32);

    if MpvClient::is_socket_exists()
        && let Ok(stream) = mpv_client.connect().await
    {
        mpv_client.spawn_observer(stream, tx_mpv).await?;
    } else {
        QueueState::delete().ok();
        mpv_client.spawn_mpv()?;
        let stream = mpv_client.connect().await?;
        mpv_client.spawn_observer(stream, tx_mpv).await?;
        mpv_client.send_cmd(MpvCommand::SetVol(app.player_state.volume))?;
    }

    if is_logged_out {
        app.noti.notify(
            crate::notification::NotifyType::Error,
            "Running in guest mode. Library features are unavailable".to_string(),
        );
    } else {
        app.tx_api_req.send(ApiRequest::FetchLibraryData).ok();
        app.api_loading_kind = Some(ApiLoadingKind::FetchLibraryData);
    }

    let mut terminal = ratatui::init();
    let result = run(
        &mut terminal,
        &mut app,
        &mut mpv_client,
        &config,
        rx_api_res,
        rx_mpv,
    )
    .await;
    ratatui::restore();
    result
}

async fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    player: &mut MpvClient,
    config: &Config,
    mut rx_api_res: mpsc::UnboundedReceiver<ApiResponse>,
    mut rx_mpv: mpsc::Receiver<MpvEvent>,
) -> YResult<()> {
    let mut events = EventStream::new();
    let mut tick = tokio::time::interval(Duration::from_millis(50));
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    let start_time = std::time::Instant::now();
    let mut last_tick = start_time;

    while !app.is_exit {
        let elapsed = last_tick.elapsed().min(Duration::from_millis(100));
        last_tick = std::time::Instant::now();
        app.noti.tick(elapsed);

        terminal.draw(|f| {
            view::render(app, f, config, start_time);
            app.noti.render(f, f.area());
        })?;

        let animating = app.noti.has_notification() || app.api_loading_kind.is_some();

        tokio::select! {
            event = events.next() => match event {
                Some(Ok(Event::Key(key))) => {
                    event::handle_key_events(key, app, player, config);
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(e.into()),
                None => break,
            },
            Some(event) = rx_mpv.recv() => event::handle_mpv_event(app, event),
            Some(res) = rx_api_res.recv() => event::handle_api_response(app, res, player),
            _ = tick.tick(), if animating => {}
        }
    }
    Ok(())
}
