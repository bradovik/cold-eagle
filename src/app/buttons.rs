use ratatui::style::Color;

pub struct Button {
    pub icon: Option<&'static str>,
    pub text: &'static str,
    pub color: Color,
}

pub struct ButtonsState {
    pub list: Vec<Button>,
    pub focus: usize,
}
impl ButtonsState {
    pub fn next(&mut self) {
        self.focus = (self.focus + 1) % self.list.len();
    }
    pub fn previous(&mut self) {
        if self.focus == 0 {
            self.focus = self.list.len() - 1;
        } else {
            self.focus -= 1;
        }
    }
}
