use super::super::widgets::{render_background, render_spinner};
use crate::app::{App, EditPlaylistInfoFocus, PopupState};
use crate::config::Config;
use crate::theme::Theme;
use gytm_core::api::{ApiLoadingKind, PrivacyType};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph},
};

pub(super) fn render_create_playlist_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
    start_time: std::time::Instant,
) {
    let PopupState::EditPlaylistInfo {
        title,
        description,
        privacy,
        focused_field,
    } = &app.popup_state
    else {
        return;
    };

    let keymap = Line::from(vec![
        Span::styled("[ Tab: ", config.theme.text_style()),
        Span::styled("Next ", config.theme.key_style()),
        Span::styled("| Enter: ", config.theme.text_style()),
        Span::styled("Create ", config.theme.key_style()),
        Span::styled("| Esc: ", config.theme.text_style()),
        Span::styled("Cancel ", config.theme.key_style()),
        Span::styled("]", config.theme.text_style()),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title(" Create Playlist ")
        .title_bottom(keymap.centered());

    let center_area = area.centered(Constraint::Percentage(50), Constraint::Length(20));
    let inner_area = block.inner(center_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Length(4),
        ])
        .split(inner_area);
    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    if app.api_loading_kind == Some(ApiLoadingKind::CreatePlaylist) {
        render_spinner(frame, layout[0], &config.theme, start_time);
    }
    render_input_field(
        frame,
        layout[1],
        &config.theme,
        " Title:",
        title,
        matches!(focused_field, EditPlaylistInfoFocus::Title),
    );
    render_input_field(
        frame,
        layout[2],
        &config.theme,
        " Desc:",
        description,
        matches!(focused_field, EditPlaylistInfoFocus::Description),
    );
    render_privacy_selector(
        frame,
        layout[3],
        &config.theme,
        privacy,
        matches!(focused_field, EditPlaylistInfoFocus::Privacy),
    );
}

fn render_input_field(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    label: &str,
    text: &str,
    is_focused: bool,
) {
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };
    let line = if is_focused {
        Line::from(vec![Span::raw(text), Span::raw("_")])
    } else {
        Line::from(text)
    };
    let input = Paragraph::new(line)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(label)
                .border_style(border_style),
        )
        .style(Style::default().fg(theme.base));

    frame.render_widget(input, area);
}

fn render_privacy_selector(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    privacy: &PrivacyType,
    is_focused: bool,
) {
    let border_style = if is_focused {
        theme.active_border_style()
    } else {
        theme.inactive_border_style()
    };

    let items = ["Private", "Public", "Unlisted"];
    let choices = [
        PrivacyType::Private,
        PrivacyType::Public,
        PrivacyType::Unlisted,
    ];

    let spans: Vec<Span> = items
        .iter()
        .zip(choices.iter())
        .flat_map(|(label, value)| {
            let selected = privacy == value;
            let style = if selected {
                theme.key_style()
            } else {
                theme.text_style()
            };
            let prefix = if selected { " ● " } else { " ○ " };
            [Span::styled(prefix, style), Span::styled(*label, style)]
        })
        .collect();
    let keymap = Line::from(vec![
        Span::styled("[ Select previous: ", theme.text_style()),
        Span::styled("h/ ", theme.key_style()),
        Span::styled("| Select next: ", theme.text_style()),
        Span::styled("l/ ", theme.key_style()),
        Span::styled("]", theme.text_style()),
    ]);
    let p = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Privacy:")
            .title_bottom(keymap.centered())
            .border_style(border_style),
    );

    frame.render_widget(p, area);
}
