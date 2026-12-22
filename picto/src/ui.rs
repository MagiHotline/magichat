use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Position},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Wrap},
};

use crate::app::{ActiveArea, App, ErrorKind};
use crate::app::{AppState, InputMode};

pub fn render_chat(app: &mut App, frame: &mut Frame) {
    let layout = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ]);

    let [messages_area, input_area, help_area] = frame.area().layout(&layout);

    let (msg, style) = (format!("[Esc] quit"), Style::default().fg(Color::Gray));
    let text = Text::from(Line::from(msg)).patch_style(style);
    let help_message = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(help_message, help_area);

    // Render the three text fields
    let input = Paragraph::new(app.input.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::bordered().title("Input"));
    frame.render_widget(input, input_area);

    match app.input_mode {
        // Hide the cursor.
        InputMode::Normal => {}
        #[expect(clippy::cast_possible_truncation)]
        InputMode::Editing => frame.set_cursor_position(Position::new(
            // Draw the cursor at the current position in the input field.
            // This position can be controlled via the left and right arrow key
            input_area.x + app.curr_char_idx as u16 + 1,
            input_area.y + 1,
        )),
    }

    let messages: Vec<ListItem> = app
        .messages
        .lock()
        .unwrap()
        .iter()
        .map(|m| {
            let content = Line::from(Span::raw(m.to_string()));
            ListItem::new(content)
        })
        .collect();

    frame.render_widget(
        List::new(messages).block(Block::bordered().title("Messages")),
        messages_area,
    );
}

pub fn render_create_room_area(app: &mut App, frame: &mut Frame) {
    let outer_layout = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Percentage(30),
        Constraint::Fill(1),
    ]);

    let [_, center_area, _] = frame.area().layout(&outer_layout);

    let layout = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(13),
        Constraint::Length(2),
        Constraint::Min(1),
    ]);

    let [_, main_area, message_area, _] = center_area.layout(&layout);

    let inner_layout = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Length(1),
    ]);

    let [_, alias_area, _] = main_area.layout(&inner_layout);

    let (msg, style) = match app.last_error_occured {
        Some(e) => match e {
            ErrorKind::EmptyFields => (
                format!("Not all fields have been filled!"),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Red),
            ),
        },
        None => match app.state {
            AppState::Filling | AppState::CreateRoom => match app.input_mode {
                InputMode::Normal => (
                    format!("[q] Exit | [e] Edit"),
                    Style::default().add_modifier(Modifier::RAPID_BLINK),
                ),
                InputMode::Editing => (
                    format!("[Esc] Stop editing, [Enter] Submit"),
                    Style::default().add_modifier(Modifier::RAPID_BLINK),
                ),
            },
            AppState::Connecting => (
                format!("Connecting to client..."),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Yellow),
            ),
            AppState::Connected => (
                format!("Connection successful!"),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Green),
            ),
            AppState::FoundRooms => todo!(),
        },
    };

    let text = Text::from(Line::from(msg)).patch_style(style);
    let help_message = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(help_message, message_area);

    let input = Paragraph::new(app.alias.as_str())
        .style(match app.input_mode {
            InputMode::Normal => Style::default(),
            InputMode::Editing => Style::default().fg(Color::Yellow),
        })
        .block(Block::bordered().title("Room Alias"));
    frame.render_widget(input, alias_area);

    // Handle the cursor based of where we are
    let editing_position: (u16, u16) = (
        alias_area.x + app.curr_char_idx as u16 + 1,
        alias_area.y + 1,
    );

    match app.input_mode {
        // Hide the cursor. `Frame` does this by default.
        InputMode::Normal => {}
        // Make the cursor visible
        #[expect(clippy::cast_possible_truncation)]
        InputMode::Editing => match app.editing_area {
            ActiveArea::ClientName | ActiveArea::Input | ActiveArea::Alias => {
                frame.set_cursor_position(Position::new(editing_position.0, editing_position.1))
            }
            _ => {}
        },
    }

    frame.render_widget(
        Block::default()
            .title("Pictochat")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .style(Style::default().fg(Color::White)),
        main_area,
    );
}

pub fn render_text_area(app: &mut App, frame: &mut Frame) {
    let outer_layout = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Percentage(30),
        Constraint::Fill(1),
    ]);

    let [_, center_area, _] = frame.area().layout(&outer_layout);

    let layout = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(13),
        Constraint::Length(2),
        Constraint::Min(1),
    ]);

    let [_, main_area, message_area, _] = center_area.layout(&layout);

    let inner_layout = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ]);

    let [_, host_name_input_area, create_btn_area, find_btn_area, _] =
        main_area.layout(&inner_layout);

    let (msg, style) = match app.last_error_occured {
        Some(e) => match e {
            ErrorKind::EmptyFields => (
                format!("Not all fields have been filled!"),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Red),
            ),
        },
        None => match app.state {
            AppState::Filling => match app.input_mode {
                InputMode::Normal => (
                    format!("[q] Exit | [e] Edit"),
                    Style::default().add_modifier(Modifier::RAPID_BLINK),
                ),
                InputMode::Editing => (
                    format!("[Esc] Stop editing, [Enter] Submit, [Tab/Untab] Move"),
                    Style::default().add_modifier(Modifier::RAPID_BLINK),
                ),
            },
            AppState::Connecting => (
                format!("Connecting to client..."),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Yellow),
            ),
            AppState::Connected => (
                format!("Connection successful!"),
                Style::default()
                    .add_modifier(Modifier::RAPID_BLINK)
                    .fg(Color::Green),
            ),
            AppState::CreateRoom => todo!(),
            AppState::FoundRooms => todo!(),
        },
    };

    let text = Text::from(Line::from(msg)).patch_style(style);
    let help_message = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(help_message, message_area);

    // Render the three text fields
    let input = Paragraph::new(app.host.name.as_str())
        .style(match app.input_mode {
            InputMode::Normal => Style::default(),
            InputMode::Editing => Style::default().fg(Color::Yellow),
        })
        .block(Block::bordered().title("Host Name"));
    frame.render_widget(input, host_name_input_area);

    let btn_create_room_widget = match app.editing_area {
        ActiveArea::CreateRoomBtn => Paragraph::new("Create a Room")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .alignment(Alignment::Center)
            .style(Style::default().bg(Color::Yellow)),
        _ => Paragraph::new("Create a Room")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .alignment(Alignment::Center),
    };

    let btn_find_room_widget = match app.editing_area {
        ActiveArea::FindRoomBtn => Paragraph::new("Find a Room")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .alignment(Alignment::Center)
            .style(Style::default().bg(Color::Yellow)),
        _ => Paragraph::new("Find a Room")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .alignment(Alignment::Center),
    };

    // Render buttons
    frame.render_widget(btn_create_room_widget, create_btn_area);
    frame.render_widget(btn_find_room_widget, find_btn_area);

    // Handle the cursor based of where we are
    let editing_position: (u16, u16) = (
        host_name_input_area.x + app.curr_char_idx as u16 + 1,
        host_name_input_area.y + 1,
    );

    match app.input_mode {
        // Hide the cursor. `Frame` does this by default.
        InputMode::Normal => {}
        // Make the cursor visible
        #[expect(clippy::cast_possible_truncation)]
        InputMode::Editing => match app.editing_area {
            ActiveArea::ClientName | ActiveArea::Input => {
                frame.set_cursor_position(Position::new(editing_position.0, editing_position.1))
            }
            _ => {}
        },
    }

    frame.render_widget(
        Block::default()
            .title("Pictochat")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .style(Style::default().fg(Color::White)),
        main_area,
    );
}
