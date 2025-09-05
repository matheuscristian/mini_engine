use std::{borrow::Cow, collections::VecDeque};

use crossterm::event::KeyCode;

use crate::engine::{
    self,
    entity::{Entity, Position},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn is_opposite(&self, other: Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

pub struct Snake {
    body: Vec<Position>,
    speed: f64,
    time: f64,
    direction: Direction,
    directions: VecDeque<Direction>,
}

impl Snake {
    pub fn new() -> Self {
        Self {
            body: vec![
                Position { x: 0, y: 0 },
                Position { x: 1, y: 0 },
                Position { x: 2, y: 0 },
                Position { x: 3, y: 0 },
                Position { x: 4, y: 0 },
            ],
            speed: 5.0,
            time: 0.0,
            direction: Direction::Right,
            directions: VecDeque::new(),
        }
    }

    pub fn grow(&mut self) {
        self.body.insert(0, *self.body.last().unwrap());
    }
}

impl Entity for Snake {
    fn body<'a>(&'a self) -> std::borrow::Cow<'a, [engine::entity::Position]> {
        Cow::Borrowed(self.body.as_slice())
    }

    fn update(
        &mut self,
        space2d: &mut engine::space2d::Space2D,
        delta_time: f64,
    ) -> Result<(), &'static str> {
        self.time += self.speed * delta_time;

        if self.time >= 1.0 {
            self.time = 0.0;

            if let Some(next_dir) = self.directions.pop_front() {
                self.direction = next_dir;
            }

            let head = self.body.last().unwrap();
            let mut new_head = *head;

            if (new_head.x == 0 && self.direction == Direction::Left)
                || (new_head.x == space2d.width() - 1 && self.direction == Direction::Right)
                || (new_head.y == 0 && self.direction == Direction::Up)
                || (new_head.y == space2d.height() - 1 && self.direction == Direction::Down)
            {
                return Err("End game! Snake has touched the walls");
            }

            match self.direction {
                Direction::Up => new_head.y -= 1,
                Direction::Right => new_head.x += 1,
                Direction::Down => new_head.y += 1,
                Direction::Left => new_head.x -= 1,
            }

            self.body.rotate_left(1);
            *self.body.last_mut().unwrap() = new_head;
        }

        for pos in &self.body {
            space2d.draw(pos.x, pos.y, '*');
        }

        Ok(())
    }

    fn on_input(
        &mut self,
        _space2d: &mut engine::space2d::Space2D,
        input: crossterm::event::KeyCode,
    ) {
        if let Some(dir) = match input {
            KeyCode::Up => Some(Direction::Up),
            KeyCode::Down => Some(Direction::Down),
            KeyCode::Left => Some(Direction::Left),
            KeyCode::Right => Some(Direction::Right),
            _ => None,
        } {
            let last_dir = self.directions.back().copied().unwrap_or(self.direction);
            if !last_dir.is_opposite(dir) && last_dir != dir {
                self.directions.push_back(dir);
            }
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
