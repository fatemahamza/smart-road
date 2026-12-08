# Smart Road — Autonomous Intersection Simulation in Rust

A traffic simulation where autonomous vehicles cross a four-way intersection **without traffic lights**. A smart intersection manager controls each car's speed so that vehicles pass without collisions and with as little congestion as possible.

## How it works

- **Cross intersection with 12 lanes.** Every road has three lanes (turn right, go straight, turn left), and a car never changes lane or route.
- **Smart intersection manager.** It detects cars approaching the intersection, checks which paths cross, estimates each car's time to arrival, and decides who yields. It then slows down or speeds up vehicles to avoid conflicts.
- **Vehicle physics.** Cars have several velocities with smooth acceleration and braking (`velocity = distance / time`). They keep a safe distance from the car ahead and brake when they get close.
- **Animation.** Cars are drawn from sprites and rotate as they turn, so a right-turning car visibly faces its new direction.

## Statistics

Press **Esc** to end the simulation and open a statistics window showing:

- Total vehicles that passed the intersection
- Max and min velocity reached
- Max and min time to cross the intersection
- Close calls, when two cars broke the safe distance

## Controls

| Key | Action |
|---|---|
| ↑ | Spawn a car from the south |
| ↓ | Spawn a car from the north |
| → | Spawn a car from the west |
| ← | Spawn a car from the east |
| R | Keep spawning random cars |
| Esc | End the simulation and show statistics |

Spamming a key doesn't stack cars on top of each other; spawns are spaced out.

## Getting started

Requires Rust and SDL2 (with `SDL2_image` and `SDL2_ttf`).

```bash
# macOS
brew install sdl2 sdl2_image sdl2_ttf

# Ubuntu/Debian
sudo apt install libsdl2-dev libsdl2-image-dev libsdl2-ttf-dev

cargo run --release
```

## Project structure

```
src/
├── main.rs              # game loop and input
├── intersection.rs      # smart intersection manager: conflicts, priority, yielding
├── physics.rs           # velocity, acceleration, braking, safe distance
├── vehicle.rs           # vehicle state, routes, timing
└── ui/
    ├── map.rs           # roads and lanes
    ├── renderer.rs      # sprites, rotation, statistics window
    └── vehicle_manager.rs
```

## Tech stack

Rust · SDL2 (`sdl2`, `image`, `ttf`) · `rand`

## Team

Built at [Reboot01](https://reboot01.com) by **Fatema Hamza**, **Zainab Madan**, **Haneen Budalama** and **Zainab Abdulla**.
