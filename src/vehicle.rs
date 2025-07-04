use rand::Rng;

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub id: usize,
    pub direction: Direction,
    pub route: Route,
    pub velocity: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone)]
pub enum Route {
    Left,
    Straight,
    Right,
}

impl Vehicle {
    pub fn new(direction: Direction) -> Self {
        let mut rng = rand::thread_rng();
        let route = match rng.gen_range(0..3) {
            0 => Route::Left,
            1 => Route::Straight,
            _ => Route::Right,
        };

        let velocity = match rng.gen_range(0..3) {
            0 => 1.0,
            1 => 2.0,
            _ => 3.0,
        };

        let (x, y) = match direction {
            Direction::South => (700.0, 800.0), // North to South
            Direction::North => (460.0, 0.0), // South to North
            Direction::West => (-100.0, 530.0), // West to East 
            Direction::East => (1300.0, 290.0), // East to West 
        };

        Vehicle {
            id: 0, 
            direction,
            route,
            velocity,
            x,
            y,
        }
    }
}
