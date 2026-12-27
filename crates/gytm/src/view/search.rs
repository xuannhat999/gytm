use super::widgets::render_spinner;
use crate::app::{ApiLoadingKind, App, FocusArea, SearchSongSource};
use crate::helper::format_time;
use crate::theme::Theme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Padding, Paragraph, Row, Table},
};

pub(super) fn render_search_bar(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    theme: &Theme,
    start_time: std::time::Instant,
) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(3), Constraint::Percentage(100)])
        .split(area);
    let bottom_nav = Line::from(vec![
        Span::styled("[ Exit insert: ", theme.text_style()),
        Span::styled("Esc ", theme.key_style()),
        Span::styled("| Search: ", theme.text_style()),
        Span::styled("Enter", theme.key_style()),
        Span::styled(" ]", theme.text_style()),
    ]);
    let line = if app.is_insert {
        Line::from(vec![Span::raw(app.search_query.as_str()), Span::raw("_")])
    } else {
        Line::from(app.search_query.as_str())
    };

    let input = Paragraph::new(line)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title("[s]-󰍉 Search")
                .border_style(if app.is_insert {
                    theme.active_border_style()
                } else {
                    theme.inactive_border_style()
                })
                .title_bottom(bottom_nav.alignment(ratatui::layout::HorizontalAlignment::Center)),
        )
        .style(Style::default().fg(theme.base));
    frame.render_widget(input, layout[1]);
    if app.api_loading_kind == Some(ApiLoadingKind::Search) {
        render_spinner(frame, layout[0], theme, start_time);
    }
}

pub(super) fn render_search_albums(frame: &mut Frame, app: &mut App, area: Rect, theme: &Theme) {
    let is_focused =
        FocusArea::SearchAlbums == app.focus_area && !app.is_insert && !app.is_popup_active();
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };

    let bottom_nav = Line::from(vec![
        Span::styled("[ Save/Remove: ", theme.text_style()),
        Span::styled("x ", theme.key_style()),
        Span::styled("| View songs: ", theme.text_style()),
        Span::styled("l ", theme.key_style()),
        Span::styled(" ]", theme.text_style()),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title("[2]- Albums")
        .border_style(border_style)
        .title_bottom(bottom_nav.alignment(ratatui::layout::Alignment::Center));

    let inner_area = block.inner(area);
    frame.render_widget(block, area);
    if app.search_albums.is_empty() {
        return;
    }
    let rows = app.search_albums.iter().map(|item| {
        let saved = if item.is_saved { "󰃂" } else { " " };
        Row::new([saved, item.title.as_str(), item.artist.as_str()]).style(theme.text_style())
    });

    let highlight_style = if is_focused {
        theme.selected_item()
    } else {
        Style::default()
    };
    let colum_width = [
        Constraint::Length(1),
        Constraint::Percentage(70),
        Constraint::Percentage(25),
    ];
    let table = Table::new(rows, colum_width)
        .header(Row::new(["", "Title", "Artist"]).style(theme.table_header_style()))
        .row_highlight_style(highlight_style);

    frame.render_stateful_widget(table, inner_area, &mut app.search_albums_tablestate);
    let visible = inner_area.height.saturating_sub(1) as usize;
    if app.search_albums.len() > visible {
        app.search_albums_scrollbar_state = app
            .search_albums_scrollbar_state
            .viewport_content_length(visible)
            .position(app.search_albums_tablestate.offset())
            .content_length(app.search_albums.len() - visible + 1);
        let scrollbar = theme.scrollbar();
        frame.render_stateful_widget(
            scrollbar,
            inner_area,
            &mut app.search_albums_scrollbar_state,
        );
    }
}

pub(super) fn render_search_songs(frame: &mut Frame, app: &mut App, area: Rect, theme: &Theme) {
    let keymap = Line::from(vec![
        Span::styled("[ Add to queue: ", theme.text_style()),
        Span::styled("a ", theme.key_style()),
        Span::styled("| Save to playlist: ", theme.text_style()),
        Span::styled("x ", theme.key_style()),
        if app.search_songs_source == SearchSongSource::Song {
            Span::styled("| Toggle videos: ", theme.text_style())
        } else {
            Span::styled("| Toggle songs: ", theme.text_style())
        },
        Span::styled("h/l", theme.key_style()),
        Span::styled(" ]", theme.text_style()),
    ]);

    let is_focused =
        FocusArea::SearchSongs == app.focus_area && !app.is_insert && !app.is_popup_active();
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };
    let tab_hl = Style::default()
        .bg(if is_focused {
            theme.primary
        } else {
            theme.inactive
        })
        .fg(theme.bg)
        .add_modifier(Modifier::BOLD);

    let (song_style, video_style) = match app.search_songs_source {
        SearchSongSource::Song => (tab_hl, border_style),
        SearchSongSource::Video => (border_style, tab_hl),
    };
    let title = Line::from(vec![
        Span::styled("[1]-", border_style),
        Span::styled(" 󰎇 Songs ", song_style),
        Span::styled("|", border_style),
        Span::styled("  Videos ", video_style),
    ]);
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Rounded)
        .title(title)
        .title_bottom(keymap.centered())
        .border_style(border_style);
    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    let (search_songs, tablestate, scrollbar_state) = match app.search_songs_source {
        SearchSongSource::Song => (
            &app.search_songs,
            &mut app.search_songs_tablestate,
            &mut app.search_songs_scrollbar_state,
        ),
        SearchSongSource::Video => (
            &app.search_videos,
            &mut app.search_videos_tablestate,
            &mut app.search_videos_scrollbar_state,
        ),
    };

    if search_songs.is_empty() {
        return;
    }
    let rows = search_songs.iter().map(|song| {
        Row::new([
            Cell::from(song.title.as_str()),
            Cell::from(song.artist.as_str()),
            Cell::from(format_time(song.duration)),
        ])
        .style(theme.text_style())
    });
    let column_widths = [
        Constraint::Percentage(75),
        Constraint::Percentage(25),
        Constraint::Length(10),
    ];
    let highlight_style = if is_focused {
        theme.selected_item()
    } else {
        Style::default()
    };
    let table = Table::new(rows, column_widths)
        .header(Row::new(["Title", "Artist", "Duration"]).style(theme.table_header_style()))
        .row_highlight_style(highlight_style);

    frame.render_stateful_widget(table, inner_area, tablestate);
    let visible = inner_area.height.saturating_sub(1) as usize;
    if search_songs.len() > visible {
        *scrollbar_state = scrollbar_state
            .content_length(search_songs.len() - visible + 1)
            .viewport_content_length(visible)
            .position(tablestate.offset());
        let scrollbar = theme.scrollbar();
        frame.render_stateful_widget(scrollbar, inner_area, scrollbar_state);
    }
}
