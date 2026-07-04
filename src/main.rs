use color_eyre::eyre::Result;
use naked_eagle::app::App;
use ratatui::DefaultTerminal;

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let mut app: App = App::new();
    let result = run(terminal, &mut app);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.quit {
        terminal.draw(|frame| naked_eagle::flows::render(frame, app))?;
        naked_eagle::flows::update(app)?;
    }

    Ok(())
}
