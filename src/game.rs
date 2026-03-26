#[derive(Copy, Clone, PartialEq, Debug)]
pub enum LetterState {
    Correct,
    Misplaced,
    Wrong,
    Unknown,
}

pub struct Guess {
    pub word: String,
    pub states: Vec<LetterState>,
}

pub enum GameStatus {
    Playing,
    Won,
    Lost,
}

pub struct Game {
    pub target_word: String,
    pub guesses: Vec<Guess>,
    pub current_guess: String,
    pub status: GameStatus,
    pub keyboard_state: std::collections::HashMap<char, LetterState>,
}

impl Game {
    pub fn new(target: String) -> Self {
        Self {
            target_word: target.to_uppercase(),
            guesses: Vec::new(),
            current_guess: String::new(),
            status: GameStatus::Playing,
            keyboard_state: std::collections::HashMap::new(),
        }
    }

    pub fn enter_char(&mut self, c: char) {
        if matches!(self.status, GameStatus::Playing) && self.current_guess.len() < 5 {
            self.current_guess.push(c.to_ascii_uppercase());
        }
    }

    pub fn delete_char(&mut self) {
        if matches!(self.status, GameStatus::Playing) {
            self.current_guess.pop();
        }
    }

    pub fn submit_guess(&mut self) {
        if self.current_guess.len() != 5 || !matches!(self.status, GameStatus::Playing) {
            return;
        }

        let mut states = vec![LetterState::Wrong; 5];
        let mut target_chars: Vec<char> = self.target_word.chars().collect();
        let guess_chars: Vec<char> = self.current_guess.chars().collect();

        // First pass: mark correct letters
        for i in 0..5 {
            if guess_chars[i] == target_chars[i] {
                states[i] = LetterState::Correct;
                target_chars[i] = '_'; 
            }
        }

        // Second pass: mark misplaced letters
        for i in 0..5 {
            if states[i] == LetterState::Wrong {
                if let Some(pos) = target_chars.iter().position(|&x| x == guess_chars[i]) {
                    states[i] = LetterState::Misplaced;
                    target_chars[pos] = '_';
                }
            }
        }

        // Update keyboard state
        for i in 0..5 {
            let ch = guess_chars[i];
            let current_state = self.keyboard_state.get(&ch).unwrap_or(&LetterState::Unknown);
            let new_state = match (&states[i], current_state) {
                (LetterState::Correct, _) => LetterState::Correct,
                (LetterState::Misplaced, LetterState::Correct) => LetterState::Correct,
                (LetterState::Misplaced, _) => LetterState::Misplaced,
                (LetterState::Wrong, LetterState::Unknown) => LetterState::Wrong,
                (_, state) => *state, 
            };
            self.keyboard_state.insert(ch, new_state);
        }

        self.guesses.push(Guess {
            word: self.current_guess.clone(),
            states,
        });
        
        if self.current_guess == self.target_word {
            self.status = GameStatus::Won;
        } else if self.guesses.len() >= 6 {
            self.status = GameStatus::Lost;
        }
        
        self.current_guess.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correct_guess() {
        let mut game = Game::new("apple".to_string());
        for c in "apple".chars() {
            game.enter_char(c);
        }
        game.submit_guess();

        assert!(matches!(game.status, GameStatus::Won));
        assert_eq!(game.guesses[0].states, vec![
            LetterState::Correct,
            LetterState::Correct,
            LetterState::Correct,
            LetterState::Correct,
            LetterState::Correct,
        ]);
    }

    #[test]
    fn test_misplaced_guess() {
        let mut game = Game::new("apple".to_string());
        for c in "paper".chars() {
            game.enter_char(c);
        }
        game.submit_guess();

        assert_eq!(game.guesses[0].states, vec![
            LetterState::Misplaced, 
            LetterState::Misplaced, 
            LetterState::Correct, 
            LetterState::Misplaced, 
            LetterState::Wrong, 
        ]);
        assert!(matches!(game.status, GameStatus::Playing));
    }
}
