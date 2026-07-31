use color_eyre::eyre::Result;
use naked_eagle::app::App;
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
        terminal.draw(|frame| naked_eagle::routes::render(frame, app))?;
        naked_eagle::routes::update(app)?;
    }

    Ok(())
}
