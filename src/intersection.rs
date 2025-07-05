use crate::vehicle::{Vehicle, Direction};
use crate::physics::Physics;

pub struct IntersectionManager {
    physics: Physics,
    pub close_calls: usize,
    pub vehicles_processed: usize,
}

impl IntersectionManager {
    pub fn new() -> Self {
        IntersectionManager {
            physics: Physics::new(),
            close_calls: 0,
            vehicles_processed: 0,
        }
    }

    // Define intersection boundaries
    pub fn is_in_intersection(&self, vehicle: &Vehicle) -> bool {
        vehicle.x > 300.0 && vehicle.x < 900.0 && vehicle.y > 200.0 && vehicle.y < 700.0
    }

    // Check if two vehicle paths will actually intersect
    pub fn paths_intersect(&self, v1: &Vehicle, v2: &Vehicle) -> bool {
        match (v1.direction, v2.direction) {
            // Straight paths that cross
            (Direction::SouthToNorth, Direction::WestToEast) |
            (Direction::SouthToNorth, Direction::EastToWest) |
            (Direction::NorthToSouth, Direction::WestToEast) |
            (Direction::NorthToSouth, Direction::EastToWest) |
            (Direction::WestToEast, Direction::SouthToNorth) |
            (Direction::WestToEast, Direction::NorthToSouth) |
            (Direction::EastToWest, Direction::SouthToNorth) |
            (Direction::EastToWest, Direction::NorthToSouth) => true,

            // Head-on collisions
            (Direction::SouthToNorth, Direction::NorthToSouth) |
            (Direction::NorthToSouth, Direction::SouthToNorth) |
            (Direction::WestToEast, Direction::EastToWest) |
            (Direction::EastToWest, Direction::WestToEast) => true,

            // Left turns that conflict with straight traffic
            (Direction::SouthToWest, Direction::WestToEast) |
            (Direction::SouthToWest, Direction::NorthToSouth) |
            (Direction::NorthToEast, Direction::WestToEast) |
            (Direction::NorthToEast, Direction::SouthToNorth) |
            (Direction::WestToNorth, Direction::SouthToNorth) |
            (Direction::WestToNorth, Direction::EastToWest) |
            (Direction::EastToSouth, Direction::NorthToSouth) |
            (Direction::EastToSouth, Direction::WestToEast) => true,

            // Turning vehicles conflicting with each other
            (Direction::SouthToEast, Direction::WestToNorth) |
            (Direction::SouthToWest, Direction::EastToNorth) |
            (Direction::NorthToEast, Direction::WestToSouth) |
            (Direction::NorthToWest, Direction::EastToSouth) => true,

            // Same direction - no conflict unless head-on
            _ => false,
        }
    }

    // Calculate time until vehicle reaches intersection center
    pub fn time_to_intersection(&self, vehicle: &Vehicle) -> f32 {
        let intersection_center = (600.0, 450.0);

        match vehicle.direction {
            Direction::SouthToNorth => {
                if vehicle.y > intersection_center.1 {
                    Physics::time_to_travel_distance(
                        vehicle.y - intersection_center.1, 
                        vehicle.velocity
                    )
                } else { 0.0 }
            },
            Direction::NorthToSouth => {
                if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(
                        intersection_center.1 - vehicle.y, 
                        vehicle.velocity
                    )
                } else { 0.0 }
            },
            Direction::WestToEast => {
                if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(
                        intersection_center.0 - vehicle.x, 
                        vehicle.velocity
                    )
                } else { 0.0 }
            },
            Direction::EastToWest => {
                if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(
                        vehicle.x - intersection_center.0, 
                        vehicle.velocity
                    )
                } else { 0.0 }
            },
            
            // For turning vehicles, calculate to turn point
            Direction::SouthToEast => {
                if vehicle.y > 610.0 {
                    Physics::time_to_travel_distance(vehicle.y - 610.0, vehicle.velocity)
                } else if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(intersection_center.0 - vehicle.x, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::SouthToWest => {
                if vehicle.y > 370.0 {
                    Physics::time_to_travel_distance(vehicle.y - 370.0, vehicle.velocity)
                } else if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(vehicle.x - intersection_center.0, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::NorthToEast => {
                if vehicle.y < 450.0 {
                    Physics::time_to_travel_distance(450.0 - vehicle.y, vehicle.velocity)
                } else if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(intersection_center.0 - vehicle.x, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::NorthToWest => {
                if vehicle.y < 210.0 {
                    Physics::time_to_travel_distance(210.0 - vehicle.y, vehicle.velocity)
                } else if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(vehicle.x - intersection_center.0, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::WestToNorth => {
                if vehicle.x < 612.0 {
                    Physics::time_to_travel_distance(612.0 - vehicle.x, vehicle.velocity)
                } else if vehicle.y > intersection_center.1 {
                    Physics::time_to_travel_distance(vehicle.y - intersection_center.1, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::WestToSouth => {
                if vehicle.x < 370.0 {
                    Physics::time_to_travel_distance(370.0 - vehicle.x, vehicle.velocity)
                } else if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(intersection_center.1 - vehicle.y, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::EastToNorth => {
                if vehicle.x > 775.0 {
                    Physics::time_to_travel_distance(vehicle.x - 775.0, vehicle.velocity)
                } else if vehicle.y > intersection_center.1 {
                    Physics::time_to_travel_distance(vehicle.y - intersection_center.1, vehicle.velocity)
                } else { 0.0 }
            },
            Direction::EastToSouth => {
                if vehicle.x > 535.0 {
                    Physics::time_to_travel_distance(vehicle.x - 535.0, vehicle.velocity)
                } else if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(intersection_center.1 - vehicle.y, vehicle.velocity)
                } else { 0.0 }
            },
        }
    }

    // Priority rules: straight > right turn > left turn
    pub fn get_priority(&self, vehicle: &Vehicle) -> u8 {
        match vehicle.direction {
            // Straight traffic gets highest priority
            Direction::SouthToNorth | Direction::NorthToSouth | 
            Direction::WestToEast | Direction::EastToWest => 3,
            
            // Right turns get medium priority
            Direction::SouthToEast | Direction::NorthToWest | 
            Direction::WestToSouth | Direction::EastToNorth => 2,
            
            // Left turns get lowest priority
            Direction::SouthToWest | Direction::NorthToEast | 
            Direction::WestToNorth | Direction::EastToSouth => 1,
        }
    }

    // Check if vehicle should yield to another
    pub fn should_yield(&self, vehicle: &Vehicle, other: &Vehicle) -> bool {
        // Don't yield to yourself
        if vehicle.id == other.id {
            return false;
        }

        // Only yield if paths actually intersect
        if !self.paths_intersect(vehicle, other) {
            return false;
        }

        let my_time = self.time_to_intersection(vehicle);
        let other_time = self.time_to_intersection(other);

        // If either has already passed, no yielding needed
        if my_time <= 0.0 || other_time <= 0.0 {
            return false;
        }

        // Check if we'll arrive around the same time (within 1 second)
        let time_diff = (my_time - other_time).abs();
        if time_diff > 60.0 { // 60 frames = 1 second
            return false;
        }

        // Priority-based yielding
        let my_priority = self.get_priority(vehicle);
        let other_priority = self.get_priority(other);

        if other_priority > my_priority {
            return true; // Other has higher priority
        } else if other_priority < my_priority {
            return false; // I have higher priority
        } else {
            // Same priority - first come, first served
            return my_time > other_time;
        }
    }

    // Main traffic control function
    pub fn manage_traffic(&mut self, vehicles: &mut [Vehicle]) {
        self.close_calls = 0;
        self.vehicles_processed = vehicles.len();

        for i in 0..vehicles.len() {
            let mut target_velocity = self.physics.normal_velocity;
            let mut should_brake = false;
            let mut emergency_brake = false;

            // Check against all other vehicles
            for j in 0..vehicles.len() {
                if i == j { continue; }

                let distance = Physics::distance_between(&vehicles[i], &vehicles[j]);

                // Emergency situation - too close
                if Physics::too_close(&vehicles[i], &vehicles[j], self.physics.safety_distance) {
                    emergency_brake = true;
                    target_velocity = 0.2;
                    self.close_calls += 1;
                    break;
                }

                // Intersection management
                if self.should_yield(&vehicles[i], &vehicles[j]) {
                    should_brake = true;
                    target_velocity = self.physics.min_velocity;
                    println!("Vehicle {} yielding to vehicle {} at intersection", 
                           vehicles[i].id, vehicles[j].id);
                }

                // General proximity slowing (for same-lane traffic)
                if distance < self.physics.brake_distance && !should_brake {
                    let slowdown_factor = (distance - self.physics.safety_distance) / 
                                        (self.physics.brake_distance - self.physics.safety_distance);
                    target_velocity = (self.physics.min_velocity + 
                                     (self.physics.normal_velocity - self.physics.min_velocity) * slowdown_factor)
                                     .max(self.physics.min_velocity);
                }
            }

            // Apply velocity changes
            self.physics.apply_velocity_change(
                &mut vehicles[i], 
                target_velocity, 
                emergency_brake || should_brake
            );
        }
    }

    // Get statistics
    pub fn get_close_calls(&self) -> usize {
        self.close_calls
    }
}