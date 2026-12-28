use std::{
    error::Error,
    io::{self, Write, stdout},
    ops::{Deref, DerefMut},
    thread,
    time::Duration,
};

use termion::{
    async_stdin, clear,
    color::{self, Bg, Color, Fg},
    cursor,
    event::{Event, Key},
    input::{MouseTerminal, TermReadEventsAndRaw},
    raw::IntoRawMode,
    screen::IntoAlternateScreen,
    style::Reset,
    terminal_size,
};

mod bounds;
mod direction;
mod game;
mod position;
mod render;
mod wrap;

use direction::Direction;

use crate::{
    bounds::Bounds,
    game::{Game, GameEndReason, GameEndState},
    position::Position,
};

use crate::render::render;

const GAME_DELAY: Duration = Duration::from_millis(300);
const WRAP_AROUND: bool = false;
const GRACE_PERIOD: u32 = 1;

impl Position {
    pub fn to_game_cell_position(self) -> Position {
        Position::new((self.x - 1) / 2, self.y - 1)
    }
    pub fn to_terminal_cell_bounds(self) -> Bounds {
        Bounds {
            position: Position::new((self.x * 2) + 1, self.y + 1),
            size: Position::new(2, 1),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut stdout = stdout().into_raw_mode()?.into_alternate_screen()?;
    let mut stdin = async_stdin().events_and_raw();

    let term_size = terminal_size()?;
    let game_size: Position = Position::new(term_size.0 as i32, term_size.1 as i32)
        .to_game_cell_position()
        - Position::new(1, 1).to_game_cell_position()
        + Position::new(1, 1);

    let mut game = Game::new(game_size, WRAP_AROUND, GRACE_PERIOD);

    'main_loop: loop {
        for event_pair in &mut stdin {
            let (event, _) = event_pair?;
            match event {
                Event::Key(event) => match event {
                    Key::Char('q') | Key::Ctrl('c') => {
                        break 'main_loop;
                    }
                    x if let Some(dir) = Direction::from(&x) => {
                        game.buffer_input(dir);
                    }
                    _ => {}
                },
                Event::Mouse(event) => {}
                _ => (),
            }
        }

        let state = game.step();
        if matches!(state, GameEndState::End(_)) {
            break 'main_loop;
        }

        render(&game, &mut stdout)?;

        thread::sleep(GAME_DELAY);
    }
    drop(stdin);
    drop(stdout);

    render(&game, &mut io::stdout())?;

    match game.get_game_end_state() {
        GameEndState::End(GameEndReason::Lose) => {
            println!("{}Game over!{}", Fg(color::LightRed), Reset);
        }
        GameEndState::End(GameEndReason::Win) => {
            println!("{}You win!{}", Fg(color::LightGreen), Reset);
        }
        _ => (),
    }
    Ok(())
}
