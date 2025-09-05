use crate::{apple::Apple, engine::engine::Engine, snake::Snake};

mod engine;

mod apple;
mod snake;

fn main() {
    let mut engine = Engine::new(10, 10);

    engine.add_entity(Box::new(Apple::new()));
    engine.add_entity(Box::new(Snake::new()));

    let result = engine.start();

    drop(engine);

    if let Some(msg) = result {
        println!("{}", msg);
    }
}
