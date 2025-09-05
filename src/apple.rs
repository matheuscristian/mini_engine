use rand::prelude::*;

use crate::{
    engine::{self, entity::Entity},
    snake::Snake,
};

pub struct Apple {
    pos: engine::entity::Position,
    rng: ThreadRng,
}

impl Apple {
    pub fn new() -> Self {
        Self {
            pos: engine::entity::Position { x: 0, y: 0 },
            rng: rand::rng(),
        }
    }

    fn update_pos(&mut self, space2d: &mut engine::space2d::Space2D) {
        self.pos.x = self.rng.random_range(0..space2d.width());
        self.pos.y = self.rng.random_range(0..space2d.height());
    }
}

impl Entity for Apple {
    fn body<'a>(&'a self) -> std::borrow::Cow<'a, [engine::entity::Position]> {
        std::borrow::Cow::Owned(vec![self.pos])
    }

    fn update(
        &mut self,
        space2d: &mut engine::space2d::Space2D,
        _delta_time: f64,
    ) -> Result<(), &'static str> {
        space2d.draw(self.pos.x, self.pos.y, 'o');
        Ok(())
    }

    fn on_start(&mut self, space2d: &mut engine::space2d::Space2D) -> () {
        self.update_pos(space2d);
    }

    fn on_overlap(
        &mut self,
        space2d: &mut engine::space2d::Space2D,
        overlaps: &mut Vec<&mut Box<dyn Entity>>,
    ) -> () {
        for entity in overlaps.iter_mut() {
            if let Some(snake) = entity.as_any_mut().downcast_mut::<Snake>() {
                snake.grow();
            }
        }

        while overlaps
            .iter()
            .any(|entity| entity.body().contains(&self.pos))
        {
            self.update_pos(space2d);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
