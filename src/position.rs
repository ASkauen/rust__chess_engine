use crate::{check_state::CheckState, mask, move_encoder::Move};

pub const A1: u8 = 0;
pub const A8: u8 = 56;
pub const B1: u8 = 1;
pub const B8: u8 = 57;
pub const C1: u8 = 2;
pub const C8: u8 = 58;
pub const D1: u8 = 3;
pub const D8: u8 = 59;
pub const F1: u8 = 5;
pub const F8: u8 = 61;
pub const G1: u8 = 6;
pub const G8: u8 = 62;
pub const H1: u8 = 7;
pub const H8: u8 = 63;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn other(&self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    #[inline]
    pub fn push_offset(self) -> i8 {
        match self {
            Color::White => 8,
            Color::Black => -8,
        }
    }

    #[inline]
    pub fn double_push_offset(self) -> i8 {
        self.push_offset() * 2
    }

    #[inline]
    pub fn promo_rank(self) -> u8 {
        match self {
            Color::White => 6,
            Color::Black => 1,
        }
    }

    #[inline]
    pub fn start_rank(self) -> u8 {
        match self {
            Color::White => 1,
            Color::Black => 6,
        }
    }

    #[inline]
    pub fn ks_castle_square(self) -> u8 {
        match self {
            Color::White => G1,
            Color::Black => G8,
        }
    }

    #[inline]
    pub fn qs_castle_square(self) -> u8 {
        match self {
            Color::White => C1,
            Color::Black => C8,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Piece {
    Pawn = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
    King = 5,
}

impl Piece {
    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_idx(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Piece::Pawn),
            1 => Some(Piece::Knight),
            2 => Some(Piece::Bishop),
            3 => Some(Piece::Rook),
            4 => Some(Piece::Queen),
            5 => Some(Piece::King),
            _ => None,
        }
    }
}

type Castling = u8;

const WK: Castling = 1 << 0;
const WQ: Castling = 1 << 1;
const BK: Castling = 1 << 2;
const BQ: Castling = 1 << 3;

pub struct Undo {
    move_made: Move,
    castling: u8,
    ep_square: Option<u8>,
    halfmove: u16,
    fullmove: u16,
    stm: Color,
    king_square: [u8; 2],
    captured: Option<Piece>,
}

impl Undo {
    fn new() -> Undo {
        Self {
            move_made: Move::NULL,
            castling: 0,
            ep_square: None,
            halfmove: 0,
            fullmove: 0,
            stm: Color::White,
            king_square: [0, 0],
            captured: None,
        }
    }
}

pub struct Position {
    pub bb: [[u64; 6]; 2],
    pub stm: Color,
    castling: u8,
    pub ep_square: Option<u8>,
    halfmove: u16,
    fullmove: u16,

    pub white_occ: u64,
    pub black_occ: u64,
    pub occ: u64,
    pub king_square: [u8; 2],
    pub check_state: CheckState,
}

impl Position {
    pub fn new() -> Self {
        let fen = String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        Self::from_fen(fen)
    }

    pub fn make_move(&mut self, m: &Move) -> Undo {
        let mut undo = Undo::new();
        undo.move_made = m.clone();
        undo.castling = self.castling;
        undo.ep_square = self.ep_square;
        undo.halfmove = self.halfmove;
        undo.fullmove = self.fullmove;
        undo.stm = self.stm;
        undo.king_square = self.king_square;

        let from = m.from();
        let to = m.to();
        let (moving_color, moving_piece) = self.piece_at_sq(from).expect("Invalid move");

        self.bb[moving_color.idx()][moving_piece.idx()] &= !(1u64 << from);
        if m.is_promo() {
            self.bb[moving_color.idx()][m.promotion().piece().idx()] |= 1u64 << to;
        } else {
            self.bb[moving_color.idx()][moving_piece.idx()] |= 1u64 << to;
        }

        if m.is_ep() {
            self.bb[self.stm.other().idx()][Piece::Pawn.idx()] &=
                !(1u64 << (self.ep_square.unwrap() as i8 + self.stm.other().push_offset()));
            undo.captured = Some(Piece::Pawn);
        } else if m.is_capture() {
            let (captured_color, captured_piece) = self.piece_at_sq(to).expect("Invalid move");
            undo.captured = Some(captured_piece);

            if captured_piece == Piece::Rook {
                match to {
                    A1 => self.castling &= !WQ,
                    A8 => self.castling &= !BQ,
                    H1 => self.castling &= !WK,
                    H8 => self.castling &= !BK,
                    _ => (),
                }
            }

            self.bb[captured_color.idx()][captured_piece.idx()] &= !(1u64 << to);
        }

        if moving_piece == Piece::King {
            self.king_square[moving_color.idx()] = to;
            match moving_color {
                Color::White => self.castling &= !(WK | WQ),
                Color::Black => self.castling &= !(BK | BQ),
            }

            if m.is_castle() {
                let (rook_src, rook_dst) = match to {
                    C1 => (A1, D1),
                    G1 => (H1, F1),
                    C8 => (A8, D8),
                    G8 => (H8, F8),
                    _ => unreachable!("Invalid castling destination"),
                };

                self.bb[moving_color.idx()][Piece::Rook.idx()] &= !(1u64 << rook_src);
                self.bb[moving_color.idx()][Piece::Rook.idx()] |= 1u64 << rook_dst;
            }
        } else if moving_piece == Piece::Rook {
            match from {
                A1 => self.castling &= !WQ,
                A8 => self.castling &= !BQ,
                H1 => self.castling &= !WK,
                H8 => self.castling &= !BK,
                _ => (),
            }
        }

        if m.is_double_push() {
            self.ep_square = Some((from as i8 + self.stm.push_offset()) as u8);
        } else {
            self.ep_square = None;
        }

        self.stm = self.stm.other();
        self.update_occ();
        self.update_check_state();
        undo
    }

    pub fn unmake_move(&mut self, undo: Undo) {
        let m = undo.move_made;
        self.castling = undo.castling;
        self.ep_square = undo.ep_square;
        self.stm = undo.stm;
        self.halfmove = undo.halfmove;
        self.fullmove = undo.fullmove;
        self.king_square = undo.king_square;

        let from = m.from();
        let to = m.to();
        let (moving_color, mover) = self.piece_at_sq(to).expect("Undo should have piece at to");

        if m.is_castle() {
            match to {
                C1 => {
                    self.bb[moving_color.idx()][Piece::Rook.idx()] &= !(1u64 << D1);
                    self.bb[moving_color.idx()][Piece::Rook.idx()] |= 1u64 << A1;
                }
                G1 => {
                    self.bb[moving_color.idx()][Piece::Rook.idx()] &= !(1u64 << F1);
                    self.bb[moving_color.idx()][Piece::Rook.idx()] |= 1u64 << H1;
                }
                C8 => {
                    self.bb[moving_color.idx()][Piece::Rook.idx()] &= !(1u64 << D8);
                    self.bb[moving_color.idx()][Piece::Rook.idx()] |= 1u64 << A8;
                }
                G8 => {
                    self.bb[moving_color.idx()][Piece::Rook.idx()] &= !(1u64 << F8);
                    self.bb[moving_color.idx()][Piece::Rook.idx()] |= 1u64 << H8;
                }
                _ => panic!("Invalid castling destination"),
            }
        }

        self.bb[moving_color.idx()][mover.idx()] &= !(1u64 << to);
        if m.is_promo() {
            self.bb[moving_color.idx()][Piece::Pawn.idx()] |= 1u64 << from;
        } else {
            self.bb[moving_color.idx()][mover.idx()] |= 1u64 << from;
        }

        if m.is_capture() {
            let captured_color = moving_color.other();
            let captured = undo.captured.expect("Should have undo.captured");
            if m.is_ep() {
                let cap_sq = (to as i8 + captured_color.push_offset()) as u8;
                self.bb[captured_color.idx()][captured.idx()] |= 1u64 << cap_sq;
            } else {
                self.bb[captured_color.idx()][captured.idx()] |= 1u64 << to;
            }
        }

        self.update_occ();
        self.update_check_state();
    }

    fn update_check_state(&mut self) {
        self.check_state = CheckState::build(self);
    }

    pub fn can_castle_qs(&self, color: Color) -> bool {
        match color {
            Color::White => self.castling & WQ != 0 && self.occ & mask::CASTLING_WQ == 0,
            Color::Black => self.castling & BQ != 0 && self.occ & mask::CASTLING_BQ == 0,
        }
    }

    pub fn can_castle_ks(&self, color: Color) -> bool {
        match color {
            Color::White => self.castling & WK != 0 && self.occ & mask::CASTLING_WK == 0,
            Color::Black => self.castling & BK != 0 && self.occ & mask::CASTLING_BK == 0,
        }
    }

    pub fn piece_at_sq(&self, sq: u8) -> Option<(Color, Piece)> {
        let mask = 1u64 << sq;

        if self.occ & mask == 0 {
            return None;
        }

        let color = if self.white_occ & mask != 0 {
            Color::White
        } else {
            Color::Black
        };

        for idx in 0..6usize {
            if self.bb[color.idx()][idx] & mask != 0 {
                let piece = Piece::from_idx(idx)?;
                return Some((color, piece));
            }
        }

        None
    }

    fn update_occ(&mut self) {
        self.white_occ = self.bb[Color::White.idx()]
            .iter()
            .fold(0, |acc, &bb| acc | bb);

        self.black_occ = self.bb[Color::Black.idx()]
            .iter()
            .fold(0, |acc, &bb| acc | bb);

        self.occ = self.white_occ | self.black_occ;
    }

    pub fn occ(&self, color: Color) -> u64 {
        match color {
            Color::White => self.white_occ,
            Color::Black => self.black_occ,
        }
    }

    pub fn from_fen(fen: String) -> Self {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() != 6 {
            panic!("Invalid FEN")
        }
        let board = parts[0];
        let stm = parts[1];
        let castling = parts[2];
        let ep_square = parts[3];
        let halfmove = parts[4];
        let fullmove = parts[5];

        let mut pos = Self {
            bb: [[0; 6]; 2],
            stm: Color::White,
            castling: 0,
            ep_square: None,
            halfmove: 0,
            fullmove: 1,
            black_occ: 0,
            white_occ: 0,
            occ: 0,
            king_square: [0; 2],
            check_state: CheckState::empty(),
        };

        for (rank_index, rank_str) in board.split("/").enumerate() {
            let rank = 7 - rank_index;
            let mut file: usize = 0;

            for ch in rank_str.chars() {
                if ch.is_ascii_digit() {
                    let gap = ch.to_digit(10).unwrap() as usize;
                    if gap == 0 || gap > 8 {
                        panic!("Invalid FEN digit: {gap}")
                    }

                    file += gap;

                    if file > 8 {
                        panic!("Too many ranks in FEN")
                    }
                    continue;
                }
                let color = if ch.is_uppercase() {
                    Color::White
                } else {
                    Color::Black
                };
                let piece = match ch.to_ascii_lowercase() {
                    'p' => Piece::Pawn,
                    'n' => Piece::Knight,
                    'b' => Piece::Bishop,
                    'r' => Piece::Rook,
                    'q' => Piece::Queen,
                    'k' => Piece::King,
                    _ => panic!("Invalid FEN piece char: {ch}"),
                };

                let sq = (rank * 8 + file) as u8;
                pos.bb[color.idx()][piece.idx()] |= 1u64 << sq;

                if piece == Piece::King {
                    pos.king_square[color.idx()] = sq;
                }

                file += 1;
            }
            if file != 8 {
                panic!("Invalid file length: {file}")
            }
        }

        pos.stm = match stm {
            "w" => Color::White,
            "b" => Color::Black,
            _ => panic!("Invalid side to move: {stm}"),
        };

        if castling != "-" {
            for ch in castling.chars() {
                match ch {
                    'K' => pos.castling |= WK,
                    'Q' => pos.castling |= WQ,
                    'k' => pos.castling |= BK,
                    'q' => pos.castling |= BQ,
                    _ => panic!("Invalid castling right: {ch}"),
                }
            }
        }

        pos.ep_square = if ep_square == "-" {
            None
        } else {
            let bytes = ep_square.as_bytes();
            if bytes.len() != 2 {
                panic!("Invalid EP square: {ep_square}")
            };

            let file_ch = bytes[0] as char;
            let rank_ch = bytes[1] as char;

            let file = match file_ch {
                'a'..'h' => (file_ch as u8 - b'a') as u8,
                _ => panic!("Invalid EP square: {ep_square}"),
            };

            let rank = match rank_ch {
                '3' | '6' => rank_ch.to_digit(10).unwrap() as u8,
                _ => panic!("Invalid EP square: {ep_square}"),
            };

            Some((rank * 8 + file) as u8)
        };

        pos.halfmove = halfmove
            .parse::<u16>()
            .unwrap_or_else(|_| panic!("Invalid halfmove: {halfmove}"));

        pos.fullmove = fullmove
            .parse::<u16>()
            .unwrap_or_else(|_| panic!("Invalid fullmove: {fullmove}"));
        pos.update_occ();
        pos.update_check_state();
        pos
    }
}
