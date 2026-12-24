use crate::app::{App, PlayerStatus};
use crate::helper::{StackBuf, progress_ratio, write_time};
use crate::state::PlayMode;
use crate::theme::Theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, Padding, Paragraph},
};
use std::fmt::Write as _;

pub(super) fn render_player(frame: &mut Frame, app: &App, area: Rect, theme: &Theme) {
    let key_map = Line::from(vec![
        Span::styled("[ ⏸ / : ", theme.text_style()),
        Span::styled("Space ", theme.key_style()),
        Span::styled("| Toggle shuffle: ", theme.text_style()),
        Span::styled("m ", theme.key_style()),
        Span::styled("|  / : ", theme.text_style()),
        Span::styled("b/n ", theme.key_style()),
        Span::styled("|  : ", theme.text_style()),
        Span::styled("+/- ", theme.key_style()),
        Span::styled("|  /  : ", theme.text_style()),
        Span::styled(" /  ", theme.key_style()),
        Span::styled(" ]", theme.text_style()),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .title("  Player ")
        .title_bottom(key_map.alignment(Alignment::Center))
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.third));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);
    let vertical_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(1)])
        .split(inner_area);
    let horizontal_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(50), Constraint::Length(8)])
        .split(vertical_layout[0]);
    let is_shuffle = match app.player_state.play_mode {
        PlayMode::DefaultMode => "Off",
        PlayMode::ShuffleMode => "On ",
    };
    let player_info = Paragraph::new(vec![
        Line::from(vec![Span::raw(" :"), Span::raw(is_shuffle)]),
        Line::from(format!("  {}% ", app.player_state.volume)),
    ])
    .style(theme.text_style())
    .alignment(Alignment::Left);
    frame.render_widget(player_info, horizontal_layout[1]);
    if app.player_status == PlayerStatus::Idle {
        let line = Line::raw("  No song is playing");
        frame.render_widget(line, horizontal_layout[0]);
    }
    if let (Some(playing_idx), Some(time_pos)) = (app.playing_song_idx, app.time_pos) {
        if let Some(playing_song) = app.queue_state.queue.get(playing_idx) {
            let icon = if app.player_status == PlayerStatus::Playing {
                Span::raw(" ")
            } else {
                Span::raw(" ")
            };
            let song_info = Paragraph::new(vec![
                Line::from(vec![icon, Span::raw(&playing_song.title)])
                    .style(theme.text_style())
                    .bold(),
                Line::from(vec![Span::raw("  "), Span::raw(&playing_song.artist)])
                    .style(theme.text_style()),
            ])
            .left_aligned();
            frame.render_widget(song_info, horizontal_layout[0]);
            let ratio = progress_ratio(time_pos, playing_song.duration);
            let mut time_buf = StackBuf::<32>::new();
            let _ = write_time(&mut time_buf, time_pos as u32);
            let _ = time_buf.write_str(" / ");
            let _ = write_time(&mut time_buf, playing_song.duration);
            let progress = Gauge::default()
                .gauge_style(Style::default().fg(theme.primary).bg(theme.secondary))
                .ratio(ratio)
                .label(Span::raw(time_buf.as_str()));
            frame.render_widget(progress, vertical_layout[1]);
        }
    }
}
