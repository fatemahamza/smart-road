use sdl2::event::Event;
use sdl2::image::InitFlag;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;

mod intersection;
mod physics;
mod ui;
mod vehicle;

use ui::map::Map;
use vehicle::Direction;

pub fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let _image_context = sdl2::image::init(InitFlag::PNG)?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let font = ttf_context.load_font("./assets/roboto.ttf", 18)?;

    let window = video_subsystem
        .window("Smart Road", 1200, 900)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;

    let texture_creator = canvas.texture_creator();
    let mut map = Map::new(&texture_creator)?;
    let mut event_pump = sdl_context.event_pump()?;
    let mut spawn_timer = 0;
    let mut spawning = false;
    
    // Add cooldown timers for each direction
    let mut last_spawn_up = 0u32;
    let mut last_spawn_down = 0u32;
    let mut last_spawn_right = 0u32;
    let mut last_spawn_left = 0u32;
    let mut frame_count = 0u32;
    let spawn_cooldown = 60; // 60 frames = 1 second cooldown

    'running: loop {
        frame_count += 1;
        
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    let stats_text = map.vehicle_manager.get_statistics_string();
                    show_statistics_screen(&mut canvas, &ttf_context, &font, &stats_text)?;
                    break 'running;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => {
                    spawning = !spawning;
                    println!(
                        "Continuous spawning {}",
                        if spawning { "ON" } else { "OFF" }
                    );
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    // Check cooldown before spawning
                    if frame_count - last_spawn_up >= spawn_cooldown {
                        map.spawn_vehicle(Direction::SouthToNorth);
                        last_spawn_up = frame_count;
                        println!("Spawned vehicle from South to North");
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    if frame_count - last_spawn_down >= spawn_cooldown {
                        map.spawn_vehicle(Direction::NorthToSouth);
                        last_spawn_down = frame_count;
                        println!("Spawned vehicle from North to South");
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    if frame_count - last_spawn_right >= spawn_cooldown {
                        map.spawn_vehicle(Direction::WestToEast);
                        last_spawn_right = frame_count;
                        println!("Spawned vehicle from West to East");
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    if frame_count - last_spawn_left >= spawn_cooldown {
                        map.spawn_vehicle(Direction::EastToWest);
                        last_spawn_left = frame_count;
                        println!("Spawned vehicle from East to West");
                    }
                }
                _ => {}
            }
        }

        if spawning {
            spawn_timer += 1;
            if spawn_timer >= 180 {
                map.spawn_random_vehicle();
                spawn_timer = 0;
            }
        }

        map.update();
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        map.render(&mut canvas)?;
        canvas.present();
    }

    Ok(())
}

fn show_statistics_screen(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    ttf_context: &sdl2::ttf::Sdl2TtfContext,
    font: &sdl2::ttf::Font,
    stats_text: &str,
) -> Result<(), String> {
    use sdl2::pixels::Color;
    use sdl2::rect::Rect;

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();

    let texture_creator = canvas.texture_creator();
    let lines: Vec<&str> = stats_text.lines().collect();

    for (i, line) in lines.iter().enumerate() {
        let surface = font
            .render(line)
            .blended(Color::WHITE)
            .map_err(|e| e.to_string())?;
        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .map_err(|e| e.to_string())?;

        let target = Rect::new(50, 50 + i as i32 * 30, surface.width(), surface.height());
        canvas.copy(&texture, None, Some(target))?;
    }

    canvas.present();

    // Wait a few seconds so the user can read
    std::thread::sleep(std::time::Duration::from_secs(10));
    Ok(())
}