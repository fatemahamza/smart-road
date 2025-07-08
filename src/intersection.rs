use crate::physics::Physics;
use crate::vehicle::{Direction, Vehicle};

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
    pub fn is_same_lane(&self, v1: &Vehicle, v2: &Vehicle) -> bool {
        if v1.direction != v2.direction {
            return false;
        }

        match v1.direction {
            Direction::SouthToNorth | Direction::NorthToSouth => {
                (v1.x - v2.x).abs() < 50.0 
            }
            Direction::WestToEast | Direction::EastToWest => {
                (v1.y - v2.y).abs() < 50.0 
            }
            _ => false,
        }
    }
    // pub fn is_approaching_intersection(&self, vehicle: &Vehicle) -> bool {
    //     match vehicle.direction {
    //         Direction::SouthToNorth => vehicle.y < 700.0 && vehicle.y > 600.0,
    //         Direction::NorthToSouth => vehicle.y > 200.0 && vehicle.y < 300.0,
    //         Direction::WestToEast => vehicle.x > 300.0 && vehicle.x < 400.0,
    //         Direction::EastToWest => vehicle.x < 900.0 && vehicle.x > 800.0,
    //         _ => false,
    //     }
    // }
  pub fn is_approaching_intersection(&self, vehicle: &Vehicle) -> bool {
        match vehicle.direction {
            Direction::SouthToNorth => vehicle.y < 700.0 && vehicle.y > 600.0,
            Direction::NorthToSouth => vehicle.y > 200.0 && vehicle.y < 300.0,
            Direction::WestToEast => vehicle.x > 300.0 && vehicle.x < 400.0,
            Direction::EastToWest => vehicle.x < 900.0 && vehicle.x > 800.0,
            Direction::SouthToEast | Direction::SouthToWest => vehicle.y > 600.0 && vehicle.y < 720.0,
            Direction::NorthToEast | Direction::NorthToWest => vehicle.y < 300.0 && vehicle.y > 180.0,
            Direction::WestToNorth | Direction::WestToSouth => vehicle.x < 400.0 && vehicle.x > 280.0,
            Direction::EastToNorth | Direction::EastToSouth => vehicle.x > 800.0 && vehicle.x < 920.0,
        }
    }

    // Check if two vehicle paths will actually intersect
    pub fn paths_intersect(&self, v1: &Vehicle, v2: &Vehicle) -> bool {
        match (v1.direction, v2.direction) {
            // Straight paths that cross
            (Direction::SouthToNorth, Direction::WestToEast)
            | (Direction::SouthToNorth, Direction::EastToWest)
            | (Direction::NorthToSouth, Direction::WestToEast)
            | (Direction::NorthToSouth, Direction::EastToWest)
            | (Direction::WestToEast, Direction::SouthToNorth)
            | (Direction::WestToEast, Direction::NorthToSouth)
            | (Direction::EastToWest, Direction::SouthToNorth)
            | (Direction::EastToWest, Direction::NorthToSouth) => true,

            // Head-on collisions
            (Direction::SouthToNorth, Direction::NorthToSouth)
            | (Direction::NorthToSouth, Direction::SouthToNorth)
            | (Direction::WestToEast, Direction::EastToWest)
            | (Direction::EastToWest, Direction::WestToEast) => true,

            // Left turns that conflict with straight traffic
            (Direction::SouthToWest, Direction::WestToEast)
            | (Direction::SouthToWest, Direction::NorthToSouth)
            | (Direction::NorthToEast, Direction::WestToEast)
            | (Direction::NorthToEast, Direction::SouthToNorth)
            | (Direction::WestToNorth, Direction::SouthToNorth)
            | (Direction::WestToNorth, Direction::EastToWest)
            | (Direction::EastToSouth, Direction::NorthToSouth)
            | (Direction::EastToSouth, Direction::WestToEast) => true,

            // Turning vehicles conflicting with each other
            (Direction::SouthToEast, Direction::WestToNorth)
            | (Direction::SouthToWest, Direction::EastToNorth)
            | (Direction::NorthToEast, Direction::WestToSouth)
            | (Direction::NorthToWest, Direction::EastToSouth) => true,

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
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::NorthToSouth => {
                if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(
                        intersection_center.1 - vehicle.y,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::WestToEast => {
                if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(
                        intersection_center.0 - vehicle.x,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::EastToWest => {
                if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(
                        vehicle.x - intersection_center.0,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }

            // For turning vehicles, calculate to turn point
            Direction::SouthToEast => {
                if vehicle.y > 610.0 {
                    Physics::time_to_travel_distance(vehicle.y - 610.0, vehicle.velocity)
                } else if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(
                        intersection_center.0 - vehicle.x,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::SouthToWest => {
                if vehicle.y > 370.0 {
                    Physics::time_to_travel_distance(vehicle.y - 370.0, vehicle.velocity)
                } else if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(
                        vehicle.x - intersection_center.0,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::NorthToEast => {
                if vehicle.y < 450.0 {
                    Physics::time_to_travel_distance(450.0 - vehicle.y, vehicle.velocity)
                } else if vehicle.x < intersection_center.0 {
                    Physics::time_to_travel_distance(
                        intersection_center.0 - vehicle.x,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::NorthToWest => {
                if vehicle.y < 210.0 {
                    Physics::time_to_travel_distance(210.0 - vehicle.y, vehicle.velocity)
                } else if vehicle.x > intersection_center.0 {
                    Physics::time_to_travel_distance(
                        vehicle.x - intersection_center.0,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::WestToNorth => {
                if vehicle.x < 612.0 {
                    Physics::time_to_travel_distance(612.0 - vehicle.x, vehicle.velocity)
                } else if vehicle.y > intersection_center.1 {
                    Physics::time_to_travel_distance(
                        vehicle.y - intersection_center.1,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::WestToSouth => {
                if vehicle.x < 370.0 {
                    Physics::time_to_travel_distance(370.0 - vehicle.x, vehicle.velocity)
                } else if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(
                        intersection_center.1 - vehicle.y,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::EastToNorth => {
                if vehicle.x > 775.0 {
                    Physics::time_to_travel_distance(vehicle.x - 775.0, vehicle.velocity)
                } else if vehicle.y > intersection_center.1 {
                    Physics::time_to_travel_distance(
                        vehicle.y - intersection_center.1,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
            Direction::EastToSouth => {
                if vehicle.x > 535.0 {
                    Physics::time_to_travel_distance(vehicle.x - 535.0, vehicle.velocity)
                } else if vehicle.y < intersection_center.1 {
                    Physics::time_to_travel_distance(
                        intersection_center.1 - vehicle.y,
                        vehicle.velocity,
                    )
                } else {
                    0.0
                }
            }
        }
    }

    // Priority rules: straight > right turn > left turn
    pub fn get_priority(&self, vehicle: &Vehicle) -> u8 {
        match vehicle.direction {
            // Straight traffic gets highest priority
            Direction::SouthToNorth
            | Direction::NorthToSouth
            | Direction::WestToEast
            | Direction::EastToWest => 3,

            // Right turns get medium priority
            Direction::SouthToEast
            | Direction::NorthToWest
            | Direction::WestToSouth
            | Direction::EastToNorth => 2,

            // Left turns get lowest priority
            Direction::SouthToWest
            | Direction::NorthToEast
            | Direction::WestToNorth
            | Direction::EastToSouth => 1,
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
        if time_diff > 60.0 {
            // 60 frames = 1 second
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

    pub fn manage_traffic(&mut self, vehicles: &mut [Vehicle]) {
        self.close_calls = 0;
        self.vehicles_processed = vehicles.len();

        let mut decisions: Vec<(bool, bool)> = Vec::with_capacity(vehicles.len());

        for i in 0..vehicles.len() {
            let vehicle = &vehicles[i];
            let mut must_stop = false;
            let mut is_in_inter = self.is_in_intersection(vehicle);

            for j in 0..vehicles.len() {
                if i == j {
                    continue;
                }

                let other = &vehicles[j];
                if self.is_same_lane(vehicle, other)
                    && self.physics.is_in_front(vehicle, other)
                    && Physics::distance_between(vehicle, other) < self.physics.following_distance
                {
                    must_stop = true;
                    break;
                }
            }

            if self.is_approaching_intersection(vehicle) {
                for j in 0..vehicles.len() {
                    if i == j {
                        continue;
                    }

                    let other = &vehicles[j];

                    let other_in_inter = self.is_in_intersection(other);
                    let paths_intersect = self.paths_intersect(vehicle, other);

                    if !paths_intersect {
                        continue;
                    }

                    if other_in_inter || self.is_approaching_intersection(other) {
                        let my_time = self.time_to_intersection(vehicle);
                        let other_time = self.time_to_intersection(other);

                        if other_time < my_time {
                            must_stop = true;
                            self.close_calls += 1;
                            break;
                        }
                    }
                }
            }

            decisions.push((must_stop, is_in_inter));
        }

        for (i, vehicle) in vehicles.iter_mut().enumerate() {
            let (must_stop, is_in_inter) = decisions[i];

            if must_stop {
                vehicle.velocity = 0.0;
                vehicle.is_waiting = true;
            } else if is_in_inter {
                vehicle.velocity = self.physics.normal_velocity;
                vehicle.is_waiting = false;
            } else {
                vehicle.velocity = self.physics.normal_velocity;
                vehicle.is_waiting = false;
            }
        }
    }
    // Get statistics
    pub fn get_close_calls(&self) -> usize {
        self.close_calls
    }
}
