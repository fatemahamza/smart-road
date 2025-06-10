use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;

pub struct RoadRenderer {
    lane_width: i32,
    road_width: i32,
    center_x: i32,
    center_y: i32,
    road_color: Color,
    line_color: Color,
    arrow_color: Color,
}

impl RoadRenderer {
    pub fn new() -> Self {
        RoadRenderer {
            lane_width: 80,
            road_width: 80 * 6,
            center_x: 600,
            center_y: 450,
            road_color: Color::RGB(80, 80, 80),
            line_color: Color::RGB(200, 200, 200),
            arrow_color: Color::RGB(160, 160, 160),
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        self.draw_road_base(canvas)?;
        self.draw_lane_markings(canvas)?;
        self.draw_traffic_arrows(canvas)?;
        Ok(())
    }

    fn draw_road_base(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        canvas.set_draw_color(self.road_color);

        let v_road_left = self.center_x - self.road_width / 2;
        let _v_road_right = self.center_x + self.road_width / 2; 
        let h_road_top = self.center_y - self.road_width / 2;
        let _h_road_bottom = self.center_y + self.road_width / 2; 

        canvas.fill_rect(Rect::new(v_road_left, 0, self.road_width as u32, 900))?;

        canvas.fill_rect(Rect::new(0, h_road_top, 1200, self.road_width as u32))?;

        Ok(())
    }

    fn draw_lane_markings(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        canvas.set_draw_color(self.line_color);

        let v_road_left = self.center_x - self.road_width / 2;
        let v_road_right = self.center_x + self.road_width / 2;
        let h_road_top = self.center_y - self.road_width / 2;
        let h_road_bottom = self.center_y + self.road_width / 2;

        for i in 1..6 {
            let lane_x = v_road_left + (self.lane_width * i);
            for y in (0..h_road_top).step_by(40) {
                if y + 20 < h_road_top {
                    canvas.fill_rect(Rect::new(lane_x, y, 2, 20))?;
                }
            }
            for y in ((h_road_bottom + 20)..900).step_by(40) {
                if y < 900 {
                    canvas.fill_rect(Rect::new(lane_x, y, 2, 20))?;
                }
            }
        }

        for i in 1..6 {
            let lane_y = h_road_top + (self.lane_width * i);
            for x in (0..v_road_left).step_by(40) {
                if x + 20 < v_road_left {
                    canvas.fill_rect(Rect::new(x, lane_y, 20, 2))?;
                }
            }
            for x in ((v_road_right + 20)..1200).step_by(40) {
                if x < 1200 {
                    canvas.fill_rect(Rect::new(x, lane_y, 20, 2))?;
                }
            }
        }

        Ok(())
    }

    fn draw_traffic_arrows(&self, canvas: &mut Canvas<Window>) -> Result<(), String> {
        canvas.set_draw_color(self.arrow_color);

        let arrow_size = 20;
        let v_road_left = self.center_x - self.road_width / 2;
        let v_road_right = self.center_x + self.road_width / 2;
        let h_road_top = self.center_y - self.road_width / 2;
        let h_road_bottom = self.center_y + self.road_width / 2;

        let top_arrow_y = h_road_top - 30;
        let top_lane4_x = self.center_x - self.lane_width / 2;
        let top_lane5_x = self.center_x - self.lane_width - self.lane_width / 2;
        let top_lane6_x = self.center_x - 2 * self.lane_width - self.lane_width / 2;

        self.draw_arrow_right(canvas, top_lane4_x, top_arrow_y, arrow_size)?;
        self.draw_arrow_down(canvas, top_lane5_x, top_arrow_y, arrow_size)?;
        self.draw_arrow_left(canvas, top_lane6_x, top_arrow_y, arrow_size)?;

        let bottom_arrow_y = h_road_bottom + 30;
        let bottom_lane1_x = self.center_x + self.lane_width / 2;
        let bottom_lane2_x = self.center_x + self.lane_width + self.lane_width / 2;
        let bottom_lane3_x = self.center_x + 2 * self.lane_width + self.lane_width / 2;

        self.draw_arrow_right(canvas, bottom_lane1_x, bottom_arrow_y, arrow_size)?;
        self.draw_arrow_up(canvas, bottom_lane2_x, bottom_arrow_y, arrow_size)?;
        self.draw_arrow_left(canvas, bottom_lane3_x, bottom_arrow_y, arrow_size)?;

        let left_arrow_x = v_road_left - 30;
        let left_lane4_y = self.center_y + self.lane_width / 2;
        let left_lane5_y = self.center_y + self.lane_width + self.lane_width / 2;
        let left_lane6_y = self.center_y + 2 * self.lane_width + self.lane_width / 2;

        self.draw_arrow_up(canvas, left_arrow_x, left_lane4_y, arrow_size)?;
        self.draw_arrow_right(canvas, left_arrow_x, left_lane5_y, arrow_size)?;
        self.draw_arrow_down(canvas, left_arrow_x, left_lane6_y, arrow_size)?;

        let right_arrow_x = v_road_right + 30;
        let right_lane1_y = self.center_y - 2 * self.lane_width - self.lane_width / 2;
        let right_lane2_y = self.center_y - self.lane_width - self.lane_width / 2;
        let right_lane3_y = self.center_y - self.lane_width / 2;

        self.draw_arrow_up(canvas, right_arrow_x, right_lane1_y, arrow_size)?;
        self.draw_arrow_left(canvas, right_arrow_x, right_lane2_y, arrow_size)?;
        self.draw_arrow_down(canvas, right_arrow_x, right_lane3_y, arrow_size)?;

        Ok(())
    }

    fn draw_arrow_up(
        &self,
        canvas: &mut Canvas<Window>,
        x: i32,
        y: i32,
        size: i32,
    ) -> Result<(), String> {
        let points = vec![
            Point::new(x, y - size / 2),
            Point::new(x - size / 3, y),
            Point::new(x - size / 6, y),
            Point::new(x - size / 6, y + size / 2),
            Point::new(x + size / 6, y + size / 2),
            Point::new(x + size / 6, y),
            Point::new(x + size / 3, y),
        ];

        self.draw_filled_polygon(canvas, &points)?;
        Ok(())
    }

    fn draw_arrow_down(
        &self,
        canvas: &mut Canvas<Window>,
        x: i32,
        y: i32,
        size: i32,
    ) -> Result<(), String> {
        let points = vec![
            Point::new(x, y + size / 2),
            Point::new(x - size / 3, y),
            Point::new(x - size / 6, y),
            Point::new(x - size / 6, y - size / 2),
            Point::new(x + size / 6, y - size / 2),
            Point::new(x + size / 6, y),
            Point::new(x + size / 3, y),
        ];

        self.draw_filled_polygon(canvas, &points)?;
        Ok(())
    }

    fn draw_arrow_left(
        &self,
        canvas: &mut Canvas<Window>,
        x: i32,
        y: i32,
        size: i32,
    ) -> Result<(), String> {
        let points = vec![
            Point::new(x - size / 2, y),
            Point::new(x, y - size / 3),
            Point::new(x, y - size / 6),
            Point::new(x + size / 2, y - size / 6),
            Point::new(x + size / 2, y + size / 6),
            Point::new(x, y + size / 6),
            Point::new(x, y + size / 3),
        ];

        self.draw_filled_polygon(canvas, &points)?;
        Ok(())
    }

    fn draw_arrow_right(
        &self,
        canvas: &mut Canvas<Window>,
        x: i32,
        y: i32,
        size: i32,
    ) -> Result<(), String> {
        let points = vec![
            Point::new(x + size / 2, y),
            Point::new(x, y - size / 3),
            Point::new(x, y - size / 6),
            Point::new(x - size / 2, y - size / 6),
            Point::new(x - size / 2, y + size / 6),
            Point::new(x, y + size / 6),
            Point::new(x, y + size / 3),
        ];

        self.draw_filled_polygon(canvas, &points)?;
        Ok(())
    }

    fn draw_filled_polygon(
        &self,
        canvas: &mut Canvas<Window>,
        points: &[Point],
    ) -> Result<(), String> {
        if points.len() < 3 {
            return Ok(());
        }

        let min_y = points.iter().map(|p| p.y()).min().unwrap();
        let max_y = points.iter().map(|p| p.y()).max().unwrap();

        for y in min_y..=max_y {
            let mut intersections = Vec::new();

            for i in 0..points.len() {
                let j = (i + 1) % points.len();
                let p1 = points[i];
                let p2 = points[j];

                if (p1.y() <= y && p2.y() > y) || (p2.y() <= y && p1.y() > y) {
                    let x = p1.x() + ((y - p1.y()) * (p2.x() - p1.x())) / (p2.y() - p1.y());
                    intersections.push(x);
                }
            }

            intersections.sort();

            for chunk in intersections.chunks(2) {
                if chunk.len() == 2 {
                    canvas.draw_line(Point::new(chunk[0], y), Point::new(chunk[1], y))?;
                }
            }
        }

        Ok(())
    }
}
