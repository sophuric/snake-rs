use std::ops::{Add, Neg, Sub};

use num::One;
use termion::event::Key::{self, Char};

use crate::{
    direction::Direction::{Down, Left, Right, Up},
    util::Position,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Direction {
    Up,
    Left,
    Down,
    Right,
}

impl Position {
    pub fn add_direction(self, dir: &Direction) -> Self {
        self.add(dir.into())
    }
}

impl From<&Direction> for Position {
    fn from(val: &Direction) -> Self {
        match val {
            Direction::Up => Position::new(0, -1),
            Direction::Left => Position::new(-1, 0),
            Direction::Down => Position::new(0, 1),
            Direction::Right => Position::new(1, 0),
        }
    }
}

impl Neg for Direction {
    type Output = Direction;

    fn neg(self) -> Self::Output {
        match self {
            Up => Down,
            Left => Right,
            Down => Up,
            Right => Left,
        }
    }
}

impl Direction {
    pub fn eq_axis(&self, other: Direction) -> bool {
        *self == other || -*self == other
    }

    pub const fn from(value: &Key) -> Option<Direction> {
        Some(match value {
            Char('W')
            | Char('I')
            | Char('w')
            | Char('i')
            | Key::Up
            | Key::CtrlUp
            | Key::AltUp
            | Key::ShiftUp => Direction::Up,
            Char('A')
            | Char('J')
            | Char('a')
            | Char('j')
            | Key::Left
            | Key::CtrlLeft
            | Key::AltLeft
            | Key::ShiftLeft => Direction::Left,
            Char('S')
            | Char('K')
            | Char('s')
            | Char('k')
            | Key::Down
            | Key::CtrlDown
            | Key::AltDown
            | Key::ShiftDown => Direction::Down,
            Char('D')
            | Char('L')
            | Char('d')
            | Char('l')
            | Key::Right
            | Key::CtrlRight
            | Key::AltRight
            | Key::ShiftRight => Direction::Right,
            _ => return None,
        })
    }
}
