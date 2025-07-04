use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
use sdl2::image::LoadTexture;

use crate::vehicle::Direction;
use super::renderer::RoadRenderer;
use super::vehicle_manager::VehicleManager;

pub struct Map<'a> {
    road_renderer: RoadRenderer,
    vehicle_manager: VehicleManager,
    car_texture: Texture<'a>,
}

impl<'a> Map<'a> {
    pub fn new(texture_creator: &'a sdl2::render::TextureCreator<sdl2::video::WindowContext>) -> Result<Self, String> {
        let car_texture = texture_creator.load_texture("assets/car.png")?;
        
        Ok(Map {
            road_renderer: RoadRenderer::new(),
            vehicle_manager: VehicleManager::new(),
            car_texture,
        })
    }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        self.vehicle_manager.spawn_vehicle(direction);
    }

    pub fn render(&mut self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        self.road_renderer.render(canvas)?;
        self.vehicle_manager.render(canvas, &self.car_texture)?;
        Ok(())
    }

    pub fn update(&mut self) {
        self.vehicle_manager.update();
    }
}