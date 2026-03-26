use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style, Modifier},
    widgets::{Block, Borders, Paragraph, Cell, Row, Table},
    Frame,
};
use crate::game::{Game, GameStatus, LetterState};

pub fn draw(f: &mut Frame, game: &Game) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), 
            Constraint::Length(14), 
            Constraint::Length(6),  
            Constraint::Min(0),
        ])
        .margin(2)
        .split(f.area());

    let title = Paragraph::new("WORDLE TUI")
        .style(Style::default().add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    let mut rows = Vec::new();
    for i in 0..6 {
        let mut cells = Vec::new();
        if i < game.guesses.len() {
            let guess = &game.guesses[i];
            for j in 0..5 {
                let ch = guess.word.chars().nth(j).unwrap();
                let state = &guess.states[j];
                let bg_color = match state {
                    LetterState::Correct => Color::Green,
                    LetterState::Misplaced => Color::Yellow,
                    LetterState::Wrong => Color::DarkGray,
                    _ => Color::Reset,
                };
                cells.push(Cell::from(format!(" {} ", ch)).style(Style::default().fg(Color::White).bg(bg_color)));
            }
        } else if i == game.guesses.len() {
            for j in 0..5 {
                let ch = game.current_guess.chars().nth(j).unwrap_or(' ');
                cells.push(Cell::from(format!(" {} ", ch)).style(Style::default().fg(Color::White)));
            }
        } else {
            for _ in 0..5 {
                cells.push(Cell::from("   ").style(Style::default()));
            }
        }
        rows.push(Row::new(cells).height(1).bottom_margin(1));
    }
    
    let board_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Length(25), 
            Constraint::Percentage(40),
        ])
        .split(chunks[1]);
        
    let table = Table::new(rows, [ Constraint::Length(3), Constraint::Length(3), Constraint::Length(3), Constraint::Length(3), Constraint::Length(3)])
        .block(Block::default().borders(Borders::NONE))
        .column_spacing(1);
    
    f.render_widget(table, board_layout[1]);

    let msg = match game.status {
        GameStatus::Playing => String::from("Type a 5-letter word and press Enter."),
        GameStatus::Won => format!("You won! The word was {}. Press Esc to quit.", game.target_word),
        GameStatus::Lost => format!("Game Over! The word was {}. Press Esc to quit.", game.target_word),
    };
    
    let msg_widget = Paragraph::new(msg)
        .alignment(Alignment::Center);
    f.render_widget(msg_widget, chunks[2]);
}
