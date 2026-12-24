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

mod direction;
mod game;
mod render;
mod util;

use direction::Direction;

use crate::{
    game::{Game, GameEndReason, GameEndState},
    util::{Bounds, Position},
};

use crate::render::render;

const GAME_DELAY: Duration = Duration::from_millis(300);
const WRAP_AROUND: bool = false;
const GRACE_PERIOD: u32 = 1;

fn to_game_position(terminal_position: Position) -> Position {
    Position::new((terminal_position.x - 1) / 2, terminal_position.y - 1)
}
fn to_terminal_position(game_position: Position) -> Bounds {
    Bounds {
        position: Position::new((game_position.x * 2) + 1, game_position.y + 1),
        size: Position::new(2, 1),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut stdout = stdout().into_raw_mode()?.into_alternate_screen()?;
    let mut stdin = async_stdin().events_and_raw();

    let term_size = terminal_size()?;
    let game_size: Position =
        to_game_position(Position::new(term_size.0 as i32, term_size.1 as i32))
            - to_game_position(Position::new(1, 1))
            + Position::new(1, 1);

    let mut game = Game::new(game_size, WRAP_AROUND, GRACE_PERIOD);

    game.snake.length = 100;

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
