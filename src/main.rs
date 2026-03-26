mod api;
mod game;
mod ui;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{error::Error, io};
use game::Game;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let word = match api::fetch_todays_word().await {
        Ok(w) => w,
        Err(_) => "RUSTY".to_string(),
    };

    let mut game = Game::new(word);

    let res = run_app(&mut terminal, &mut game);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>, game: &mut Game) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, game))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Esc => {
                    break;
                }
                KeyCode::Char(c) => {
                    if c.is_ascii_alphabetic() {
                        game.enter_char(c);
                    }
                }
                KeyCode::Backspace => {
                    game.delete_char();
                }
                KeyCode::Enter => {
                    game.submit_guess();
                }
                _ => {}
            }
        }
    }
    Ok(())
}
