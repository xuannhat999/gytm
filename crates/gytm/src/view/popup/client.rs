use super::super::widgets::{
    render_background, render_side_info, render_spinner, render_v_divider, select_keymap,
};
use crate::app::{App, PopupState};
use crate::config::Config;
use gytm_core::api::ApiLoadingKind;
use gytm_core::cookies::{ALL_BROWSERS, BrowserEngine};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph},
};

pub(super) fn render_api_client_popup(
    frame: &mut Frame,
    area: Rect,
    config: &Config,
    app: &App,
    start_time: std::time::Instant,
) {
    let keymap = vec![
        Span::styled("[ Reload: ", config.theme.text_style()),
        Span::styled("r ", config.theme.key_style()),
        Span::styled("| Guest: ", config.theme.text_style()),
        Span::styled("g ", config.theme.key_style()),
        Span::styled("| Close: ", config.theme.text_style()),
        Span::styled("Esc ", config.theme.key_style()),
        Span::styled("]", config.theme.text_style()),
    ];
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title(" YTM client 󱛜 ")
        .title_bottom(Line::from(keymap).centered());

    let center_area = area.centered(Constraint::Percentage(40), Constraint::Length(20));
    let inner_area = block.inner(center_area);
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Max(4), Constraint::Min(0)])
        .split(inner_area);

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    if let Ok(context) = app.client_state.to_context() {
        let mut lines = vec![
            Line::from(vec![
                Span::styled("[b] ", config.theme.key_style()),
                Span::raw("Browser: "),
                Span::raw(format!("{:?}", context.browser)),
            ]),
            Line::from(vec![
                Span::styled("[p] ", config.theme.key_style()),
                Span::raw("Profile: "),
                Span::raw(&context.profile.name),
            ]),
        ];
        if context.browser.engine() == BrowserEngine::Gecko {
            lines.push(Line::from(vec![
                Span::styled("[c] ", config.theme.key_style()),
                Span::raw("Container: "),
                Span::raw(context.gecko_container.as_ref().map_or("None", |c| &c.name)),
            ]));
        }
        lines.push(Line::from(vec![
            Span::styled("[a] ", config.theme.key_style()),
            Span::raw("Account:"),
            Span::raw(context.account.as_ref().map_or("None", |a| &a.email)),
        ]));
        let p = Paragraph::new(lines).alignment(Alignment::Left);
        frame.render_widget(p, layout[0]);
        if matches!(
            app.api_loading_kind,
            Some(ApiLoadingKind::ReloadClient) | Some(ApiLoadingKind::FetchAccountsList)
        ) {
            render_spinner(frame, layout[1], &config.theme, start_time);
        }
    } else {
        if app.api_loading_kind == Some(ApiLoadingKind::ReloadClient) {
            render_spinner(frame, inner_area, &config.theme, start_time);
        } else {
            let lines = vec![
                Line::from(Span::styled(
                    "Currently running in Guest mode",
                    config.theme.text_style(),
                )),
                Line::from(vec![
                    Span::styled("[b] ", config.theme.key_style()),
                    Span::styled("Setup YTM client", config.theme.text_style()),
                ]),
            ];
            frame.render_widget(Paragraph::new(lines).centered(), inner_area);
        }
    }
}

pub(super) fn render_select_gecko_container_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
    start_time: std::time::Instant,
) {
    let PopupState::SelectGeckoContainer {
        containers,
        containers_liststate,
        browser,
        profile,
    } = &mut app.popup_state
    else {
        return;
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title(" Container  ")
        .title_bottom(select_keymap(&config.theme).centered());

    let center_area = area.centered(Constraint::Percentage(50), Constraint::Length(20));
    let inner_area = block.inner(center_area);
    let hor_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(70),
            Constraint::Length(1),
            Constraint::Percentage(30),
        ])
        .split(inner_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(hor_layout[0]);

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    let items: Vec<ListItem> = containers
        .iter()
        .map(|c| ListItem::new(c.name.as_str()))
        .collect();

    let list_widget = List::new(items).highlight_style(config.theme.selected_item());
    if app.api_loading_kind == Some(ApiLoadingKind::FetchAccountsList) {
        render_spinner(frame, layout[0], &config.theme, start_time);
    }
    render_side_info(
        frame,
        hor_layout[2],
        vec![
            format!("  : {:?}", *browser),
            format!("  : {}", profile.name),
        ],
    );
    render_v_divider(
        frame,
        hor_layout[1],
        Borders::LEFT,
        config.theme.active_border_style(),
    );
    frame.render_stateful_widget(list_widget, layout[1], containers_liststate);
}

pub(super) fn render_select_profile_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
    start_time: std::time::Instant,
) {
    let PopupState::SelectBrowserProfile {
        profiles,
        profiles_liststate,
        browser,
    } = &mut app.popup_state
    else {
        return;
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title(" Profile  ")
        .title_bottom(select_keymap(&config.theme).centered());

    let center_area = area.centered(Constraint::Percentage(50), Constraint::Length(20));
    let inner_area = block.inner(center_area);
    let hor_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(70),
            Constraint::Length(1),
            Constraint::Percentage(30),
        ])
        .split(inner_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(hor_layout[0]);

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);

    if app.api_loading_kind == Some(ApiLoadingKind::FetchAccountsList) {
        render_spinner(frame, layout[0], &config.theme, start_time);
    }
    render_side_info(frame, hor_layout[2], vec![format!("  : {:?}", *browser)]);
    render_v_divider(
        frame,
        hor_layout[1],
        Borders::LEFT,
        config.theme.active_border_style(),
    );

    if profiles.is_empty() {
        let msg = Paragraph::new("No profiles found")
            .style(config.theme.text_style())
            .alignment(Alignment::Center);
        frame.render_widget(msg, layout[1]);
        return;
    }
    let items: Vec<ListItem> = profiles
        .iter()
        .map(|p| ListItem::new(p.name.as_str()))
        .collect();
    let list_widget = List::new(items).highlight_style(config.theme.selected_item());

    frame.render_stateful_widget(list_widget, layout[1], profiles_liststate);
}

pub(super) fn render_select_browser_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
) {
    let PopupState::SelectBrowser { browsers_liststate } = &mut app.popup_state else {
        return;
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title_bottom(select_keymap(&config.theme).centered())
        .title(" Browser  ");
    let center_area = area.centered(Constraint::Percentage(50), Constraint::Length(20));
    let inner_area = block.inner(center_area);
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner_area);

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    let items: Vec<ListItem> = ALL_BROWSERS
        .iter()
        .map(|b| ListItem::new(format!("{:?}", b)))
        .collect();
    let list_widget = List::new(items).highlight_style(config.theme.selected_item());
    frame.render_stateful_widget(list_widget, layout[1], browsers_liststate);
}

pub(super) fn render_select_account_popup(
    frame: &mut Frame,
    app: &mut App,
    area: Rect,
    config: &Config,
) {
    let PopupState::SelectAccount {
        accounts,
        accounts_liststate,
        browser,
        profile,
        container,
    } = &mut app.popup_state
    else {
        return;
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Thick)
        .border_style(config.theme.active_border_style())
        .title(" Account 󰀄 ")
        .title_bottom(select_keymap(&config.theme).centered());

    let center_area = area.centered(Constraint::Percentage(50), Constraint::Length(20));
    let inner_area = block.inner(center_area);
    let hor_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(70),
            Constraint::Length(1),
            Constraint::Percentage(30),
        ])
        .split(inner_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(hor_layout[0]);

    frame.render_widget(Clear, center_area);
    if config.background {
        render_background(frame, center_area, config.theme.bg_popup);
    }
    frame.render_widget(block, center_area);
    render_side_info(
        frame,
        hor_layout[2],
        vec![
            format!("  : {:?}", *browser),
            format!("  : {}", profile.name),
            format!(
                "  : {}",
                container
                    .as_ref()
                    .map(|c| c.name.as_str())
                    .unwrap_or("None")
            ),
        ],
    );
    render_v_divider(
        frame,
        hor_layout[1],
        Borders::LEFT,
        config.theme.active_border_style(),
    );
    if accounts.is_empty() {
        let msg = Paragraph::new("No accounts found")
            .style(config.theme.text_style())
            .alignment(Alignment::Center);
        frame.render_widget(msg, layout[1]);
        return;
    }
    let items: Vec<ListItem> = accounts
        .iter()
        .map(|a| ListItem::new(a.email.as_str()))
        .collect();

    let list_widget = List::new(items).highlight_style(config.theme.selected_item());

    frame.render_stateful_widget(list_widget, layout[1], accounts_liststate);
}
