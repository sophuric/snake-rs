use std::ops::{Add, Range, Sub};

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
