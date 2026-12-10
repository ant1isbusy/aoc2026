use std::fmt::Display;

pub struct Solution(pub String, pub String);

impl<T: Display, U: Display> From<(T, U)> for Solution {
    fn from((p1, p2): (T, U)) -> Self {
        Self(p1.to_string(), p2.to_string())
    }
}

pub mod day01;
pub mod day02;
pub mod day03;
