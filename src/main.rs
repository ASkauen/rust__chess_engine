use macroquad::prelude::*;

use crate::{position::Position, ui::Ui};
mod attack_maps;
mod check_state;
mod magic_bitboards;
mod mask;
mod move_encoder;
mod move_generator;
mod move_list;
mod perft;
mod position;
mod pseudo_moves;
mod ui;

const W: f32 = 1000.0;
const H: f32 = W;

fn window_conf() -> Conf {
    Conf {
        window_title: "Chess".to_string(),
        window_width: 1000,
        window_height: 1000,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut ui = Ui::new().await;
    let mut pos = Position::new();
    let mut pos =
        Position::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".into());
    loop {
        force_window_size();
        ui.update(&mut pos);
        ui.draw(&pos);
        next_frame().await
    }
}

fn force_window_size() {
    if screen_width() != W || screen_height() != H {
        request_new_screen_size(W, H);
    }
}
