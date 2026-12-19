use rusqlite::Connection;

use crate::{
    db::{
        components::{self, Component, PageComponent},
        models::{self, Model},
        pages::Page,
    },
    input::TextInput,
};

#[derive(Clone, Copy, PartialEq)]
pub enum CurrentScreen {
    Home,
    NewSheet,
    Model,
    ModelEditor,
    Help,
    Exiting,
}

#[derive(Clone, Copy, PartialEq)]
pub enum EditorTab {
    Name,
    Description,
    Pages,
    Components,
    ToolBox,
}

#[derive(PartialEq)]
pub enum DialogType {
    Enter,
    Exit,
    Add,
    Remove,
}

#[derive(PartialEq)]
pub enum ScreenLayout {
    Normal,
    Editor,
    Dialog(DialogType),
}

#[derive(PartialEq)]
pub enum CurrentMode {
    Normal,
    Editing,
}

pub struct GridState {
    pub visible_rows: usize,
    pub visible_cols: usize,
    pub selected: usize,
    pub scroll_row: usize,
    pub total_items: usize,
}

#[derive(Default)]
pub struct ListController {
    pub state: tui_widget_list::ListState,
    pub last_selected: Option<usize>,
}

pub struct ModelEditorInputs {
    pub name_input: TextInput,
    pub description_input: TextInput,
}

pub struct SheetModel {
    pub name: String,
    pub description: String,
    pub pages: Vec<Page>,
    pub components: Vec<PageComponent>,
    pub created_at: String,
    pub updated_at: String,
    pub last_access: String,
}

pub struct App {
    connection: Connection,
    pub current_screen: CurrentScreen,
    pub previous_screen: Option<CurrentScreen>,
    pub model_editor_tab: EditorTab,
    pub screen_layout: ScreenLayout,
    pub current_mode: CurrentMode,
    pub home_grid: GridState,
    pub model_grid: GridState,
    pub sheet_list: ListController,
    pub toolbox_list: ListController,
    pub model_editor_inputs: ModelEditorInputs,
    pub models: Vec<Model>,
    pub toolbox: Vec<Component>,
    pub editing_model: SheetModel,
}

impl App {
    pub fn new(connection: Connection) -> App {
        App {
            connection,
            current_screen: CurrentScreen::Home,
            previous_screen: None,
            screen_layout: ScreenLayout::Normal,
            current_mode: CurrentMode::Normal,
            model_editor_tab: EditorTab::Name,
            home_grid: GridState::default(),
            model_grid: GridState::default(),
            sheet_list: ListController::default(),
            toolbox_list: ListController::default(),
            model_editor_inputs: ModelEditorInputs::default(),
            models: Vec::new(),
            toolbox: Vec::new(),
            editing_model: SheetModel::new(),
        }
    }

    pub fn set_screen(&mut self, next: CurrentScreen) -> rusqlite::Result<()> {
        if next == CurrentScreen::NewSheet {
            self.load_models()?;
            self.sheet_list.state.select(if self.models.is_empty() {
                None
            } else {
                Some(0)
            });
        } else if next == CurrentScreen::ModelEditor {
            self.load_toolbox()?;
        }

        self.previous_screen = Some(self.current_screen);
        self.current_screen = next;

        Ok(())
    }

    pub fn go_back(&mut self) {
        if let Some(screen) = self.previous_screen.take() {
            self.current_screen = screen;
        }
    }

    pub fn set_editor_tab(&mut self, next: EditorTab) {
        let toolbox_list = &mut self.toolbox_list;

        if next == EditorTab::ToolBox {
            toolbox_list.state.selected = if toolbox_list.last_selected != None {
                toolbox_list.last_selected
            } else {
                Some(0)
            };
        } else {
            toolbox_list.state.selected = None;
        }

        self.model_editor_tab = next;
    }

    pub fn load_models(&mut self) -> rusqlite::Result<()> {
        self.models = models::get_all(&self.connection)?;
        Ok(())
    }

    pub fn load_toolbox(&mut self) -> rusqlite::Result<()> {
        self.toolbox = components::get_all_default(&self.connection)?;
        Ok(())
    }
}

impl CurrentScreen {
    pub fn next(self) -> Self {
        match self {
            CurrentScreen::Home => CurrentScreen::NewSheet,
            CurrentScreen::NewSheet => CurrentScreen::Model,
            CurrentScreen::Model => CurrentScreen::Home,
            CurrentScreen::ModelEditor => CurrentScreen::Model,
            _ => CurrentScreen::Exiting,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            CurrentScreen::Home => CurrentScreen::Model,
            CurrentScreen::NewSheet => CurrentScreen::Home,
            CurrentScreen::Model => CurrentScreen::NewSheet,
            CurrentScreen::ModelEditor => CurrentScreen::Model,
            _ => CurrentScreen::Exiting,
        }
    }
}

impl GridState {
    pub fn new() -> GridState {
        GridState {
            visible_rows: 0,
            visible_cols: 0,
            selected: 0,
            scroll_row: 0,
            total_items: 0,
        }
    }

    pub fn update_layout(&mut self, visible_rows: usize, visible_cols: usize, total_items: usize) {
        self.visible_rows = visible_rows;
        self.visible_cols = visible_cols;
        self.total_items = total_items;

        if total_items == 0 {
            self.selected = 0;
            self.scroll_row = 0;
        } else {
            self.selected = self.selected.min(total_items - 1);
            self.ensure_selected_is_visible();
        }
    }

    fn ensure_selected_is_visible(&mut self) {
        if self.visible_cols == 0 || self.visible_rows == 0 {
            return;
        }

        let selected_row = self.selected / self.visible_cols;
        let last_visible_row = self.scroll_row + self.visible_rows.saturating_sub(1);

        if selected_row < self.scroll_row {
            self.scroll_row = selected_row;
        } else if selected_row > last_visible_row {
            self.scroll_row = selected_row - self.visible_rows + 1;
        }
    }

    pub fn up(&mut self) {
        if self.visible_cols > 0 && self.selected >= self.visible_cols {
            self.selected -= self.visible_cols;
            self.ensure_selected_is_visible();
        }
    }

    pub fn down(&mut self) {
        if self.total_items == 0 || self.visible_cols == 0 {
            return;
        }

        let next = self.selected + self.visible_cols;
        let last = self.total_items - 1;

        if next <= last {
            self.selected = next;
        } else if self.selected % self.visible_cols > last % self.visible_cols {
            self.selected = last;
        }

        self.ensure_selected_is_visible();
    }

    pub fn left(&mut self) {
        if self.visible_cols > 0 && self.selected % self.visible_cols > 0 {
            self.selected -= 1;
        }
    }

    pub fn right(&mut self) {
        if self.visible_cols == 0 {
            return;
        }

        let next = self.selected + 1;

        if next % self.visible_cols != 0 && next < self.total_items {
            self.selected = next;
        }
    }
}

impl Default for GridState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorTab {
    pub fn next(self) -> Self {
        match self {
            EditorTab::Name => EditorTab::Description,
            EditorTab::Description => EditorTab::Pages,
            EditorTab::Pages => EditorTab::Components,
            EditorTab::Components => EditorTab::ToolBox,
            EditorTab::ToolBox => EditorTab::Name,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            EditorTab::Name => EditorTab::ToolBox,
            EditorTab::ToolBox => EditorTab::Components,
            EditorTab::Components => EditorTab::Pages,
            EditorTab::Pages => EditorTab::Description,
            EditorTab::Description => EditorTab::Name,
        }
    }
}

impl SheetModel {
    pub fn new() -> Self {
        SheetModel {
            name: String::new(),
            description: String::new(),
            pages: Vec::new(),
            components: Vec::new(),
            created_at: String::new(),
            updated_at: String::new(),
            last_access: String::new(),
        }
    }
}

impl Default for ModelEditorInputs {
    fn default() -> Self {
        ModelEditorInputs {
            name_input: TextInput::new(30),
            description_input: TextInput::new(180),
        }
    }
}
