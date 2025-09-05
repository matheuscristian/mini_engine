use std::io::Write;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, disable_raw_mode, enable_raw_mode},
};

use crate::engine::{entity::Entity, space2d::Space2D};

fn get_all_inputs() -> Vec<KeyCode> {
    let mut inputs = Vec::new();
    while event::poll(std::time::Duration::from_millis(0)).unwrap() {
        if let Event::Key(key_event) = event::read().unwrap() {
            inputs.push(key_event.code);
        }
    }
    inputs
}

pub struct Engine {
    entities: Vec<Box<dyn Entity>>,
    space2d: Space2D,
}

impl Engine {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            entities: vec![],
            space2d: Space2D::new(width, height),
        }
    }

    pub fn add_entity(&mut self, entity: Box<dyn Entity>) {
        self.entities.push(entity);
    }

    pub fn start(&mut self) -> Option<&'static str> {
        self.setup();

        for i in 0..self.entities.len() {
            self.entities[i].on_start(&mut self.space2d);
        }

        let result = self.game_loop();

        if let Err(msg) = result {
            return Some(msg);
        }

        None
    }

    fn setup(&self) {
        enable_raw_mode().unwrap();

        execute!(
            std::io::stdout(),
            terminal::Clear(terminal::ClearType::All),
            cursor::MoveTo(0, 0),
            cursor::Hide
        )
        .unwrap();
    }

    fn render(&self) {
        let matrix = self.space2d.matrix();

        execute!(std::io::stdout(), cursor::MoveTo(0, 0)).unwrap();

        for y in 0..self.space2d.height() {
            for x in 0..self.space2d.width() {
                print!("{}", matrix[y][x]);
            }
            print!("\n");
            std::io::stdout().flush().unwrap();
        }
    }

    fn check_overlaps(&mut self) {
        for i in 0..self.entities.len() {
            let (left, right) = self.entities.split_at_mut(i);
            let (current, right) = right.split_first_mut().unwrap();

            let mut overlaps: Vec<&mut Box<dyn Entity>> = vec![];

            for entity in left.iter_mut().chain(right.iter_mut()) {
                if entity.body().iter().any(|pos| current.body().contains(pos)) {
                    overlaps.push(entity);
                }
            }

            if !overlaps.is_empty() {
                current.on_overlap(&mut self.space2d, &mut overlaps);
            }
        }
    }

    fn game_loop(&mut self) -> Result<(), &'static str> {
        let mut delta_time: f64 = 0.0;

        loop {
            let ibf = std::time::Instant::now();

            let inputs = get_all_inputs();

            if inputs
                .iter()
                .any(|&i| i == KeyCode::Char('q') || i == KeyCode::Char('Q'))
            {
                break;
            }

            self.check_overlaps();

            for i in 0..self.entities.len() {
                for &input in &inputs {
                    self.entities[i].on_input(&mut self.space2d, input);
                }

                let result = self.entities[i].update(&mut self.space2d, delta_time);

                if let Err(msg) = result {
                    return Err(msg);
                }
            }

            self.render();
            self.space2d.reset();

            delta_time = ibf.elapsed().as_secs_f64();
        }

        Ok(())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();

        execute!(
            std::io::stdout(),
            terminal::Clear(terminal::ClearType::All),
            cursor::MoveTo(0, 0),
            cursor::Show
        )
        .unwrap();
    }
}
