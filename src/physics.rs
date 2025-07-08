//use sdl2::sys::CreateNotify;

use crate::vehicle::{ Direction, Vehicle};

pub struct Physics {
    pub min_velocity: f32,
    pub normal_velocity: f32,
    pub max_velocity: f32,
    pub safety_distance: f32,
    pub brake_distance: f32,
    pub following_distance: f32,
}


impl Physics {
    pub fn new() -> Self {
        Physics {
            min_velocity: 0.5, 
            normal_velocity: 2.5,   
            max_velocity: 4.0,
            safety_distance: 80.0,
            brake_distance: 80.0,
            following_distance: 120.0, 
        }
    }


   pub fn distance_between(v1: &Vehicle, v2: &Vehicle) -> f32 {
        ((v1.x - v2.x).powi(2) + (v1.y - v2.y).powi(2)).sqrt()
    }

    pub fn too_close(v1: &Vehicle, v2: &Vehicle, safety_distance: f32) -> bool {
        Self::distance_between(v1, v2) < safety_distance
    }

 pub fn apply_velocity_change(
        &self,
        vehicle: &mut Vehicle,
        target_velocity: f32,
        should_stop: bool
    ) {
        if should_stop {
            vehicle.velocity = self.min_velocity * 0.5;
        } else {
            let acceleration = if target_velocity > vehicle.velocity {
                0.15
            } else {
                0.3
            };
            
            vehicle.velocity += (target_velocity - vehicle.velocity) * acceleration;
        }

        vehicle.velocity = vehicle.velocity
            .clamp(self.min_velocity, self.max_velocity);
    }



    // Calculate time for vehicle to travel a given distance at current velocity
    pub fn time_to_travel_distance(distance: f32, velocity: f32) -> f32 {
        if velocity <= 0.0 {
            f32::INFINITY
        } else {
            distance / velocity
        }
    }

//  pub fn is_in_front(&self, vehicle: &Vehicle, other: &Vehicle) -> bool {
//         match vehicle.direction {
//             Direction::SouthToNorth => other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0,
//             Direction::NorthToSouth => other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0,
//             Direction::WestToEast => other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0,
//             Direction::EastToWest => other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0,
//             _ => false // For turning vehicles, we don't consider them in the same lane
//         }
    // }
        pub fn is_in_front(&self, vehicle: &Vehicle, other: &Vehicle) -> bool {
    match vehicle.direction {
        Direction::SouthToNorth => other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0,
        Direction::NorthToSouth => other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0,
        Direction::WestToEast => other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0,
        Direction::EastToWest => other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0,
        Direction::SouthToEast => {
            if vehicle.y > 610.0 {
                other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0
            } else {
                other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0
            }
        }
        Direction::SouthToWest => {
            if vehicle.y > 370.0 {
                other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0
            } else {
                other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0
            }
        }
        Direction::NorthToEast => {
            if vehicle.y < 450.0 {
                other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0
            } else {
                other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0
            }
        }
        Direction::NorthToWest => {
            if vehicle.y < 210.0 {
                other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0
            } else {
                other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0
            }
        }
        Direction::WestToNorth => {
            if vehicle.x < 612.0 {
                other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0
            } else {
                other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0
            }
        }
        Direction::WestToSouth => {
            if vehicle.x < 370.0 {
                other.x > vehicle.x && (other.y - vehicle.y).abs() < 50.0
            } else {
                other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0
            }
        }
        Direction::EastToNorth => {
            if vehicle.x > 775.0 {
                other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0
            } else {
                other.y < vehicle.y && (other.x - vehicle.x).abs() < 50.0
            }
        }
        Direction::EastToSouth => {
            if vehicle.x > 535.0 {
                other.x < vehicle.x && (other.y - vehicle.y).abs() < 50.0
            } else {
                other.y > vehicle.y && (other.x - vehicle.x).abs() < 50.0
            }
        }
    }
}
    // Get movement direction vector for vehicle
    // pub fn get_movement_vector(vehicle: &Vehicle) -> (f32, f32) {
    //     match  vehicle.direction {
    //         crate::vehicle::Direction::SouthToNorth => (0.0, -1.0),
    //         crate::vehicle::Direction::NorthToSouth => (0.0, 1.0),
    //         crate::vehicle::Direction::WestToEast => (1.0, 0.0),
    //         crate::vehicle::Direction::EastToWest => (-1.0, 0.0),
    //         crate::vehicle::Direction::SouthToEast => {
    //             if vehicle.y > 610.0 { (0.0, -1.0) } else { (1.0, 0.0) }
    //         },
    //         crate::vehicle::Direction::SouthToWest => {
    //             if vehicle.y > 370.0 { (0.0, -1.0) } else { (-1.0, 0.0) }
    //         },
    //         crate::vehicle::Direction::NorthToEast => {
    //             if vehicle.y < 450.0 { (0.0, 1.0) } else { (1.0, 0.0) }
    //         },
    //         crate::vehicle::Direction::NorthToWest => {
    //             if vehicle.y < 210.0 { (0.0, 1.0) } else { (-1.0, 0.0) }
    //         },
    //         crate::vehicle::Direction::WestToNorth => {
    //             if vehicle.x < 612.0 { (1.0, 0.0) } else { (0.0, -1.0) }
    //         },
    //         crate::vehicle::Direction::WestToSouth => {
    //             if vehicle.x < 370.0 { (1.0, 0.0) } else { (0.0, 1.0) }
    //         },
    //         crate::vehicle::Direction::EastToNorth => {
    //             if vehicle.x > 775.0 { (-1.0, 0.0) } else { (0.0, -1.0) }
    //         },
    //         crate::vehicle::Direction::EastToSouth => {
    //             if vehicle.x > 535.0 { (-1.0, 0.0) } else { (0.0, 1.0) }
    //         },
    //     }
    // }

    // // Predict future position after given time
    // pub fn predict_future_position(vehicle: &Vehicle, time_steps: f32) -> (f32, f32) {
    //     let (dx, dy) = Self::get_movement_vector(vehicle);
    //     let distance = vehicle.velocity * time_steps;
    //     (vehicle.x + dx * distance, vehicle.y + dy * distance)
    // }

    // pub fn vehicles_will_collide(v1: &Vehicle, v2: &Vehicle) -> bool {
    //     // Check if vehicles are on collision course
    //     let distance = Self::distance_between(v1, v2);

    //     // If already too close 
    //     if distance < 70.0 {
    //         return true;
    //     }

    //     let intersection_area = |x: f32, y: f32| -> bool {
    //         x > 300.0 && x < 900.0 && y > 200.0 && y < 700.0
    //     };

    //     if intersection_area(v1.x, v1.y) || intersection_area(v2.x, v2.y) {
    //         let future_steps = 20;

    //         // Calculate movement for each vehicle
    //         let (v1_dx, v1_dy) = match v1.direction {
    //             crate::vehicle::Direction::SouthToNorth => (0.0, -1.0),
    //             crate::vehicle::Direction::NorthToSouth => (0.0, 1.0),
    //             crate::vehicle::Direction::WestToEast => (1.0, 0.0),
    //             crate::vehicle::Direction::EastToWest => (-1.0, 0.0),
    //             crate::vehicle::Direction::SouthToEast => {
    //                 if v1.y > 610.0 { (0.0, -1.0) } else { (1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::SouthToWest => {
    //                 if v1.y > 370.0{ (0.0, -1.0) } else { (-1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::NorthToEast => {
    //                 if v1.y < 450.0 { (0.0, 1.0) } else { (1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::NorthToWest => {
    //                 if v1.y < 210.0 { (0.0, 1.0) } else { (-1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::WestToNorth => {
    //                 if v1.x < 612.0 { (1.0, 0.0) } else { (0.0, -1.0) }
    //             },
    //             crate::vehicle::Direction::WestToSouth => {
    //                 if v1.x < 370.0 { (1.0, 0.0) } else { (0.0, 1.0) }
    //             },
    //             crate::vehicle::Direction::EastToNorth => {
    //                 if v1.x > 775.0 { (-1.0, 0.0) } else { (0.0, -1.0) }
    //             },
    //             crate::vehicle::Direction::EastToSouth => {
    //                 if v1.x > 535.0 { (-1.0, 0.0) } else { (0.0, 1.0) }
    //             },
    //         };

    //         let (v2_dx, v2_dy) = match v2.direction {
    //             crate::vehicle::Direction::SouthToNorth => (0.0, -1.0),
    //             crate::vehicle::Direction::NorthToSouth => (0.0, 1.0),
    //             crate::vehicle::Direction::WestToEast => (1.0, 0.0),
    //             crate::vehicle::Direction::EastToWest => (-1.0, 0.0),
    //             crate::vehicle::Direction::SouthToEast => {
    //                 if v2.y > 610.0 { (0.0, -1.0) } else { (1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::SouthToWest => {
    //                 if v2.y > 370.0 { (0.0, -1.0) } else { (-1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::NorthToEast => {
    //                 if v2.y < 450.0 { (0.0, 1.0) } else { (1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::NorthToWest => {
    //                 if v2.y < 210.0 { (0.0, 1.0) } else { (-1.0, 0.0) }
    //             },
    //             crate::vehicle::Direction::WestToNorth => {
    //                 if v2.x < 612.0 { (1.0, 0.0) } else { (0.0, -1.0) }
    //             },
    //             crate::vehicle::Direction::WestToSouth => {
    //                 if v2.x < 370.0 { (1.0, 0.0) } else { (0.0, 1.0) }
    //             },
    //             crate::vehicle::Direction::EastToNorth => {
    //                 if v2.x > 775.0 { (-1.0, 0.0) } else { (0.0, -1.0) }
    //             },
    //             crate::vehicle::Direction::EastToSouth => {
    //                 if v2.x > 535.0 { (-1.0, 0.0) } else { (0.0, 1.0) }
    //             },
    //         };

    //          let v1_future_x = v1.x + (v1_dx * v1.velocity * future_steps as f32);
    //          let v1_future_y = v1.y + (v1_dy * v1.velocity * future_steps as f32);
    //          let v2_future_x = v2.x + (v2_dx * v2.velocity * future_steps as f32);
    //          let v2_future_y = v2.y + (v2_dy * v2.velocity * future_steps as f32);

    //          let future_distance = ((v1_future_x - v2_future_x).powi(2) + (v1_future_y - v2_future_y)).sqrt();
    //          future_distance < 100.0
    //     } else {
    //         false
    //     }
    // }

//     pub fn adjust_velocity(&self, vehicle: &mut Vehicle, other_vehicles: &[Vehicle]) {
//         let mut target_velocity = self.normal_velocity;
//         //let mut closest_distance = f32::INFINITY;
//         let mut should_brake = false;

//         // Check distance to all other vehicles
//         for other in other_vehicles {
//              if other.id == vehicle.id {
//                 continue; // skip felf
//              }

//              let distance = Self::distance_between(vehicle, other);

//              // Emergency break if too close
//              if distance < self.safety_distance {
//                 should_brake = true;
//                 target_velocity = 0.3;
//                 break;
//              }
//              // Slow down if getting close
//               else if distance < self.brake_distance {
//                 let slowdown_factor = (distance - self.safety_distance) / 
//                                     (self.brake_distance - self.safety_distance);
//                 target_velocity = self.min_velocity + 
//                                 (self.normal_velocity - self.min_velocity) * slowdown_factor;
//              }
//              // If vehicles will collide
//              else if Self::vehicles_will_collide(vehicle, other) {
//                should_brake = true;
//                target_velocity = self.min_velocity;
//                println!("Vehicle {} avoiding collision with {}", vehicle.id, other.id);
//              }
//         }

//         // Apply velocity change
//         if should_brake {
//             vehicle.velocity = vehicle.velocity * 0.85; // Quick brake
//         } else {
//             // Smooth velocity changes
//             let velocity_change = target_velocity - vehicle.velocity;
//             vehicle.velocity += velocity_change * 0.12;
//         }

//         // Clamp to valid range
//         vehicle.velocity = vehicle.velocity.clamp(0.2, self.max_velocity);
//     }
 }