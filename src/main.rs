use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};

use aechmeas_wangle::{
    app::{
        App, CurrentScreen,
        DialogType::{self},
        EditorTab, GridState, ScreenMode,
    },
    db,
    ui::ui,
};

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
                    CurrentScreen::Model => match app.screen_mode {
                        ScreenMode::Dialog(DialogType::Enter) => match key.code {
                            KeyCode::Char('y') => {
                                app.set_screen(CurrentScreen::ModelEditor)?;
                                app.screen_mode = ScreenMode::Editing;
                            }
                            KeyCode::Char('n') => {
                                app.screen_mode = ScreenMode::Normal;
                            }
                            _ => {}
                        },
                        ScreenMode::Normal => match key.code {
                            KeyCode::Char('a') => {
                                app.screen_mode = ScreenMode::Dialog(DialogType::Enter);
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
                    CurrentScreen::ModelEditor => match app.screen_mode {
                        ScreenMode::Dialog(DialogType::Exit) => match key.code {
                            KeyCode::Char('y') => {
                                app.set_screen(CurrentScreen::Model)?;
                                app.screen_mode = ScreenMode::Normal;
                            }
                            KeyCode::Char('n') => {
                                app.screen_mode = ScreenMode::Editing;
                            }
                            _ => {}
                        },
                        ScreenMode::Editing => match key.code {
                            KeyCode::Char('c') => {
                                app.screen_mode = ScreenMode::Dialog(DialogType::Exit);
                            }
                            _ => {
                                if let Some(screen) = handle_global_keys(key) {
                                    app.set_screen(screen)?;
                                } else if let Some(tab) =
                                    handle_editor_navigation(key, app.model_editor_tab)
                                {
                                    app.set_editor_tab(tab);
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
