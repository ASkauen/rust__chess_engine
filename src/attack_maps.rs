use crate::{
    magic_bitboards::{bishop_attacks_slow, rook_attacks_slow},
    position::{Piece, Position},
    pseudo_moves::PSEUDO,
};

pub fn unsafe_for_king(pos: &Position) -> u64 {
    let mut attacked = 0u64;
    let enemy_color = pos.stm.other();
    let occ_no_king = pos.occ & !(1u64 << pos.king_square[pos.stm.idx()]);

    let mut pawns = pos.bb[enemy_color.idx()][Piece::Pawn.idx()];
    while pawns != 0 {
        let sq = pawns.trailing_zeros() as usize;
        pawns &= pawns - 1;
        attacked |= PSEUDO.pawn_attacks[enemy_color.idx()][sq];
    }

    let mut knights = pos.bb[enemy_color.idx()][Piece::Knight.idx()];
    while knights != 0 {
        let sq = knights.trailing_zeros() as usize;
        knights &= knights - 1;
        attacked |= PSEUDO.knight[sq];
    }

    let king = pos.bb[enemy_color.idx()][Piece::King.idx()];
    if king != 0 {
        attacked |= PSEUDO.king[king.trailing_zeros() as usize];
    }

    let mut bq = pos.bb[enemy_color.idx()][Piece::Bishop.idx()]
        | pos.bb[enemy_color.idx()][Piece::Queen.idx()];
    while bq != 0 {
        let sq = bq.trailing_zeros() as u8;
        bq &= bq - 1;
        attacked |= bishop_attacks_slow(sq, occ_no_king)
    }

    let mut rq = pos.bb[enemy_color.idx()][Piece::Rook.idx()]
        | pos.bb[enemy_color.idx()][Piece::Queen.idx()];
    while rq != 0 {
        let sq = rq.trailing_zeros() as u8;
        rq &= rq - 1;
        attacked |= rook_attacks_slow(sq, occ_no_king)
    }

    attacked
}
