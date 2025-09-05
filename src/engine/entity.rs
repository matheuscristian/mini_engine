use std::{any::Any, borrow::Cow};

use crossterm::event::KeyCode;

use crate::engine::space2d::Space2D;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

pub trait Entity {
    fn body<'a>(&'a self) -> Cow<'a, [Position]>;
    fn update(&mut self, space2d: &mut Space2D, delta_time: f64) -> Result<(), &'static str>;

    fn on_input(&mut self, _space2d: &mut Space2D, _input: KeyCode) -> () {}
    fn on_start(&mut self, _space2d: &mut Space2D) -> () {}
    fn on_overlap(
        &mut self,
        _space2d: &mut Space2D,
        _overlaps: &mut Vec<&mut Box<dyn Entity>>,
    ) -> () {
    }

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}
