use super::widgets::{render_spinner, render_v_divider};
use crate::app::{App, AppPage, FocusArea};
use crate::helper::format_time;
use crate::theme::Theme;
use gytm_core::api::ApiLoadingKind;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table},
};

pub(super) fn render_list(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    area_type: FocusArea,
    theme: &Theme,
    start_time: std::time::Instant,
) {
    let title = if area_type == FocusArea::Albums {
        "[1]- Albums"
    } else {
        "[2]-󰲸 Playlists"
    };
    let is_focused = app.focus_area == area_type && !app.is_popup_active();
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };

    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title)
        .border_style(border_style);
    if area_type == FocusArea::Albums {
        let bottom_nav = Line::from(vec![
            Span::styled("[ Up: ", theme.text_style()),
            Span::styled("/k ", theme.key_style()),
            Span::styled("| Down: ", theme.text_style()),
            Span::styled("/j ", theme.key_style()),
            Span::styled("| Play: ", theme.text_style()),
            Span::styled("Enter ", theme.key_style()),
            Span::styled("| Unsave: ", theme.text_style()),
            Span::styled("x ", theme.key_style()),
            Span::styled("]", theme.text_style()),
        ]);
        block = block.title_bottom(bottom_nav.alignment(ratatui::layout::Alignment::Center));
    } else {
        let bottom_nav = Line::from(vec![
            Span::styled("[ View content: ", theme.text_style()),
            Span::styled("l ", theme.key_style()),
            Span::styled("| Create playlist: ", theme.text_style()),
            Span::styled("a ", theme.key_style()),
            Span::styled("]", theme.text_style()),
        ]);
        block = block.title_bottom(bottom_nav.alignment(ratatui::layout::Alignment::Center));
    }

    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    if app.api_loading_kind == Some(ApiLoadingKind::FetchLibraryData) {
        render_spinner(frame, inner_area, theme, start_time);
        return;
    }
    if app.albums.is_empty() && app.playlists.is_empty() {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled(
                "Currently in Guest mode, library features are unavailable",
                theme.text_style(),
            )),
            Line::from(vec![
                Span::styled("Press ", theme.text_style()),
                Span::styled("[i]", theme.key_style()),
                Span::styled(" to check YTM client configuration", theme.text_style()),
            ]),
        ])
        .alignment(Alignment::Center);
        frame.render_widget(msg, inner_area);
        return;
    }
    let result = match area_type {
        FocusArea::Albums => Some((
            &app.albums,
            &mut app.albums_tablestate,
            &mut app.albums_scrollbar_state,
        )),
        FocusArea::Playlists => Some((
            &app.playlists,
            &mut app.playlists_tablestate,
            &mut app.playlists_scrollbar_state,
        )),
        _ => None,
    };
    if let Some((data, list, scrollbar_state)) = result {
        let rows = data.iter().map(|item| {
            if let Some(id) = &app.queue_state.playing_playlist_id
                && id == &item.playlist_id
            {
                Row::new(["", item.title.as_str(), item.artist.as_str()])
                    .fg(theme.primary)
                    .bold()
            } else {
                Row::new(["", item.title.as_str(), item.artist.as_str()]).style(theme.text_style())
            }
        });

        let highlight_style = if is_focused {
            theme.selected_item()
        } else {
            Style::default()
        };
        let colum_width = [
            Constraint::Length(1),
            Constraint::Percentage(70),
            Constraint::Percentage(30),
        ];
        let table = Table::new(rows, colum_width)
            .header(Row::new(["", "Title", "Artist"]).style(theme.table_header_style()))
            .row_highlight_style(highlight_style);

        frame.render_stateful_widget(table, inner_area, list);
        let visible = inner_area.height.saturating_sub(1) as usize;
        if data.len() > visible {
            *scrollbar_state = scrollbar_state
                .content_length(data.len() - visible + 1)
                .position(list.offset())
                .viewport_content_length(visible);
            let scrollbar = theme.scrollbar();
            frame.render_stateful_widget(scrollbar, inner_area, scrollbar_state);
        }
    }
}

pub(super) fn render_songs(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    theme: &Theme,
    start_time: std::time::Instant,
) {
    let is_focused = FocusArea::Songs == app.focus_area
        && !app.is_popup_active()
        && ((!app.is_insert && app.page == AppPage::Search) || app.page == AppPage::Library);
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };
    let keymap = Line::from(vec![
        Span::styled("[ Save/Unsave song: ", theme.text_style()),
        Span::styled("x/X ", theme.key_style()),
        Span::styled("| Add to Queue: ", theme.text_style()),
        Span::styled("a ", theme.key_style()),
        Span::styled("| Close: ", theme.text_style()),
        Span::styled("h ", theme.key_style()),
        Span::styled("]", theme.text_style()),
    ]);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!("[4]-󰠶 Content ({})", app.songs.len()))
        .title_bottom(keymap.centered())
        .border_style(border_style);

    let inner_area = block.inner(area);
    frame.render_widget(block, area);
    if app.api_loading_kind == Some(ApiLoadingKind::GetSongsToView) {
        render_spinner(frame, inner_area, theme, start_time);
        return;
    }
    if app.viewing_list.is_none() {
        return;
    }

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner_area);

    let list_title = if let Some(viewing_list) = &app.viewing_list {
        Line::from(vec![
            Span::raw(&viewing_list.title),
            Span::raw(" - "),
            Span::raw(&viewing_list.artist),
        ])
    } else {
        Line::default()
    };
    frame.render_widget(list_title, layout[0]);
    render_v_divider(frame, layout[1], Borders::BOTTOM, border_style);

    if app.songs.is_empty() {
        return;
    }

    let highlight_style = if is_focused {
        theme.selected_item()
    } else {
        Style::default()
    };
    let rows = app.songs.iter().enumerate().map(|(i, song)| {
        Row::new(vec![
            Cell::from(""),
            Cell::from((i + 1).to_string()),
            Cell::from(song.title.as_str()),
            Cell::from(song.artist.as_str()),
            Cell::from(format_time(song.duration)),
        ])
        .style(theme.text_style())
    });
    let idx_width = app
        .songs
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

    frame.render_stateful_widget(table, layout[2], &mut app.songs_tablestate);
    let visible = layout[2].height.saturating_sub(1) as usize;
    if app.songs.len() > visible {
        app.songs_scrollbar_state = app
            .songs_scrollbar_state
            .viewport_content_length(visible)
            .position(app.songs_tablestate.offset())
            .content_length(app.songs.len() - visible + 1);
        let scrollbar = theme.scrollbar();
        frame.render_stateful_widget(scrollbar, layout[2], &mut app.songs_scrollbar_state);
    }
}
