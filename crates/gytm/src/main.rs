use api::{
    client::{service::YtmService, ytm_client::YtmClient},
    protocol::{ApiRequest, ApiResponse},
};
use config::Config;
use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use data::mpv::{MpvCommand, MpvEvent};
use error::{YResult, log_to_file};
use player::Player;
use ratatui::{Terminal, backend::CrosstermBackend};
use state::{
    Persist, client_state::ClientState, player_state::PlayerState, queue_state::QueueState,
};
use std::{env, io, time::Duration};
use tokio::sync::mpsc::{self};
use tui::{
    app::App,
    handler,
    ui::{self},
    worker::spawn_api_worker,
};

#[cfg(feature = "dhat")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[tokio::main]
async fn main() -> YResult<()> {
    // Dhat
    #[cfg(feature = "dhat")]
    let _profiler = dhat::Profiler::new_heap();

    let mut player = Player::default();
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "quit" {
        player.shutdown();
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
    let (api_cmd_tx, api_cmd_rx) = mpsc::unbounded_channel::<ApiRequest>();
    let (api_res_tx, mut api_res_rx) = mpsc::unbounded_channel::<ApiResponse>();
    let mut app = App::new(player_state, client_state, queue_state, &config, api_cmd_tx);

    println!("󱘖 Connecting to YouTube Music...");
    let ytm_client = match YtmClient::new(&app.client_state).await {
        Ok(d) => d,
        Err(e) => {
            log_to_file(&e);
            std::process::exit(1);
        }
    };
    let is_logged_out = ytm_client.sapisid.is_none();

    let bus = YtmService::new(ytm_client);
    spawn_api_worker(api_cmd_rx, api_res_tx, bus);
    if !is_logged_out {
        app.api_cmd_tx.send(ApiRequest::FetchLibraryData).ok();
        app.api_loading_kind = Some(api::protocol::ApiLoadingKind::FetchLibraryData);
    }
    // Setup MPV player
    let (tx_event, mut rx) = mpsc::channel::<MpvEvent>(32);

    if Player::check_socket_exists()
        && let Ok(stream) = player.connect_mpv().await
    {
        player.observe_mpv(stream, tx_event).await?;
    } else {
        QueueState::delete().ok();
        player.spawn_mpv()?;
        let stream = player.connect_mpv().await?;
        player.observe_mpv(stream, tx_event).await?;
        player.send_mpv_command(MpvCommand::SetVol(app.player_state.volume))?;
    }

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    if is_logged_out {
        app.noti.notify(
            tui::notification::NotifyType::Error,
            "Running in guest mode. Library features are unavailable".to_string(),
        );
    }

    let mut render = true;
    let mut last_tick = std::time::Instant::now();
    let start_time = std::time::Instant::now();
    loop {
        let had_notification = app.noti.has_notification();
        let elapsed = std::cmp::min(last_tick.elapsed(), Duration::from_millis(100));
        last_tick = std::time::Instant::now();
        app.noti.tick(elapsed);
        while let Ok(event) = rx.try_recv() {
            handler::handle_mpv_event(&mut app, event);
            render = true;
        }
        while let Ok(response) = api_res_rx.try_recv() {
            handler::handle_api_response(&mut app, response, &player);
            render = true;
        }
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) => {
                    handler::handle_key_events(key, &mut app, &mut player, &config);
                    render = true;
                }
                Event::Resize(_, _) => {
                    render = true;
                }
                _ => {}
            }
        }
        if app.is_exit {
            break;
        }

        if app.noti.has_notification() || had_notification {
            render = true;
        }
        if app.api_loading_kind.is_some() {
            render = true;
        }
        if render {
            terminal.draw(|f| {
                ui::render(&mut app, f, &config, start_time);
                app.noti.render(f, f.area());
            })?;
            render = false;
        }
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
