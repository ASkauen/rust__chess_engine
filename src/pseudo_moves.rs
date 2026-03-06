use once_cell::sync::Lazy;

use crate::{
    mask,
    position::{self, Position},
};

pub struct PseudoMoves {
    pub pawn_attacks: [[u64; 64]; 2],
    pub knight: [u64; 64],
    pub bishop: [u64; 64],
    pub rook: [u64; 64],
    pub queen: [u64; 64],
    pub king: [u64; 64],
}

impl PseudoMoves {
    fn new() -> Self {
        let mut pm = Self {
            pawn_attacks: [[0; 64]; 2],
            knight: [0; 64],
            bishop: [0; 64],
            rook: [0; 64],
            queen: [0; 64],
            king: [0; 64],
        };

        populate(&mut pm);
        pm
    }

    pub fn from_square(&self, pos: &Position, sq: u8) -> u64 {
        if let Some((color, piece)) = pos.piece_at_sq(sq) {
            use position::Piece::*;
            let piece_moves = match piece {
                Pawn => self.pawn_attacks[color.idx()],
                Knight => self.knight,
                Bishop => self.bishop,
                Rook => self.rook,
                Queen => self.queen,
                King => self.king,
            };
            return piece_moves[sq as usize];
        }
        0
    }
}

fn populate(pm: &mut PseudoMoves) {
    let not_a = !mask::FILE_A;
    let not_ab = !(mask::FILE_A | mask::FILE_B);
    let not_gh = !(mask::FILE_G | mask::FILE_H);
    let not_h = !mask::FILE_H;

    for sq in 0..64usize {
        let file = sq % 8;
        let rank = sq / 8;
        let bit = 1u64 << sq;

        //pawn_attacks
        pm.pawn_attacks[position::Color::White.idx()][sq] = (bit & not_a) << 7 | (bit & not_h) << 9;
        pm.pawn_attacks[position::Color::Black.idx()][sq] = (bit & not_a) >> 9 | (bit & not_h) >> 7;

        //knight
        pm.knight[sq] = (bit & not_ab) << 6
            | (bit & not_gh) >> 6
            | (bit & not_ab) >> 10
            | (bit & not_gh) << 10
            | (bit & not_a) << 15
            | (bit & not_h) >> 15
            | (bit & not_a) >> 17
            | (bit & not_h) << 17;

        //king
        pm.king[sq] = bit << 8
            | bit >> 8
            | (bit & not_a) << 7
            | (bit & not_a) >> 1
            | (bit & not_a) >> 9
            | (bit & not_h) << 9
            | (bit & not_h) << 1
            | (bit & not_h) >> 7;

        pm.rook[sq] = (mask::RANKS[rank] | mask::FILES[file]) & !bit;
    }
}

pub static PSEUDO: Lazy<PseudoMoves> = Lazy::new(PseudoMoves::new);
