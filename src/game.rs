use std::{collections::VecDeque, ops::Range};

use rand::{Rng, RngExt, rngs::ThreadRng};

use crate::{
    direction::Direction,
    game::GameEndReason::{Lose, Win},
    util::Position,
};

use crate::util::wrap_around_once;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snake {
    position: Position,
    direction: Option<Direction>,
    pub length: u32,
    pub cells: VecDeque<Position>,
}
impl Snake {
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn direction(&self) -> Option<Direction> {
        self.direction
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub snake: Snake,
    size: Position,
    apple_position: Position,
    pub rng: ThreadRng,
    pub wrap_around: bool,
    pub grace_period: u32,
    current_grace_period: u32,
    buffered_input: VecDeque<Direction>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub enum CellState {
    #[default]
    Empty,
    Snake {
        index: u32,
    },
    SnakeHead,
    Apple,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GameEndState {
    Continue,
    End(GameEndReason),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GameEndReason {
    Win,
    Lose,
}

impl From<GameEndReason> for GameEndState {
    fn from(val: GameEndReason) -> Self {
        GameEndState::End(val)
    }
}

impl Game {
    pub fn random_apple_position(&mut self) -> Option<Position> {
        let empty_cells: Vec<_> = self
            .cells()
            .filter(|x| x.1 == CellState::Empty)
            .map(|x| x.0)
            .collect();
        if empty_cells.is_empty() {
            return None;
        }
        self.apple_position = empty_cells[self.rng.random_range(0..empty_cells.len())];
        Some(self.apple_position)
    }

    pub fn new(game_size: Position, wrap_around: bool, grace_period: u32) -> Game {
        let mut game = Game {
            size: game_size,
            snake: Snake {
                position: Position::new(game_size.x / 2, game_size.y / 2),
                direction: None,
                length: 1,
                cells: VecDeque::new(),
            },
            apple_position: Position::default(),
            rng: rand::rng(),
            wrap_around,
            grace_period,
            current_grace_period: grace_period,
            buffered_input: VecDeque::<Direction>::new(),
        };
        game.random_apple_position();
        game
    }

    pub fn size(&self) -> Position {
        self.size
    }
    pub fn apple_position(&self) -> Position {
        self.apple_position
    }

    pub fn get_game_end_state(&self) -> GameEndState {
        if !(0..self.size.x).contains(&self.snake.position.x)
            || !(0..self.size.y).contains(&self.snake.position.y)
            || self
                .snake
                .cells
                .iter()
                .rev()
                .skip(1)
                .any(|pos| *pos == self.snake.position)
        {
            return Lose.into();
        }
        if self.snake.cells.len() >= (self.size.x * self.size.y) as usize - 1 {
            return Win.into();
        }
        GameEndState::Continue
    }

    pub fn step(&mut self) -> GameEndState {
        let state = self.get_game_end_state();
        if let GameEndState::End { .. } = state {
            return state;
        }

        // turn to new direction from input buffer
        let turn_direction = self.buffered_input.pop_front();
        if let Some(turn_dir) = turn_direction {
            self.snake.direction = Some(turn_dir);
        }

        let Some(direction) = self.snake.direction else {
            return state;
        };

        let old_position = self.snake.position;
        self.snake.position = self.snake.position.add_direction(&direction);

        if self.wrap_around {
            self.snake.position.x = wrap_around_once(self.snake.position.x, 0..self.size.x);
            self.snake.position.y = wrap_around_once(self.snake.position.y, 0..self.size.y);
        }

        let state = self.get_game_end_state();
        // if we're about to lose, give the player a grace period to turn, unless the player just
        // turned into the danger
        if matches!(state, GameEndState::End(Lose)) && turn_direction.is_none() {
            if self.current_grace_period > 0 {
                self.snake.position = old_position;
                self.current_grace_period -= 1;
                return GameEndState::Continue;
            }
        } else {
            self.current_grace_period = self.grace_period;
        }

        self.snake.cells.push_front(old_position);

        if self.snake.position == self.apple_position {
            self.snake.length += 1;
            self.random_apple_position();
        }

        // >= not > because the head is not in the list of cells
        if self.snake.cells.len() >= self.snake.length as usize {
            self.snake.cells.pop_back();
        }

        self.get_game_end_state()
    }

    pub fn buffer_input(&mut self, dir: Direction) -> bool {
        // buffer max 3 inputs at a time
        if self.buffered_input.len() <= 2 {
            if let Some(current_dir) = self.buffered_input.back().copied().or(self.snake.direction)
                && dir.eq_axis(current_dir)
            // can only turn 90° at a time
            {
                return false;
            }
            self.buffered_input.push_back(dir); // add to queue
            return true;
        }
        false
    }

    pub fn cell(&self, pos: Position) -> CellState {
        if self.snake.position == pos {
            return CellState::SnakeHead;
        }
        if let Some(index) = self.snake.cells.iter().position(|p| *p == pos) {
            return CellState::Snake {
                index: index as u32,
            };
        }
        if self.apple_position() == pos {
            return CellState::Apple;
        }
        CellState::Empty
    }

    pub fn cells(&self) -> CellIterator<'_> {
        CellIterator {
            game: self,
            position: Position::new(0, 0),
        }
    }
}

pub struct CellIterator<'a> {
    position: Position,
    game: &'a Game,
}

impl Iterator for CellIterator<'_> {
    type Item = (Position, CellState);

    fn next(&mut self) -> Option<Self::Item> {
        if self.position.x >= self.game.size.x {
            // loop back to start of row
            self.position.x = 0;
            self.position.y += 1;
        }
        if self.position.y >= self.game.size.y {
            // read all rows
            return None;
        }

        let out = (self.position, self.game.cell(self.position));

        // next column
        self.position.x += 1;

        Some(out)
    }
}
