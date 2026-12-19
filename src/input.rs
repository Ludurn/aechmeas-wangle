use ratatui_textarea::TextArea;

#[derive(Clone, Copy, PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
}

#[derive(Clone)]
pub struct TextInput {
    pub textarea: TextArea<'static>,
    pub input_mode: InputMode,
    pub char_limit: usize,
}

impl TextInput {
    pub fn new(char_limit: usize) -> Self {
        Self {
            textarea: TextArea::default(),
            input_mode: InputMode::Normal,
            char_limit,
        }
    }
}
