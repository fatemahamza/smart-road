use sdl2::video::Window;
use crate::ui::renderer::RoadRenderer;
use crate::ui::vehicle_manager::VehicleManager;
use crate::vehicle;
use sdl2::image::LoadTexture;
use sdl2::render::{Texture, TextureCreator};
use sdl2::video::WindowContext;

pub struct Map<'a> {
    road_renderer: RoadRenderer,
    pub vehicle_manager: VehicleManager,
    vehicle_texture: Texture<'a>,
}

impl<'a> Map<'a> {
    pub fn new(texture_creator: &'a TextureCreator<WindowContext>) -> Result<Self, String> {
        let road_renderer = RoadRenderer::new();
        let vehicle_manager = VehicleManager::new();
        
        let vehicle_texture = texture_creator.load_texture("assets/car.png")?;

        Ok(Map {
            road_renderer,
            vehicle_manager,
            vehicle_texture,
        })
    }

    pub fn spawn_vehicle(&mut self, direction: vehicle::Direction) {
        self.vehicle_manager.spawn_vehicle(direction);
    }

    pub fn spawn_random_vehicle(&mut self) {
        self.vehicle_manager.spawn_random_vehicle();
    }

    pub fn update(&mut self) {
        self.vehicle_manager.update();
    }

    pub fn render(&self, canvas: &mut sdl2::render::Canvas<Window>) -> Result<(), String> {
        self.road_renderer.render(canvas)?;
        self.vehicle_manager.render(canvas, &self.vehicle_texture)?;
        Ok(())
    }
}