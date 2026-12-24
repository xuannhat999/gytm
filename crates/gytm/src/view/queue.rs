use super::widgets::render_spinner;
use crate::app::{App, AppPage, FocusArea};
use crate::helper::format_time;
use crate::theme::Theme;
use gytm_core::api::ApiLoadingKind;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Row, Table},
};

pub(super) fn render_queue(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    theme: &Theme,
    start_time: std::time::Instant,
) {
    let is_focused = FocusArea::Queue == app.focus_area
        && !app.is_popup_active()
        && ((!app.is_insert && app.page == AppPage::Search) || app.page == AppPage::Library);
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };
    let key_map = Line::from(vec![
        Span::styled("[ Remove from queue: ", theme.text_style()),
        Span::styled("d ", theme.key_style()),
        Span::styled("| Clear Queue: ", theme.text_style()),
        Span::styled("c ", theme.key_style()),
        Span::styled("]", theme.text_style()),
    ]);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!("[3]- Queue ({})", app.queue_state.queue.len()))
        .title_bottom(key_map.centered())
        .border_style(border_style);
    let inner_area = block.inner(area);
    frame.render_widget(block, area);
    if app.api_loading_kind == Some(ApiLoadingKind::GetSongsToPlay) {
        render_spinner(frame, inner_area, theme, start_time);
        return;
    }
    if app.queue_state.queue.is_empty() {
        return;
    }
    let highlight_style = if is_focused {
        theme.selected_item()
    } else {
        Style::default()
    };
    let rows = app.queue_state.queue.iter().enumerate().map(|(i, song)| {
        if app.playing_song_idx.is_some_and(|playing| playing == i) {
            Row::new(vec![
                Cell::from(""),
                Cell::from((i + 1).to_string()),
                Cell::from(song.title.as_str()),
                Cell::from(song.artist.as_str()),
                Cell::from(format_time(song.duration)),
            ])
            .fg(theme.primary)
            .bold()
        } else {
            Row::new(vec![
                Cell::from(""),
                Cell::from((i + 1).to_string()),
                Cell::from(song.title.as_str()),
                Cell::from(song.artist.as_str()),
                Cell::from(format_time(song.duration)),
            ])
            .style(theme.text_style())
        }
    });
    let idx_width = app
        .queue_state
        .queue
        .len()
        .saturating_sub(1)
        .checked_ilog10()
        .map_or(1, |d| d as usize + 1) as u16;

    let column_widths = [
        Constraint::Length(1),
        Constraint::Length(idx_width + 1),
        Constraint::Percentage(75),
        Constraint::Percentage(25),
        Constraint::Length(10),
    ];
    let table = Table::new(rows, column_widths)
        .header(
            Row::new(["", "#", "Title", "Artist", "Duration"]).style(theme.table_header_style()),
        )
        .row_highlight_style(highlight_style);

    frame.render_stateful_widget(table, inner_area, &mut app.queue_tablestate);
    let visible = inner_area.height.saturating_sub(1) as usize;
    if app.queue_state.queue.len() > visible {
        app.queue_scrollbar_state = app
            .queue_scrollbar_state
            .viewport_content_length(visible)
            .content_length(app.queue_state.queue.len() - visible + 1)
            .position(app.queue_tablestate.offset());
        let scrollbar = theme.scrollbar();
        frame.render_stateful_widget(scrollbar, inner_area, &mut app.queue_scrollbar_state);
    }
}
