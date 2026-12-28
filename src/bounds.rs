use crate::position::Position;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct Bounds {
    pub position: Position,
    pub size: Position,
}
