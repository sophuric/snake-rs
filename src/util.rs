use std::ops::{Add, Range, RangeBounds, Sub};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub const fn new(x: i32, y: i32) -> Position {
        Position { x, y }
    }
}

impl Add for Position {
    type Output = Position;

    fn add(self, rhs: Self) -> Self::Output {
        Position {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Position {
    type Output = Position;

    fn sub(self, rhs: Self) -> Self::Output {
        Position {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct Bounds {
    pub position: Position,
    pub size: Position,
}

pub fn wrap_around_once<T>(val: T, range: Range<T>) -> T
where
    T: Add<T, Output = T> + Sub<T, Output = T> + Ord,
{
    if val < range.start {
        val - range.start + range.end
    } else if val >= range.end {
        val - range.end + range.start
    } else {
        val
    }
}
