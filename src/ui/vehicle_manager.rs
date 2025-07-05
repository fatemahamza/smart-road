use crate::vehicle::{self, Direction, Vehicle};
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
//use crate::physics::Physics;
use crate::intersection::IntersectionManager;
pub struct VehicleManager {
    pub vehicles: Vec<Vehicle>,
    next_id: usize,
    // physics: Physics,
    intersection_manager: IntersectionManager,
}

impl VehicleManager {
    pub fn new() -> Self {
        VehicleManager {
            vehicles: Vec::new(),
            next_id: 0,
            intersection_manager: IntersectionManager::new(),
        }
    }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        let mut vehicle = Vehicle::new(direction);
        vehicle.id = self.next_id;
        self.next_id += 1;
        self.vehicles.push(vehicle);
    }

    pub fn spawn_random_vehicle(&mut self) {
        let mut vehicle = Vehicle::new_random();
        vehicle.id = self.next_id;
        self.next_id += 1;
        self.vehicles.push(vehicle);
    }

    pub fn update(&mut self) {
        for vehicle in &mut self.vehicles {
            match vehicle.direction {
                Direction::SouthToNorth => vehicle.y -= vehicle.velocity,
                Direction::NorthToSouth => vehicle.y += vehicle.velocity,
                Direction::WestToEast => vehicle.x += vehicle.velocity,
                Direction::EastToWest => vehicle.x -= vehicle.velocity,
                Direction::SouthToEast => {
                    if vehicle.y > 610.0 {
                        vehicle.y -= vehicle.velocity;
                    } else {
                        vehicle.x += vehicle.velocity;
                    }
                }
                Direction::SouthToWest => {
                    if vehicle.y > 370.0 {
                        vehicle.y -= vehicle.velocity;
                    } else {
                        vehicle.x -= vehicle.velocity;
                    }
                }
                Direction::NorthToEast => {
                    if vehicle.y < 450.0 {
                        vehicle.y += vehicle.velocity;
                    } else {
                        vehicle.x += vehicle.velocity;
                    }
                }
                Direction::NorthToWest => {
                    if vehicle.y < 210.0 {
                        vehicle.y += vehicle.velocity;
                    } else {
                        vehicle.x -= vehicle.velocity;
                    }
                }
                Direction::WestToNorth => {
                    if vehicle.x < 612.0 {
                        vehicle.x += vehicle.velocity;
                    } else {
                        vehicle.y -= vehicle.velocity;
                    }
                }
                Direction::WestToSouth => {
                    if vehicle.x < 370.0 {
                        vehicle.x += vehicle.velocity;
                    } else {
                        vehicle.y += vehicle.velocity;
                    }
                }
                Direction::EastToNorth => {
                    if vehicle.x > 775.0 {
                        vehicle.x -= vehicle.velocity;
                    } else {
                        vehicle.y -= vehicle.velocity;
                    }
                }
                Direction::EastToSouth => {
                    if vehicle.x > 535.0 {
                        vehicle.x -= vehicle.velocity;
                    } else {
                        vehicle.y += vehicle.velocity;
                    }
                }
            }
        }

        self.intersection_manager.manage_traffic(&mut self.vehicles);

        // Apply physics and collision avoidance
        // let vehicles_clone = self.vehicles.clone();
        // for vehicle in &mut self.vehicles {
        //     self.physics.adjust_velocity(vehicle, &vehicles_clone);
        // }

        // Remove vehicle that are off-screen
        self.vehicles.retain(|vehicle| {
            vehicle.x > -100.0 && vehicle.x < 1300.0 &&
            vehicle.y > -100.0 && vehicle.y < 1000.0
        });

        // println!("Actice vehicles: {}", self.vehicles.len());

         // Statistics
        let close_calls = self.intersection_manager.get_close_calls();
        if close_calls > 0 {
            println!("Close calls: {}, Active vehicles: {}", 
                   close_calls, self.vehicles.len());
        } else {
            println!("Active vehicles: {}", self.vehicles.len());
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>, texture: &Texture) -> Result<(), String> {
        for vehicle in &self.vehicles {
            let rotation = match vehicle.direction {
                Direction::SouthToNorth => 0.0,
                Direction::NorthToSouth => 180.0,
                Direction::WestToEast => 90.0,
                Direction::EastToWest => 270.0,
                Direction::SouthToEast => {
                    if vehicle.y > 610.0 {
                        0.0
                    } else {
                        90.0
                    }
                }
                Direction::SouthToWest => {
                    if vehicle.y > 370.0 {
                        0.0
                    } else {
                        270.0
                    }
                }
                Direction::NorthToEast => {
                    if vehicle.y < 450.0 {
                        180.0
                    } else {
                        90.0
                    }
                }
                Direction::NorthToWest => {
                    if vehicle.y < 210.0 {
                        180.0
                    } else {
                        270.0
                    }
                }
                Direction::WestToNorth => {
                    if vehicle.x < 612.0 {
                        90.0
                    } else {
                        0.0
                    }
                }
                Direction::WestToSouth => {
                    if vehicle.x < 370.0 {
                        90.0
                    } else {
                        180.0
                    }
                }
                Direction::EastToNorth => {
                    if vehicle.x > 775.0 {
                        270.0
                    } else {
                        0.0
                    }
                }
                Direction::EastToSouth => {
                    if vehicle.x > 535.0 {
                        270.0
                    } else {
                        180.0
                    }
                }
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
