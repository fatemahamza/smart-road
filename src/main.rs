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

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    map.vehicle_manager.show_statistics();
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
                    map.spawn_vehicle(Direction::SouthToNorth);
                    println!("Spawned vehicle from South to North");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    map.spawn_vehicle(Direction::NorthToSouth);
                    println!("Spawned vehicle from North to South");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    map.spawn_vehicle(Direction::WestToEast);
                    println!("Spawned vehicle from West to East");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    map.spawn_vehicle(Direction::EastToWest);
                    println!("Spawned vehicle from East to West");
                }
                // Event::KeyDown {
                //     keycode: Some(Keycode::V),
                //     ..
                // } => {
                //     map.spawn_vehicle(Direction::EastToSouth);
                //     println!("tsesy ");
                // }//for testing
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
