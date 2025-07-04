use crate::vehicle::Vehicle;

pub struct Physics {
    pub min_velocity: f32,
    pub normal_velocity: f32,
    pub max_velocity: f32,
    pub safety_distance: f32,
    pub brake_distance: f32,
}

impl Physics {
    pub fn new() -> Self {
        Physics {
            min_velocity: 0.5,
            normal_velocity: 2.0,
            max_velocity: 3.5,
            safety_distance: 80.0,
            brake_distance: 120.0,
        }
    }

    pub fn distance_between(v1: &Vehicle, v2: &Vehicle) -> f32 {
        ((v1.x - v2.x).powi(2) + (v1.y - v2.y).powi(2)).sqrt()
    }

    pub fn vehicles_will_collide(v1: &Vehicle, v2: &Vehicle) -> bool {
        // Check if vehicles are on collision course
        let distance = Self::distance_between(v1, v2);

        // If already too close 
        if distance < 60.0 {
            return true;
        }

        // Predict future positions
        let future_steps = 30; // look ahead 30 frames

        let v1_future_x = v1.x + (v1.velocity * future_steps as f32);
        let v1_future_y = v1.y + (v1.velocity * future_steps as f32);
        let v2_future_x = v2.x + (v1.velocity * future_steps as f32);
        let v2_future_y = v2.y + (v1.velocity * future_steps as f32);

        let future_distance = ((v1_future_x - v2_future_x).powi(2) + (v1_future_y - v2_future_y)).sqrt();
        future_distance < 70.0
    }

    pub fn adjust_velocity(&self, vehicle: &mut Vehicle, other_vehicles: &[Vehicle]) {
        let mut target_velocity = self.normal_velocity;
        let mut closest_distance = f32::INFINITY;

        // Check distance to all other vehicles
        for other in other_vehicles {
             if other.id == vehicle.id {
                continue; // skip felf
             }

             let distance = Self::distance_between(vehicle, other);

             if distance < closest_distance {
                closest_distance = distance;
             }

             // If too close, slow down significantly
             if distance < self.safety_distance {
                target_velocity = self.min_velocity;
             }
             // If getting close, start slowing down
             else if distance < self.brake_distance {
                // Gradual slowdown based on distance
                let slowdown_factor = (distance - self.safety_distance) / (self.brake_distance - self.safety_distance);
                target_velocity = self.min_velocity + (self.normal_velocity - self.min_velocity) * slowdown_factor;
             }
        }

        // Smooth velocity changes
        let velocity_change = target_velocity - vehicle.velocity;
        vehicle.velocity += velocity_change * 0.1; // gradual adjustment

        // Clamp to valid range
        vehicle.velocity = vehicle.velocity.clamp(self.min_velocity, self.max_velocity);
    }
}