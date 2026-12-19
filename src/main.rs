use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use aechmeas_wangle::{
    app::{
        App, CurrentMode, CurrentScreen,
        DialogType::{self},
        EditorTab, GridState, ScreenLayout,
    },
    db,
    input::{InputMode, TextInput},
    ui::ui,
};
use ratatui_textarea::CursorMove;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let con = db::open("app.db").expect("Failed to open and migrate database");

    println!("Database connected");

    ratatui::run(|terminal| {
        let mut app = App::new(con);
        loop {
            terminal.draw(|frame| ui(frame, &mut app))?;
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Release {
                    continue;
                }

                match (key.code, key.modifiers) {
                    (KeyCode::Char('q'), KeyModifiers::CONTROL) => break Ok(()),
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => break Ok(()),
                    _ => {}
                }

                match app.current_screen {
                    CurrentScreen::Home => {
                        if let Some(screen) = handle_global_keys(key)
                            .or_else(|| handle_menu_navigation(key, app.current_screen))
                        {
                            app.set_screen(screen)?;
                        } else {
                            handle_grid_navigation(key, &mut app.home_grid);
                        }
                    }
                    CurrentScreen::NewSheet => {
                        if let Some(screen) = handle_global_keys(key)
                            .or_else(|| handle_menu_navigation(key, app.current_screen))
                        {
                            app.set_screen(screen)?;
                        } else {
                            match key.code {
                                KeyCode::Char('j') => app.sheet_list.state.next(),
                                KeyCode::Char('k') => app.sheet_list.state.previous(),
                                _ => {}
                            }
                        }
                    }
                    CurrentScreen::Model => match app.screen_layout {
                        ScreenLayout::Dialog(DialogType::Enter) => match key.code {
                            KeyCode::Char('y') => {
                                app.set_screen(CurrentScreen::ModelEditor)?;
                                app.screen_layout = ScreenLayout::Editor;
                            }
                            KeyCode::Char('n') => {
                                app.screen_layout = ScreenLayout::Normal;
                            }
                            _ => {}
                        },
                        ScreenLayout::Normal => match key.code {
                            KeyCode::Char('a') => {
                                app.screen_layout = ScreenLayout::Dialog(DialogType::Enter);
                            }
                            _ => {
                                if let Some(screen) = handle_global_keys(key)
                                    .or_else(|| handle_menu_navigation(key, app.current_screen))
                                {
                                    app.set_screen(screen)?;
                                } else {
                                    handle_grid_navigation(key, &mut app.model_grid);
                                }
                            }
                        },
                        _ => {}
                    },
                    CurrentScreen::ModelEditor => match app.screen_layout {
                        ScreenLayout::Dialog(DialogType::Exit) => match key.code {
                            KeyCode::Char('y') => {
                                app.set_screen(CurrentScreen::Model)?;
                                app.screen_layout = ScreenLayout::Normal;
                            }
                            KeyCode::Char('n') => {
                                app.screen_layout = ScreenLayout::Editor;
                            }
                            _ => {}
                        },
                        ScreenLayout::Editor => match key.code {
                            KeyCode::Char('c') if app.current_mode == CurrentMode::Normal => {
                                app.screen_layout = ScreenLayout::Dialog(DialogType::Exit);
                            }
                            _ => {
                                if let Some(screen) = handle_global_keys(key)
                                    && app.current_mode == CurrentMode::Normal
                                {
                                    app.set_screen(screen)?;
                                } else if let Some(tab) =
                                    handle_editor_navigation(key, app.model_editor_tab)
                                    && app.current_mode == CurrentMode::Normal
                                {
                                    app.set_editor_tab(tab);
                                } else if app.model_editor_tab == EditorTab::Name {
                                    handle_text_input(
                                        key,
                                        &mut app.model_editor_inputs.name_input,
                                        &mut app.current_mode,
                                    )?;
                                } else if app.model_editor_tab == EditorTab::Description {
                                    handle_text_input(
                                        key,
                                        &mut app.model_editor_inputs.description_input,
                                        &mut app.current_mode,
                                    )?;
                                } else if app.model_editor_tab == EditorTab::ToolBox {
                                    match key.code {
                                        KeyCode::Char('j') => app.toolbox_list.state.next(),
                                        KeyCode::Char('k') => app.toolbox_list.state.previous(),
                                        _ => {}
                                    }

                                    app.toolbox_list.last_selected =
                                        app.toolbox_list.state.selected;
                                }
                            }
                        },
                        _ => {}
                    },
                    CurrentScreen::Help => match key.code {
                        KeyCode::Esc => app.go_back(),
                        _ => {}
                    },
                    CurrentScreen::Exiting => match key.code {
                        KeyCode::Char('y') => break Ok(()),
                        KeyCode::Char('n') => app.go_back(),
                        KeyCode::Esc => app.go_back(),
                        _ => {}
                    },
                }
            }
        }
    })
}

fn handle_global_keys(key: KeyEvent) -> Option<CurrentScreen> {
    match (key.code, key.modifiers) {
        (KeyCode::Char('h'), KeyModifiers::CONTROL) => return Some(CurrentScreen::Help),
        _ => {}
    }

    match key.code {
        KeyCode::Char('q') => Some(CurrentScreen::Exiting),
        KeyCode::Char('?') => Some(CurrentScreen::Help),
        _ => None,
    }
}

fn handle_menu_navigation(key: KeyEvent, current_screen: CurrentScreen) -> Option<CurrentScreen> {
    match key.code {
        KeyCode::Char('L') | KeyCode::Tab => Some(CurrentScreen::next(current_screen)),
        KeyCode::Char('H') => Some(CurrentScreen::previous(current_screen)),
        _ => None,
    }
}

fn handle_editor_navigation(key: KeyEvent, current_tab: EditorTab) -> Option<EditorTab> {
    match key.code {
        KeyCode::Char('L') | KeyCode::Tab => Some(EditorTab::next(current_tab)),
        KeyCode::Char('H') => Some(EditorTab::previous(current_tab)),
        _ => None,
    }
}

fn handle_grid_navigation(key: KeyEvent, view: &mut GridState) {
    match key.code {
        KeyCode::Char('k') => view.up(),
        KeyCode::Char('j') => view.down(),
        KeyCode::Char('h') => view.left(),
        KeyCode::Char('l') => view.right(),
        _ => {}
    }
}

fn handle_text_input(
    key: KeyEvent,
    input: &mut TextInput,
    mode: &mut CurrentMode,
) -> std::io::Result<()> {
    match input.input_mode {
        InputMode::Normal => match key.code {
            KeyCode::Char('e') => {
                *mode = CurrentMode::Editing;
                input.input_mode = InputMode::Editing;
            }
            KeyCode::Char('h') => {
                input.textarea.move_cursor(CursorMove::Back);
            }
            KeyCode::Char('j') => {
                input.textarea.move_cursor(CursorMove::Down);
            }
            KeyCode::Char('k') => {
                input.textarea.move_cursor(CursorMove::Up);
            }
            KeyCode::Char('l') => {
                input.textarea.move_cursor(CursorMove::Forward);
            }
            _ => {}
        },
        InputMode::Editing if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Left => {
                input.textarea.move_cursor(CursorMove::Back);
            }
            KeyCode::Right => {
                input.textarea.move_cursor(CursorMove::Forward);
            }
            KeyCode::Char(_) => {
                if input.textarea.clone().lines().join("\n").len() <= input.char_limit {
                    input.textarea.input(key);
                }
            }
            KeyCode::Backspace => {
                input.textarea.delete_char();
            }
            KeyCode::Esc => {
                *mode = CurrentMode::Normal;
                input.input_mode = InputMode::Normal;
            }
            _ => {}
        },
        _ => {}
    }

    Ok(())
}
