use crate::app::{App, AppPage, FocusArea};
use crate::config::Config;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
};

mod library;
mod player;
mod popup;
mod queue;
mod search;
mod widgets;

pub(crate) fn render(
    app: &mut App,
    frame: &mut Frame,
    config: &Config,
    start_time: std::time::Instant,
) {
    if config.background {
        widgets::render_background(frame, frame.area(), config.theme.bg);
    }
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // TOP
            if app.page == AppPage::Library {
                Constraint::Length(0)
            } else {
                Constraint::Length(3) // SEARCH BAR
            },
            Constraint::Percentage(60), // QUEUE
            Constraint::Percentage(40), // CONTENT
            Constraint::Length(5),      // PLAYER
        ])
        .split(frame.area());

    let hor_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(if app.viewing_list.is_some() {
            [
                Constraint::Percentage(30),
                Constraint::Percentage(30),
                Constraint::Percentage(40),
            ]
        } else {
            [
                Constraint::Percentage(50),
                Constraint::Percentage(50),
                Constraint::Max(0),
            ]
        })
        .split(main_layout[2]);

    let top_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Percentage(100)])
        .split(main_layout[0]);

    widgets::render_tabs(frame, top_layout[0], &config.theme, app.page as usize);
    widgets::render_help_line(
        frame,
        top_layout[1],
        &config.theme,
        vec![
            ("YTM client", "i"),
            ("Next tab", "Tab"),
            ("Minimize", "q"),
            ("Quit", "Q"),
        ],
    );
    queue::render_queue(frame, app, main_layout[3], &config.theme, start_time);
    player::render_player(frame, app, main_layout[4], &config.theme);
    if app.viewing_list.is_some() {
        library::render_songs(frame, app, hor_layout[2], &config.theme, start_time);
    }

    match app.page {
        AppPage::Library => {
            library::render_list(
                frame,
                app,
                hor_layout[0],
                FocusArea::Albums,
                &config.theme,
                start_time,
            );
            library::render_list(
                frame,
                app,
                hor_layout[1],
                FocusArea::Playlists,
                &config.theme,
                start_time,
            );
        }
        AppPage::Search => {
            search::render_search_bar(frame, app, main_layout[1], &config.theme, start_time);
            search::render_search_albums(frame, app, hor_layout[1], &config.theme);
            search::render_search_songs(frame, app, hor_layout[0], &config.theme);
        }
    }

    popup::render_popup(frame, app, config, start_time);
}
