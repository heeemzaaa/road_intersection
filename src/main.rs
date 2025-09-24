use macroquad::prelude::*;
pub mod vehicule;

use vehicule::*;

#[macroquad::main("Road Intersection")]
async fn main() {
    let mut vehicles: Vec<Vehicle> = Vec::new();

    loop {
        draw_rectangle(screen_width() / 2.0 - 50., 0.0, 100., screen_height(), GRAY);

        draw_line(
            screen_width() / 2.,
            0.,
            screen_width() / 2.,
            screen_height() / 2. - 50.,
            1.,
            WHITE,
        );
        draw_line(
            screen_width() / 2.,
            screen_height() / 2. + 50.,
            screen_width() / 2.,
            screen_height(),
            1.,
            WHITE,
        );

        draw_rectangle(
            0.0,
            screen_height() / 2.0 - 50.0,
            screen_width(),
            100.,
            GRAY,
        );
        draw_line(
            0.,
            screen_height() / 2.,
            screen_width() / 2. - 50.,
            screen_height() / 2.,
            1.,
            WHITE,
        );
        draw_line(
            screen_width() / 2. + 50.,
            screen_height() / 2.,
            screen_width(),
            screen_height() / 2.,
            1.,
            WHITE,
        );

        if is_key_pressed(KeyCode::Up) {
            vehicles.push(Vehicle::new(SpawnSide::Down, random_color(), 15.0));
        }
        if is_key_pressed(KeyCode::Down) {
            vehicles.push(Vehicle::new(SpawnSide::Up, random_color(), -35.0));
        }
        if is_key_pressed(KeyCode::Left) {
            vehicles.push(Vehicle::new(SpawnSide::Right, random_color(), -25.0));
        }
        if is_key_pressed(KeyCode::Right) {
            vehicles.push(Vehicle::new(SpawnSide::Left, random_color(), 25.0));
        }

        for v in vehicles.iter_mut() {
            v.update();
            v.draw();
        }

        next_frame().await;
    }
}

fn random_color() -> Color {
    match rand::gen_range(0, 3) {
        0 => YELLOW,
        1 => BLUE,
        _ => BLACK,
    }
}
