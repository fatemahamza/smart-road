use sdl2::render::Canvas;
use sdl2::video::Window;
use super::renderer::RoadRenderer;

pub struct Map {
    road_renderer: RoadRenderer,
}

impl Map {
    pub fn new() -> Self {
        Map {
            road_renderer: RoadRenderer::new(),
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        self.road_renderer.render(canvas)?;
        Ok(())
    }
}