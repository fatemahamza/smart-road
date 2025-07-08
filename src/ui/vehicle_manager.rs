use crate::vehicle::{self, Direction, Vehicle};
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
//use crate::physics::Physics;
use crate::intersection::IntersectionManager;

const TICK_RATE_TO_SECONDS: f32 = 1.0 / 60.0; // For 60 updates per second
pub struct VehicleManager {
    pub vehicles: Vec<Vehicle>,
    next_id: usize,
    // physics: Physics,
    intersection_manager: IntersectionManager,
    pub time: f32, // Overall simulation time
    pub passed_vehicles: Vec<(usize, f32, f32, f32)>,
    spawn_queues: std::collections::HashMap<Direction, Vec<()>>, 
}

impl VehicleManager {
    pub fn new() -> Self {
        let mut queues = std::collections::HashMap::new();
        queues.insert(Direction::SouthToNorth, Vec::new());
        queues.insert(Direction::NorthToSouth, Vec::new());
        queues.insert(Direction::WestToEast, Vec::new());
        queues.insert(Direction::EastToWest, Vec::new());
        
        VehicleManager {
            vehicles: Vec::new(),
            next_id: 0,
            intersection_manager: IntersectionManager::new(),
            time: 0.0,
            passed_vehicles: Vec::new(),
            spawn_queues: queues,
        }
    }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        self.spawn_queues.get_mut(&direction).unwrap().push(());
        println!("Added spawn request for {:?}", direction);
        self.try_spawn(direction);
    }

    fn try_spawn(&mut self, direction: Direction) {
        if self.spawn_queues[&direction].is_empty() {
            return;
        }

        let (spawn_x, spawn_y) = match direction {
            Direction::SouthToNorth => (700.0, 800.0),
            Direction::NorthToSouth => (460.0, -50.0),
            Direction::WestToEast => (-100.0, 530.0),
            Direction::EastToWest => (1300.0, 290.0),
            _ => return,
        };

        let spawn_area_clear = !self.vehicles.iter().any(|v| {
            v.direction == direction &&
            match direction {
                Direction::SouthToNorth => (v.y - spawn_y).abs() < 80.0,
                Direction::NorthToSouth => (v.y - spawn_y).abs() < 80.0,
                Direction::WestToEast => (v.x - spawn_x).abs() < 80.0,
                Direction::EastToWest => (v.x - spawn_x).abs() < 80.0,
                _ => false
            }
        });

        if spawn_area_clear {
            self.spawn_queues.get_mut(&direction).unwrap().pop();

            let mut vehicle = Vehicle::new(direction);
            vehicle.id = self.next_id;
            vehicle.x = spawn_x;
            vehicle.y = spawn_y;
            self.next_id += 1;
            self.vehicles.push(vehicle);

            println!("Spawned vehicle {} at ({:.1}, {:.1}) going {:?}",
                    vehicle.id, vehicle.x, vehicle.y, direction);

            self.try_spawn(direction);
        }
    }


    pub fn spawn_random_vehicle(&mut self) {
        let mut vehicle = Vehicle::new_random();
        vehicle.id = self.next_id;
        self.next_id += 1;
        self.vehicles.push(vehicle);
    }

    fn in_intersection(vehicle: &Vehicle) -> bool {
        vehicle.x > 300.0 && vehicle.x < 900.0 && vehicle.y > 200.0 && vehicle.y < 700.0
    }

    pub fn update(&mut self) {
              self.time += 1.0;
        
        self.intersection_manager.manage_traffic(&mut self.vehicles);

        for vehicle in &mut self.vehicles {
            vehicle.update_position();
        }

        
        self.try_spawn(Direction::SouthToNorth);
        self.try_spawn(Direction::NorthToSouth); 
        self.try_spawn(Direction::WestToEast);
        self.try_spawn(Direction::EastToWest);

        for vehicle in &mut self.vehicles {
            // Record entry time if the vehicle enters the intersection
            if VehicleManager::in_intersection(vehicle) && vehicle.entry_time.is_none() {
                vehicle.entry_time = Some(self.time);
            }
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
            if vehicle.velocity > vehicle.max_velocity {
                vehicle.max_velocity = vehicle.velocity;
            }
            if vehicle.velocity < vehicle.min_velocity {
                vehicle.min_velocity = vehicle.velocity;
            }
        }

        self.intersection_manager.manage_traffic(&mut self.vehicles);

        // Apply physics and collision avoidance
        // let vehicles_clone = self.vehicles.clone();
        // for vehicle in &mut self.vehicles {
        //     self.physics.adjust_velocity(vehicle, &vehicles_clone);
        // }

        // Remove vehicle that are off-screen
        // self.vehicles.retain(|vehicle| {
        //     vehicle.x > -100.0 && vehicle.x < 1300.0 && vehicle.y > -100.0 && vehicle.y < 1000.0
        // });
        // Update min/max velocity tracking

        // Handle vehicles exiting the screen
        let mut i = 0;
        while i < self.vehicles.len() {
            let vehicle = &mut self.vehicles[i];
            let is_offscreen = vehicle.x < -100.0
                || vehicle.x > 1300.0
                || vehicle.y < -100.0
                || vehicle.y > 1000.0;

            if is_offscreen {
                vehicle.exit_time = Some(self.time);

                // Only push to statistics if it entered the intersection
                if let (Some(entry), Some(exit)) = (vehicle.entry_time, vehicle.exit_time) {
                    let time_spent = exit - entry;
                    // Record the vehicle's collected max_velocity and min_velocity
                    self.passed_vehicles.push((
                        vehicle.id,
                        vehicle.max_velocity,
                        vehicle.min_velocity,
                        time_spent,
                    ));
                }

                self.vehicles.remove(i);
            } else {
                i += 1;
            }
        }

        // println!("Actice vehicles: {}", self.vehicles.len());

        // Statistics
        let close_calls = self.intersection_manager.get_close_calls();
        if close_calls > 0 {
            println!(
                "Close calls: {}, Active vehicles: {}",
                close_calls,
                self.vehicles.len()
            );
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
    pub fn show_statistics(&self) {
        // Initialize with extreme values to ensure first comparison works
        let mut overall_max_vel = f32::MIN;
        let mut overall_min_vel = f32::MAX;
        let mut max_time_in_seconds = f32::MIN;
        let mut min_time_in_seconds = f32::MAX;

        // Declare total_vehicles_passed here, outside the 'if' block
        let total_vehicles_passed = self.passed_vehicles.len();

        // Check if there are any passed vehicles to process
        if total_vehicles_passed == 0 {
            // Use the variable here
            println!("\n========= TRAFFIC STATISTICS =========");
            println!("No vehicles passed the intersection.");
            println!(
                "Total Close calls: {}",
                self.intersection_manager.get_close_calls()
            );
            return;
        }

        // Loop through the collected statistics for each passed vehicle
        for &(_id, vehicle_max_vel, vehicle_min_vel, time_taken_ticks) in &self.passed_vehicles {
            // Update overall Max velocity (fastest speed achieved by ANY vehicle)
            if vehicle_max_vel > overall_max_vel {
                overall_max_vel = vehicle_max_vel;
            }
            // Update overall Min velocity (slowest speed reached by ANY vehicle)
            if vehicle_min_vel < overall_min_vel {
                overall_min_vel = vehicle_min_vel;
            }

            // --- IMPORTANT CHANGE HERE: Convert time_taken_ticks to seconds for comparison ---
            let time_taken_seconds = time_taken_ticks * TICK_RATE_TO_SECONDS;

            // Update Max time to pass (longest time taken by ANY vehicle)
            if time_taken_seconds > max_time_in_seconds {
                // Use the _in_seconds variable
                max_time_in_seconds = time_taken_seconds;
            }
            // Update Min time to pass (shortest time taken by ANY vehicle)
            if time_taken_seconds < min_time_in_seconds {
                // Use the _in_seconds variable
                min_time_in_seconds = time_taken_seconds;
            }
        }

        let close_calls = self.intersection_manager.get_close_calls();

        println!("\n========= TRAFFIC STATISTICS =========");
        println!("Max number of passed vehicles: {}", total_vehicles_passed);
        println!("Max velocity: {:.2}", overall_max_vel);
        println!("Min velocity: {:.2}", overall_min_vel);
        println!("Max time: {:.2} seconds", max_time_in_seconds);
        println!("Min time: {:.2} seconds", min_time_in_seconds);
        println!("Close calls: {}", close_calls);
    }

    pub fn get_statistics_string(&self) -> String {
        let mut output = String::new();

        let mut overall_max_vel = f32::MIN;
        let mut overall_min_vel = f32::MAX;
        let mut max_time_in_seconds = f32::MIN;
        let mut min_time_in_seconds = f32::MAX;

        let total_vehicles_passed = self.passed_vehicles.len();

        if total_vehicles_passed == 0 {
            output.push_str("========= TRAFFIC STATISTICS =========\n");
            output.push_str("No vehicles passed the intersection.\n");
            output.push_str(&format!(
                "Total Close calls: {}\n",
                self.intersection_manager.get_close_calls()
            ));
            return output;
        }

        for &(_, vehicle_max_vel, vehicle_min_vel, time_taken_ticks) in &self.passed_vehicles {
            if vehicle_max_vel > overall_max_vel {
                overall_max_vel = vehicle_max_vel;
            }
            if vehicle_min_vel < overall_min_vel {
                overall_min_vel = vehicle_min_vel;
            }

            let time_taken_seconds = time_taken_ticks * TICK_RATE_TO_SECONDS;

            if time_taken_seconds > max_time_in_seconds {
                max_time_in_seconds = time_taken_seconds;
            }
            if time_taken_seconds < min_time_in_seconds {
                min_time_in_seconds = time_taken_seconds;
            }
        }

        let close_calls = self.intersection_manager.get_close_calls();

        output.push_str("========= TRAFFIC STATISTICS =========\n");
        output.push_str(&format!(
            "Max number of passed vehicles: {}\n",
            total_vehicles_passed
        ));
        output.push_str(&format!("Max velocity: {:.2}\n", overall_max_vel));
        output.push_str(&format!("Min velocity: {:.2}\n", overall_min_vel));
        output.push_str(&format!("Max time: {:.2} seconds\n", max_time_in_seconds));
        output.push_str(&format!("Min time: {:.2} seconds\n", min_time_in_seconds));
        output.push_str(&format!("Close calls: {}\n", close_calls));

        output
    }
}
