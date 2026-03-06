use crate::move_encoder::Move;
use crate::move_generator;
use crate::move_list::MoveList;
use crate::position::{Color, Piece, Position, Undo};
use crate::pseudo_moves::PSEUDO;
use macroquad::color::Color as UiColor;
use macroquad::prelude::*;

const LIGHT_SQUARE: UiColor = UiColor::from_rgba(240, 217, 181, 255);
const DARK_SQUARE: UiColor = UiColor::from_rgba(43, 113, 106, 255);

pub struct Ui {
    selection: Option<Selection>,
    markers: u64,
    textures: PieceTextures,
    square_size: f32,
    undos: Vec<Undo>,
    promo_selection: Option<PromoSelection>,
}

struct PromoSelection {
    options: Vec<Move>,
    choice: Option<Move>,
}

impl PromoSelection {
    fn new(options: Vec<Move>) -> Self {
        Self {
            options,
            choice: None,
        }
    }
}

struct Selection {
    sq: u8,
    legal_moves: MoveList,
}

struct PieceTextures {
    white: Vec<Texture2D>,
    black: Vec<Texture2D>,
}

impl PieceTextures {
    async fn load() -> Self {
        let mut white: Vec<Texture2D> = Vec::with_capacity(6);
        let mut black: Vec<Texture2D> = Vec::with_capacity(6);

        let files_white = [
            "white-pawn",
            "white-knight",
            "white-bishop",
            "white-rook",
            "white-queen",
            "white-king",
        ];
        let files_black = [
            "black-pawn",
            "black-knight",
            "black-bishop",
            "black-rook",
            "black-queen",
            "black-king",
        ];

        for file in files_white.iter() {
            let texture = load_texture(&format!("assets/pieces/{file}.png"))
                .await
                .unwrap();
            texture.set_filter(FilterMode::Nearest);
            white.push(texture);
        }

        for file in files_black.iter() {
            let texture = load_texture(&format!("assets/pieces/{file}.png"))
                .await
                .unwrap();
            texture.set_filter(FilterMode::Nearest);
            black.push(texture);
        }
        Self { white, black }
    }

    fn get(&self, color: Color, piece: Piece) -> &Texture2D {
        let i = piece.idx();
        match color {
            Color::White => self.white.get(i).unwrap(),
            Color::Black => self.black.get(i).unwrap(),
        }
    }
}

impl Ui {
    pub async fn new() -> Self {
        let textures = PieceTextures::load().await;
        Self {
            textures,
            selection: None,
            markers: 0,
            square_size: screen_width() / 8.0,
            undos: vec![],
            promo_selection: None,
        }
    }

    pub fn update(&mut self, pos: &mut Position) {
        let (mx, my) = mouse_position();

        if let Some(promo_selection) = self.promo_selection.as_mut() {
            if let Some(m) = promo_selection.choice {
                self.promo_selection = None;
                self.undos.push(pos.make_move(&m));
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(sq) = self.sq_at(mx, my) {
                self.handle_click(pos, sq);
            }
        }

        if is_key_pressed(KeyCode::Left) {
            if let Some(undo) = self.undos.pop() {
                pos.unmake_move(undo);
            }
        }
    }

    fn handle_click(&mut self, pos: &mut Position, clicked_sq: u8) {
        if let Some(_) = self.promo_selection {
            return;
        }
        if let Some(Selection { sq, legal_moves }) = self.selection {
            let moves: Vec<Move> = legal_moves
                .iter()
                .filter(|m| m.to() == clicked_sq)
                .collect();
            if moves.len() == 1 {
                self.undos.push(pos.make_move(moves.first().unwrap()));
            } else if moves.len() > 1 {
                self.promo_selection = Some(PromoSelection::new(moves));
            }
            self.selection = None;
        } else if (1u64 << clicked_sq) & pos.occ(pos.stm) != 0 {
            self.selection = Some(Selection {
                sq: clicked_sq,
                legal_moves: move_generator::from_square(clicked_sq, pos),
            })
        } else {
            self.selection = None;
        }
    }

    fn sq_at(&self, sx: f32, sy: f32) -> Option<u8> {
        if sx > screen_width() || sy > screen_height() {
            return None;
        }
        let sq: u8 = (7 - (sy / self.square_size) as u8) * 8 + (sx / self.square_size) as u8;
        Some(sq)
    }

    fn sq_to_screen(&self, sq: u8) -> (f32, f32) {
        let file = (sq % 8) as f32;
        let rank = (7 - sq / 8) as f32;

        (self.square_size * file, self.square_size * rank)
    }

    pub fn draw(&mut self, pos: &Position) {
        clear_background(WHITE);
        self.draw_board();
        self.draw_markers();
        self.draw_pieces(pos);
        self.handle_promo_selection(pos);
    }

    fn draw_board(&self) {
        let sq_size = self.square_size;
        for sq in 0..64 {
            let (x, y) = self.sq_to_screen(sq);
            let color = if (sq % 8 + sq / 8) % 2 == 0 {
                LIGHT_SQUARE
            } else {
                DARK_SQUARE
            };
            draw_rectangle(x, y, sq_size, sq_size, color);
        }
    }

    fn draw_markers(&self) {
        if let Some(Selection { sq, legal_moves }) = self.selection {
            for lm in legal_moves.iter() {
                let (x, y) = self.sq_to_screen(lm.to());
                if lm.is_capture() {
                    self.draw_circle(x, y);
                } else {
                    self.draw_marker(x, y);
                }
            }
        }
    }

    fn draw_marker(&self, x: f32, y: f32) {
        let square_size = self.square_size;
        let x = x + square_size / 2.0;
        let y = y + square_size / 2.0;
        let radius = square_size / 4.0;
        let color = RED;
        draw_circle(x, y, radius, color);
    }

    fn draw_circle(&self, x: f32, y: f32) {
        let square_size = self.square_size;
        let x = x + square_size / 2.0;
        let y = y + square_size / 2.0;
        let thickness = 10f32;
        let radius = square_size / 2.0 - thickness;
        let color = RED;
        draw_circle_lines(x, y, radius, thickness, color);
    }

    fn draw_pieces(&self, pos: &Position) {
        for sq in 0..64u8 {
            if let Some((color, piece)) = pos.piece_at_sq(sq) {
                let texture = self.textures.get(color, piece);
                let (x, y) = self.sq_to_screen(sq);

                draw_texture_ex(
                    &texture,
                    x,
                    y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(self.square_size, self.square_size)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn handle_promo_selection(&mut self, pos: &Position) {
        if let Some(promo_selection) = self.promo_selection.as_mut() {
            let square_size = self.square_size;
            let options = &promo_selection.options;
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                macroquad::color::Color::new(0.0, 0.0, 0.0, 0.5),
            );

            let width = square_size * options.len() as f32;
            let height = square_size;
            let x = (screen_width() - width) / 2.0;
            let y = (screen_height() - height) / 2.0;
            draw_rectangle(x, y, width, height, WHITE);

            for (i, m) in options.iter().enumerate() {
                let (color, _) = pos.piece_at_sq(m.from()).unwrap();
                let promo_piece = m.promotion().piece();
                let texture = self.textures.get(color, promo_piece);
                let x = x + square_size * i as f32;
                let (mx, my) = mouse_position();
                let hovered = mx >= x && mx <= x + square_size && my >= y && my <= y + square_size;
                if hovered {
                    draw_rectangle(x, y, square_size, square_size, LIGHTGRAY);
                    if is_mouse_button_pressed(MouseButton::Left) {
                        promo_selection.choice = Some(*m);
                    }
                }

                draw_texture_ex(
                    &texture,
                    x,
                    y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(square_size, square_size)),
                        ..Default::default()
                    },
                );
            }
        }
    }
}
