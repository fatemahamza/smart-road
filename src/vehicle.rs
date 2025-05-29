#[derive(Debug, Clone)]
pub struct Vehicle {
    pub id: usize,
    pub direction: Direction,
    pub route: Route,
    pub velocity: f32,
    pub distance: f32,
    pub time: f32,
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
