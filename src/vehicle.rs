use rand::Rng;

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    SouthToNorth,   // Straight up
    NorthToSouth,   // Straight down
    WestToEast,     // Straight right
    EastToWest,     // Straight left
    SouthToEast,    //  bottom to right
    SouthToWest,    //  bottom to left
    NorthToEast,    //  top to right
    NorthToWest,    //  top to left
    WestToNorth,    //  left to top
    WestToSouth,    //  left to bottom
    EastToNorth,    //  right to top
    EastToSouth,    //  right to bottom
}

#[derive(Debug, Clone, Copy)]
pub enum Route {
    Left,
    Straight,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub struct Vehicle {
    pub id: usize,
    pub direction: Direction,
    pub route: Route,
    pub velocity: f32,
    pub x: f32,
    pub y: f32,
}

impl Vehicle {
    pub fn new(direction: Direction) -> Self {
        // let mut rng = rand::thread_rng();
        // let velocity = 2.0;
        let velocity = match rand::thread_rng().gen_range(0..3) {
            0 => 1.5, // slow
            1 => 2.0, // meduim
            _ => 2.5, // fast
        };

        let (x, y) = match direction {
            Direction::SouthToNorth => (700.0, 800.0),
            Direction::NorthToSouth => (460.0, -110.0),
            Direction::WestToEast => (-100.0, 530.0),
            Direction::EastToWest => (1300.0, 290.0),
            Direction::SouthToEast => (770.0, 900.0),
            Direction::SouthToWest => (620.0, 900.0),
            Direction::NorthToEast => (540.0, -110.0),
            Direction::NorthToWest => (370.0, -110.0),
            Direction::WestToNorth => (-100.0, 450.0),
            Direction::WestToSouth => (-100.0, 610.0),
            Direction::EastToNorth => (1300.0, 210.0),
            Direction::EastToSouth => (1300.0, 370.0),
        };

        Vehicle {
            id: 0,
            direction,
            route: Route::Straight,
            velocity,
            x,
            y,
        }
    }

    pub fn new_random() -> Self {
        let mut rng = rand::thread_rng();
        let direction = match rng.gen_range(0..12) {
            0 => Direction::SouthToNorth,
            1 => Direction::NorthToSouth,
            2 => Direction::WestToEast,
            3 => Direction::EastToWest,
            4 => Direction::SouthToEast,
            5 => Direction::SouthToWest,
            6 => Direction::NorthToEast,
            7 => Direction::NorthToWest,
            8 => Direction::WestToNorth,
            9 => Direction::WestToSouth,
            10 => Direction::EastToNorth,
            _ => Direction::EastToSouth,
        };
        
        Self::new(direction)
    }
}