use termion::{color, cursor, style::Reset};

use crate::{
    game::{self, Game},
};

pub fn render(game: &Game, output: &mut impl std::io::Write) -> Result<(), std::io::Error> {
    for (position, cell) in game.cells() {
        let cell_bounds = position.to_terminal_cell_bounds();
        for vert_offset in 0..cell_bounds.size.y {
            let color = match cell {
                game::CellState::Snake { .. } => color::LightGreen.bg_str(),
                game::CellState::SnakeHead => color::LightYellow.bg_str(),
                game::CellState::Apple => color::LightRed.bg_str(),
                _ => "",
            };
            let text = "";
            write!(
                output,
                "{}{}{:pad$}{}",
                cursor::Goto(
                    cell_bounds.position.x as u16,
                    (cell_bounds.position.y + vert_offset) as u16
                ),
                color,
                text,
                Reset,
                pad = cell_bounds.size.x as usize,
            )?;
        }
    }

    output.flush()?;
    Ok(())
}
