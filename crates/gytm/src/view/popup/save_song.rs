use super::super::widgets::{render_background, render_spinner};
use crate::app::{App, PopupState};
use crate::config::Config;
use gytm_core::api::ApiLoadingKind;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem},
};

pub(super) fn render_save_song_to_playlist_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
    start_time: std::time::Instant,
) {
    let PopupState::SaveSong {
        selected_save_song,
        custom_playlists_idx,
        custom_playlists_liststate,
    } = &mut app.popup_state
    else {
        return;
    };

    let items: Vec<ListItem> = custom_playlists_idx
        .iter()
        .filter_map(|&idx| app.playlists.get(idx))
        .map(|p| {
            if p.playlist_id == "LM" {
                ListItem::new(Line::from(vec![Span::raw(" "), Span::raw(&p.title)]))
            } else {
                ListItem::new(Line::from(vec![Span::raw("󰲸 "), Span::raw(&p.title)]))
            }
        })
        .collect();

    let keymap = Line::from(vec![
        Span::styled("[ Save: ", config.theme.text_style()),
        Span::styled("Enter ", config.theme.key_style()),
        Span::styled("| Close: ", config.theme.text_style()),
        Span::styled("Esc ", config.theme.key_style()),
        Span::styled("]", config.theme.text_style()),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title_bottom(keymap.centered());

    let center_area = area.centered(Constraint::Percentage(50), Constraint::Percentage(50));
    let inner_area = block.inner(center_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner_area);

    let title_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(3), Constraint::Percentage(100)])
        .split(layout[0]);
    let list_widget = List::new(items).highlight_style(config.theme.selected_item());

    let title = Line::from(vec![
        Span::raw(" Saving "),
        Span::styled(&selected_save_song.title, config.theme.key_style()),
        Span::raw(" to:"),
    ]);
    let line = Block::default()
        .borders(Borders::TOP)
        .border_style(config.theme.active_border_style());

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    frame.render_widget(title, title_layout[1]);
    if app.api_loading_kind == Some(ApiLoadingKind::SaveToPlaylist) {
        render_spinner(frame, title_layout[0], &config.theme, start_time);
    }
    frame.render_widget(line, layout[1]);
    frame.render_stateful_widget(list_widget, layout[2], custom_playlists_liststate);
}
