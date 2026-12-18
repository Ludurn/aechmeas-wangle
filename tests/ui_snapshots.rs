#[cfg(test)]
mod tests {

    use aechmeas_wangle::{
        app::{App, CurrentScreen},
        ui::ui,
    };

    use insta::assert_snapshot;
    use ratatui::{Terminal, backend::TestBackend};

    const TERMINAL_WIDTH: u16 = 80;
    const TERMINAL_HEIGHT: u16 = 24;

    fn create_test_app(screen: CurrentScreen) -> App {
        let connection =
            aechmeas_wangle::db::open_in_memory().expect("failed to open test database");

        let mut app = App::new(connection);
        app.set_screen(screen).expect("failed to initiliaze screen");

        app
    }

    fn assert_screen_snapshot(name: &str, app: &mut App) {
        let backend = TestBackend::new(TERMINAL_WIDTH, TERMINAL_HEIGHT);

        let mut terminal = Terminal::new(backend).expect("failed to create test terminal");

        terminal
            .draw(|frame| ui(frame, app))
            .expect("failed to render UI");

        assert_snapshot!(name, terminal.backend());
    }

    #[test]
    fn home_screen() {
        let mut app = create_test_app(CurrentScreen::Home);

        assert_screen_snapshot("home_screen", &mut app);
    }

    #[test]
    fn new_sheet_screen() {
        let mut app = create_test_app(CurrentScreen::NewSheet);

        assert_screen_snapshot("new_sheet_screen", &mut app);
    }

    #[test]
    fn model_screen() {
        let mut app = create_test_app(CurrentScreen::Model);

        assert_screen_snapshot("model_screen", &mut app);
    }

    #[test]
    fn model_editor_screen() {
        let mut app = create_test_app(CurrentScreen::ModelEditor);

        assert_screen_snapshot("model_editor_screen", &mut app);
    }

    #[test]
    fn help_screen() {
        let mut app = create_test_app(CurrentScreen::Help);

        assert_screen_snapshot("help_screen", &mut app);
    }

    #[test]
    fn exiting_screen() {
        let mut app = create_test_app(CurrentScreen::Exiting);

        assert_screen_snapshot("exiting_screen", &mut app);
    }
}
