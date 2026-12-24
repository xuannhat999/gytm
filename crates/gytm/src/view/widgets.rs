use crate::theme::Theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs, Wrap},
};

pub(super) fn render_help_line(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    items: Vec<(&str, &str)>,
) {
    let mut spans = Vec::new();
    for (i, (desc, key)) in items.iter().enumerate() {
        spans.push(Span::styled(*desc, theme.text_style()));
        spans.push(Span::styled(": ", theme.text_style()));
        spans.push(Span::styled(*key, theme.key_style()));
        if i < items.len() - 1 {
            spans.push(Span::styled(" | ", theme.text_style()));
        }
    }
    let p = Paragraph::new(Line::from(spans)).alignment(Alignment::Right);
    frame.render_widget(p, area);
}

pub(super) fn render_tabs(frame: &mut Frame, area: Rect, theme: &Theme, current_idx: usize) {
    let titles = vec![Line::from("  Library "), Line::from("  Search ")];
    let tabs = Tabs::new(titles)
        .highlight_style(
            Style::default()
                .bg(theme.primary)
                .fg(theme.bg)
                .add_modifier(Modifier::BOLD),
        )
        .select(current_idx)
        .divider("|");
    frame.render_widget(tabs, area);
}

pub(super) fn select_keymap(theme: &Theme) -> Line<'_> {
    Line::from(vec![
        Span::styled("[ Select: ", theme.text_style()),
        Span::styled("Enter/l/ ", theme.key_style()),
        Span::styled("| Back: ", theme.text_style()),
        Span::styled("h/ ", theme.key_style()),
        Span::styled("| Cancel: ", theme.text_style()),
        Span::styled("Esc ", theme.key_style()),
        Span::styled(" ]", theme.text_style()),
    ])
}

pub(super) fn render_side_info(frame: &mut Frame, area: Rect, lines: Vec<String>) {
    frame.render_widget(
        Paragraph::new(lines.into_iter().map(Line::from).collect::<Vec<Line>>())
            .wrap(Wrap { trim: true }),
        area,
    );
}

pub(super) fn render_v_divider(
    frame: &mut Frame,
    area: Rect,
    border: Borders,
    border_style: Style,
) {
    frame.render_widget(
        Block::default().borders(border).border_style(border_style),
        area,
    );
}

pub(super) fn render_spinner(
    f: &mut Frame,
    area: Rect,
    theme: &Theme,
    start_time: std::time::Instant,
) {
    let spinners = ["", "", "", "", "", ""];
    let elapsed = start_time.elapsed().as_millis();
    let index = ((elapsed / 80) as usize) % spinners.len();
    let [centered_area] = Layout::vertical([Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(area);

    let spinner_widget = Paragraph::new(spinners[index])
        .style(theme.text_style())
        .alignment(Alignment::Center);

    f.render_widget(spinner_widget, centered_area);
}

pub(super) fn render_background(frame: &mut Frame, area: Rect, color: Color) {
    frame.render_widget(Paragraph::new("").style(Style::default().bg(color)), area);
}
