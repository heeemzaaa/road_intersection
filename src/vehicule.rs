use macroquad::prelude::*;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SpawnSide {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Vehicle {
    pub x: f32,
    pub y: f32,
    pub color: Color,
    pub spawn_side: SpawnSide,
    pub direction: Option<&'static str>,
    pub turning: bool,
    pub lane_offset: f32,
}

impl Vehicle {
    pub fn new(spawn_side: SpawnSide, color: Color, lane_offset: f32) -> Self {
        let (x, y) = match spawn_side {
            SpawnSide::Up => (screen_width() / 2.0 + lane_offset, -40.0),
            SpawnSide::Down => (screen_width() / 2.0 + lane_offset, screen_height() + 40.0),
            SpawnSide::Left => (-40.0, screen_height() / 2.0 + lane_offset),
            SpawnSide::Right => (screen_width() + 40.0, screen_height() / 2.0 + lane_offset),
        };
        Self {
            x,
            y,
            color,
            spawn_side,
            direction: None,
            turning: false,
            lane_offset,
        }
    }

    pub fn update(&mut self) {
        let mid_x = screen_width() / 2.0;
        let mid_y = screen_height() / 2.0;

        match self.spawn_side {
            SpawnSide::Down => {
                if self.y > mid_y {
                    self.y -= 2.0;
                } else {
                    self.apply_direction("vertical");
                }
            }
            SpawnSide::Up => {
                if self.y < mid_y {
                    self.y += 2.0;
                } else {
                    self.apply_direction("vertical");
                }
            }
            SpawnSide::Left => {
                if self.x < mid_x {
                    self.x += 2.0;
                } else {
                    self.apply_direction("horizontal");
                }
            }
            SpawnSide::Right => {
                if self.x > mid_x {
                    self.x -= 2.0;
                } else {
                    self.apply_direction("horizontal");
                }
            }
        }
    }

    fn apply_direction(&mut self, axis: &str) {
        if self.direction.is_none() {
            self.direction = Some(Self::pick_direction(&self.color));
        }

        let new_lane_offset = match (self.spawn_side, self.direction.unwrap()) {
            (SpawnSide::Down, "right") => 25.0,
            (SpawnSide::Down, "left") => -25.0,
            (SpawnSide::Up, "right") => 25.0,
            (SpawnSide::Up, "left") => -25.0,
            (SpawnSide::Left, "up") => -35.0,
            (SpawnSide::Left, "down") => 15.0,
            (SpawnSide::Right, "up") => -35.0,
            (SpawnSide::Right, "down") => 15.0,
            _ => self.lane_offset,
        };

        match (self.direction.unwrap(), axis, self.spawn_side) {
            // straight movement
            ("straight", "vertical", _) => {
                self.y += if self.spawn_side == SpawnSide::Up {
                    2.0
                } else {
                    -2.0
                };
                self.x = screen_width() / 2.0 + self.lane_offset;
            }
            ("straight", "horizontal", _) => {
                self.x += if self.spawn_side == SpawnSide::Left {
                    2.0
                } else {
                    -2.0
                };
                self.y = screen_height() / 2.0 + self.lane_offset;
            }

            // turning cases
            ("left", "vertical", _) => {
                self.x -= 2.0;
                self.y = screen_height() / 2.0 + new_lane_offset;
            }
            ("left", "horizontal", _) => {
                self.y -= 2.0;
                self.x = screen_width() / 2.0 + new_lane_offset;
            }
            ("right", "vertical", SpawnSide::Up) => {
                // FIXED: from top going right
                self.x += 2.0;
                self.y = screen_height() / 2.0 + new_lane_offset;
            }
            ("right", "vertical", SpawnSide::Down) => {
                // FIXED: from bottom going right
                self.x += 2.0;
                self.y = screen_height() / 2.0 + new_lane_offset;
            }
            ("right", "horizontal", SpawnSide::Left) => {
                self.y += 2.0;
                self.x = screen_width() / 2.0 + new_lane_offset;
            }
            ("right", "horizontal", SpawnSide::Right) => {
                self.y -= 2.0;
                self.x = screen_width() / 2.0 + new_lane_offset;
            }

            _ => {}
        }
    }

    pub fn draw(&self) {
        draw_rectangle(self.x - 10.0, self.y - 20.0, 40.0, 40.0, self.color);
    }

    fn pick_direction(color: &Color) -> &'static str {
        if *color == YELLOW {
            "left"
        } else if *color == BLUE {
            "right"
        } else {
            "straight"
        }
    }
}
