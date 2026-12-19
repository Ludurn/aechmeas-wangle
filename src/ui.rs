use ratatui::{
    Frame,
    layout::{
        Alignment,
        Constraint::{self},
        Direction::{self},
        Flex, Layout, Rect,
    },
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Row, Table, Wrap},
};
use ratatui_textarea::WrapMode;
use tui_widget_list::{ListBuilder, ListView};

use crate::app::{
    App, CurrentMode,
    CurrentScreen::{self},
    DialogType::{self},
    EditorTab, GridState, ScreenLayout,
};

pub fn ui(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let constraints = match app.screen_layout {
        ScreenLayout::Editor => vec![Constraint::Min(1), Constraint::Length(3)],
        _ => vec![
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ],
    };
    let default_layout = Layout::vertical(constraints).split(area);

    let (nav_index, main_index, hints_index) = match app.screen_layout {
        ScreenLayout::Editor => (0, 0, 1),
        _ => (0, 1, 2),
    };

    if app.screen_layout != ScreenLayout::Editor {
        let nav_layout = Layout::default()
            .direction(Direction::Horizontal)
            .flex(Flex::SpaceEvenly)
            .constraints([
                Constraint::Max(12),
                Constraint::Max(13),
                Constraint::Max(13),
            ])
            .split(default_layout[nav_index]);

        let nav_labels = ["HOME", "NEW SHEET", "MODEL"];

        nav_labels.iter().enumerate().for_each(|(index, &label)| {
            let p_color = match (&app.current_screen, label) {
                (CurrentScreen::Home, "HOME") => Color::Magenta,
                (CurrentScreen::NewSheet, "NEW SHEET") => Color::Magenta,
                (CurrentScreen::Model, "MODEL") => Color::Magenta,
                _ => Color::White,
            };
            frame.render_widget(
                Paragraph::new(label)
                    .block(Block::bordered())
                    .centered()
                    .style(p_color),
                nav_layout[index],
            );
        });
    }

    let main_block = Block::bordered();
    let main_chunk = main_block.inner(default_layout[main_index]);
    frame.render_widget(main_block, default_layout[main_index]);

    let (w, h) = (area.width, area.height);

    let rows = match h {
        51.. => 5,
        41..=50 => 4,
        31..=40 => 3,
        24..=30 => 2,
        11..=23 => 1,
        _ => 1,
    };

    let cols = match w {
        201.. => 5,
        151..=200 => 4,
        131..=150 => 3,
        81..=130 => 2,
        31..=80 => 1,
        _ => 1,
    };

    let grid: Vec<Vec<Rect>> = grid(rows, cols, main_chunk);

    if let CurrentScreen::Home = app.current_screen {
        let cards = [1];
        app.home_grid.update_layout(rows, cols, cards.len());

        build_card_grid(
            frame,
            &app.home_grid,
            &grid,
            cols,
            rows,
            &cards,
            |_, line_width| {
                Text::from(vec![
                    Line::from("Character Name Character Surname"),
                    Line::from("─".repeat(line_width as usize)),
                    Line::from("Simple Desc"),
                    Line::from("Model Name"),
                    Line::from("Last access: 01/01/1999, 11:24 PM"),
                ])
            },
        );
    }

    if let CurrentScreen::NewSheet = app.current_screen {
        if app.models.is_empty() {
            let no_model_text =
                Text::from("You need at least one Model to create a Sheet").centered();
            frame.render_widget(no_model_text, centered_rect(150, 1, main_chunk));
        } else {
            let builder = ListBuilder::new(|context| {
                let model = &app.models[context.index];

                let prefix = if context.is_selected {
                    (" > ", "   ")
                } else {
                    ("", "")
                };

                let mut item = Text::from(vec![
                    Line::from(format!("{}{}", prefix.0, model.name)).bold(),
                    Line::from(format!("{}{}", prefix.1, model.description)),
                ]);

                if context.is_selected {
                    item = item.style(Style::default().add_modifier(Modifier::REVERSED));
                }

                (item, 2)
            });

            let list = ListView::new(builder, app.models.len());

            frame.render_stateful_widget(list, main_chunk, &mut app.sheet_list.state);
        }
    }

    if let CurrentScreen::Model = app.current_screen {
        if app.models.is_empty() {
            let no_model_text =
                Text::from("Add a Model to start managing your collection").centered();
            frame.render_widget(no_model_text, centered_rect(150, 1, main_chunk));
        } else {
            let models = &app.models;
            app.model_grid.update_layout(rows, cols, models.len());

            build_card_grid(
                frame,
                &app.model_grid,
                &grid,
                cols,
                rows,
                &models,
                |model, line_width| {
                    Text::from(vec![
                        Line::from(model.name.clone()),
                        Line::from("─".repeat(line_width as usize)),
                        Line::from(model.description.clone()),
                        Line::from(format!("Created at: {}", model.created_at)),
                        Line::from(format!("Updated at: {}", model.updated_at)),
                    ])
                },
            );
        }
    }

    if let CurrentScreen::ModelEditor = app.current_screen {
        let editor_layout =
            Layout::vertical([Constraint::Length(5), Constraint::Min(1)]).split(main_chunk);

        {
            let editor_upper_content = (
                app.model_editor_inputs.name_input.clone(),
                app.model_editor_inputs.description_input.clone(),
            );

            let editor_upper_tabs = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(2), Constraint::Length(2)])
                .split(editor_layout[0]);

            let editor_upper_labels = ["Name", "Description"];

            for (_, ((tab, &title), input)) in editor_upper_tabs
                .iter()
                .zip(editor_upper_labels.iter())
                .zip([editor_upper_content.0, editor_upper_content.1].iter_mut())
                .enumerate()
            {
                let selected_input_color = match (&app.model_editor_tab, title) {
                    (EditorTab::Name, "Name") => match &app.current_mode {
                        CurrentMode::Normal => (Color::Magenta, Color::Magenta),
                        CurrentMode::Editing => (Color::Magenta, Color::Green),
                    },
                    (EditorTab::Description, "Description") => match &app.current_mode {
                        CurrentMode::Normal => (Color::Magenta, Color::Magenta),
                        CurrentMode::Editing => (Color::Magenta, Color::Green),
                    },
                    _ => {
                        input.textarea.set_cursor_style(Style::default());
                        (Color::White, Color::White)
                    }
                };

                let text_layout = Layout::horizontal([
                    Constraint::Length(title.len() as u16 + 2),
                    Constraint::Length(input.char_limit as u16 + 2),
                ])
                .split(*tab);

                input
                    .textarea
                    .set_style(Style::default().fg(selected_input_color.1));

                input.textarea.set_cursor_line_style(Style::default());
                input.textarea.set_wrap_mode(WrapMode::WordOrGlyph);

                frame.render_widget(
                    Paragraph::new(format!("{title}: ")).fg(selected_input_color.0),
                    text_layout[0],
                );
                frame.render_widget(&input.textarea, text_layout[1]);
            }
        }

        {
            let editor_lower_content = (
                &app.editing_model.pages,
                &app.editing_model.components,
                &app.toolbox,
            );

            let editor_lower_tabs = Layout::default()
                .direction(Direction::Horizontal)
                .flex(Flex::SpaceEvenly)
                .constraints([
                    Constraint::Length(25),
                    Constraint::Min(25),
                    Constraint::Length(40),
                ])
                .split(editor_layout[1]);

            let editor_lower_labels = ["Pages", "Components", "Toolbox"];

            for (_, (tab, &title)) in editor_lower_tabs
                .iter()
                .zip(editor_lower_labels.iter())
                .enumerate()
            {
                let p_color = match (&app.model_editor_tab, title) {
                    (EditorTab::Pages, "Pages") => Color::Magenta,
                    (EditorTab::Components, "Components") => Color::Magenta,
                    (EditorTab::ToolBox, "Toolbox") => Color::Magenta,
                    _ => Color::White,
                };

                let tab_block = Block::bordered()
                    .border_style(p_color)
                    .title(title)
                    .title_style(p_color);

                match title {
                    "Pages" => {}
                    "Components" => {}
                    "Toolbox" => {
                        let mut items = Vec::new();
                        let line_width = tab_block.inner(*tab).width.saturating_sub(2) as usize;

                        for component in editor_lower_content.2 {
                            match component.its_type.as_str() {
                                "textbox" => {
                                    items.push(vec![
                                        Line::from(""),
                                        Line::from("Displays the entered text").centered(),
                                        Line::from(""),
                                    ]);
                                }
                                "numericbox" => {
                                    let value = 0;
                                    items.push(vec![
                                        Line::from(""),
                                        Line::from(format!("<-- <-  [ {} ]  +> ++>", value))
                                            .centered(),
                                        Line::from(""),
                                    ]);
                                }
                                "checkbox" => {
                                    items.push(vec![
                                        Line::from(""),
                                        Line::from("[ ] or [X]").centered(),
                                        Line::from(""),
                                    ]);
                                }
                                "checklist" => {
                                    items.push(vec![
                                        Line::from("[ ] checkbox 1").centered(),
                                        Line::from("[X] checkbox 2").centered(),
                                        Line::from(""),
                                    ]);
                                }
                                "slider" => {
                                    let value = 0;
                                    let value_limit = 15;
                                    let width =
                                        tab_block.inner(*tab).width.saturating_sub(6) as usize;

                                    let occupied = width * value.min(value_limit) / value_limit;
                                    items.push(vec![
                                        Line::from(value.to_string()).centered(),
                                        Line::from(vec![
                                            Span::styled(
                                                "▄".repeat(occupied),
                                                Style::default().fg(Color::White),
                                            ),
                                            Span::styled(
                                                "▄".repeat(width - occupied),
                                                Style::default().fg(Color::DarkGray),
                                            ),
                                        ])
                                        .centered(),
                                    ]);
                                }
                                _ => {}
                            }
                        }

                        let builder = ListBuilder::new(|context| {
                            let mut item_text = items[context.index].clone();
                            let component = &editor_lower_content.2[context.index];

                            let arrows = if context.is_selected {
                                (" > ", " < ")
                            } else {
                                ("", "")
                            };

                            let item_title = [
                                Line::from(format!("{}{}{}", arrows.0, component.label, arrows.1))
                                    .centered(),
                                Line::from("─".repeat(line_width)),
                            ];

                            item_text.insert(0, item_title[0].clone());
                            item_text.insert(1, item_title[1].clone());

                            let style = if context.is_selected {
                                Style::default().bg(Color::White).fg(Color::Black)
                            } else {
                                Style::default()
                            };

                            let item = Paragraph::new(Text::from(item_text.clone()))
                                .style(style)
                                .block(Block::bordered().bg(Color::Reset))
                                .wrap(Wrap {
                                    trim: (if component.its_type == "textbox" {
                                        true
                                    } else {
                                        false
                                    }),
                                });

                            (item, 7)
                        });

                        let list = ListView::new(builder, items.len());

                        frame.render_stateful_widget(
                            list,
                            tab_block.inner(*tab),
                            &mut app.toolbox_list.state,
                        );
                    }
                    _ => {}
                };
                frame.render_widget(tab_block, *tab)
            }
        }
    }

    if let CurrentScreen::Help = app.current_screen {
        let popup_block = Block::default()
            .title(Line::from("Commands").style(Style::default().fg(Color::Magenta)))
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Reset));

        let popup_area = centered_rect(50, 15, area);
        let inner = popup_block.inner(popup_area);

        let mut help_entries = vec![
            ["Command", "Shortcut", "Description"],
            ["Quit", "[\"C-q\", \"C-c\"]", "quit immediately"],
            ["Quit Menu", "[\"q\"]", "open the quit confirmation popup"],
            ["Close Popup", "[\"esc\"]", "close a popup"],
            ["Previous Tab", "[\"H\"]", "go to previous tab"],
            ["Next Tab", "[\"L\", \"tab\"]", "go to next tab"],
            ["Help", "[\"?\", \"C-h\"]", "open the help popup"],
        ];

        let contextual_help_entries: Option<Vec<[&str; 3]>> = match app.previous_screen {
            Some(CurrentScreen::Home) => Some(vec![["", "", ""]]),
            _ => None,
        };

        if let Some(vec_text) = contextual_help_entries {
            help_entries.extend(vec_text);
        }

        let rows = help_entries
            .iter()
            .skip(1)
            .map(|row| Row::new(vec![row[0], row[1], row[2]]));

        let table = Table::new(
            rows,
            [
                Constraint::Length(30),
                Constraint::Length(20),
                Constraint::Fill(1),
            ],
        )
        .header(Row::new(help_entries[0]));

        frame.render_widget(popup_block, popup_area);
        frame.render_widget(table, inner);
    }

    let key_hint_layout = Layout::default()
        .direction(Direction::Horizontal)
        .flex(Flex::Center)
        .constraints([Constraint::Max(70)])
        .split(default_layout[hints_index]);

    let global_key_hints = "[H] Previous tab | [L] or [TAB] Next tab | [q] Quit | [?] Help";

    frame.render_widget(
        Paragraph::new(global_key_hints)
            .block(Block::bordered())
            .centered()
            .style(Color::Yellow),
        key_hint_layout[0],
    );

    if let CurrentScreen::Exiting = app.current_screen {
        clear_frame(frame);
        render_dialog(frame, main_chunk, "Quit?", |line_width| {
            Text::from(vec![
                Line::from("Would you like to quit the app?"),
                Line::from("─".repeat(line_width as usize)),
                Line::from(""),
                Line::from("[Y] Yes    [N] No"),
            ])
        });
    }

    match (&app.screen_layout, &app.current_screen) {
        (ScreenLayout::Dialog(DialogType::Enter), CurrentScreen::Model) => {
            render_dialog(frame, main_chunk, "Create?", |line_width| {
                Text::from(vec![
                    Line::from("Proceed to Model creation menu?"),
                    Line::from("─".repeat(line_width as usize)),
                    Line::from(""),
                    Line::from("[Y] Yes    [N] No"),
                ])
            });
        }
        (ScreenLayout::Dialog(DialogType::Exit), CurrentScreen::ModelEditor) => {
            clear_frame(frame);
            render_dialog(frame, main_chunk, "Abandon?", |line_width| {
                Text::from(vec![
                    Line::from("Abandon current creation?"),
                    Line::from("─".repeat(line_width as usize)),
                    Line::from(""),
                    Line::from("[Y] Yes    [N] No"),
                ])
            });
        }
        _ => {}
    }
}

fn clear_frame(frame: &mut Frame) {
    frame.render_widget(Clear, frame.area());
}

fn centered_rect(x: u16, y: u16, r: Rect) -> Rect {
    r.centered(Constraint::Percentage(x), Constraint::Length(y))
}

fn grid(rows: usize, cols: usize, area: Rect) -> Vec<Vec<Rect>> {
    let rows = Layout::vertical(vec![Constraint::Fill(1); rows]).split(area);

    rows.iter()
        .map(|row| {
            Layout::horizontal(vec![Constraint::Fill(1); cols])
                .split(*row)
                .to_vec()
        })
        .collect()
}

fn render_card(area: Rect, frame: &mut Frame, selected: bool, card_text: Text) {
    let color = match selected {
        true => Color::Magenta,
        _ => Color::White,
    };

    let card_block = Block::bordered().style(Style::default().fg(color));
    let card_inner = card_block.inner(area);

    frame.render_widget(
        Paragraph::new(card_text).style(Style::default().fg(color)),
        card_inner,
    );
    frame.render_widget(card_block, area);
}

fn build_card_grid<T>(
    frame: &mut Frame,
    screen_grid: &GridState,
    grid: &[Vec<Rect>],
    cols: usize,
    rows: usize,
    cards: &[T],
    card_text: impl Fn(&T, u16) -> Text<'static>,
) {
    let first_index = screen_grid.scroll_row * cols;

    for row in 0..rows {
        for col in 0..cols {
            let index = first_index + row * cols + col;

            if let Some(card) = cards.get(index) {
                let selected = index == screen_grid.selected;
                let line_width = grid[row][col].width.saturating_sub(2);

                render_card(grid[row][col], frame, selected, card_text(card, line_width));
            }
        }
    }
}

fn render_dialog(
    frame: &mut Frame,
    area: Rect,
    dialog_title: &str,
    dialog_text: impl Fn(u16) -> Text<'static>,
) {
    let popup_block = Block::default()
        .title(dialog_title)
        .borders(Borders::ALL)
        .style(Style::default().bg(Color::Reset));

    let popup_area = centered_rect(52, 8, area);
    let line_width = popup_area.width.saturating_sub(2);

    let dialog_paragraph = Paragraph::new(dialog_text(line_width))
        .style(Style::default().fg(Color::Blue))
        .alignment(Alignment::Center)
        .block(popup_block)
        .wrap(Wrap { trim: false });

    frame.render_widget(Clear, popup_area);
    frame.render_widget(dialog_paragraph, popup_area);
}
