use naked_eagle::prelude::*;

use std::io::stdout;
use ratatui::{DefaultTerminal, crossterm::{event::{DisableMouseCapture, EnableMouseCapture}, execute}};

fn main() -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    execute!(stdout(), EnableMouseCapture)?;

    let mut app = App::new();
    let result = run(terminal, &mut app);

    ratatui::restore();
    execute!(stdout(), DisableMouseCapture)?;

    result
}

fn run(mut terminal: DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.quit {
        terminal.draw(|frame| naked_eagle::flows::render(frame, app))?;
        naked_eagle::flows::update(app)?;
    }

    Ok(())
}
