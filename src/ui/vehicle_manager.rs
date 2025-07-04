use crate::vehicle::{Direction, Vehicle};
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

pub struct VehicleManager {
    pub vehicles: Vec<Vehicle>,
    next_id: usize,
}

impl VehicleManager {
    pub fn new() -> Self {
        VehicleManager {
            vehicles: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        let mut vehicle = Vehicle::new(direction);
        vehicle.id = self.next_id;
        self.next_id += 1;
        self.vehicles.push(vehicle);
    }

    pub fn update(&mut self) {
        for vehicle in &mut self.vehicles {
            match vehicle.direction {
                Direction::South => vehicle.y -= vehicle.velocity, // South to North
                Direction::North => vehicle.y += vehicle.velocity, // North to South
                Direction::West => vehicle.x += vehicle.velocity,  // West to East
                Direction::East => vehicle.x -= vehicle.velocity,  // East to West
            }
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>, texture: &Texture) -> Result<(), String> {
        for vehicle in &self.vehicles {
            let rotation = match vehicle.direction {
                Direction::South => 0.0,
                Direction::North => 180.0,
                Direction::West => 90.0,
                Direction::East => 270.0,
            };

            canvas.copy_ex(
                texture,
                None,
                Rect::new(vehicle.x as i32, vehicle.y as i32, 50, 80),
                rotation,
                None,
                false,
                false,
            )?;
        }
        Ok(())
    }
}
