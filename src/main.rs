use color_eyre::eyre::Result;
use naked_eagle::{app::App, screens};
use ratatui::{
    DefaultTerminal,
    crossterm::{
        event::{DisableMouseCapture, EnableMouseCapture},
        execute,
    },
};
use std::io::stdout;

fn main() -> Result<()> {
    color_eyre::install()?;
    execute!(stdout(), EnableMouseCapture)?;
    let terminal = ratatui::init();
    let mut app: App = App::new();
    let result = run(terminal, &mut app);
    execute!(stdout(), DisableMouseCapture)?;
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.quit {
        terminal.draw(|frame| screens::render(frame, app))?;
        screens::update(app)?;
    }

    Ok(())
}
