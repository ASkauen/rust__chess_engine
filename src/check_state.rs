use crate::{
    attack_maps::unsafe_for_king,
    magic_bitboards,
    mask::{self, RAYS},
    position::{Piece, Position},
    pseudo_moves::PSEUDO,
};

#[derive(Clone, Copy)]
pub struct CheckState {
    pub checkers: u64,
    pub checker_count: u8,
    pub check_mask: u64,
    pub unsafe_mask: u64,
    pub pinned: u64,
    pub pin_rays: [u64; 64],
}

const DF: [i8; 8] = [0, 1, 0, -1, 1, -1, 1, -1];
const DR: [i8; 8] = [1, 0, -1, 0, 1, 1, -1, -1];

#[inline]
fn file_of(sq: u8) -> i8 {
    (sq & 7) as i8
}

#[inline]
fn rank_of(sq: u8) -> i8 {
    (sq >> 3) as i8
}

#[inline]
fn sq_of(file: i8, rank: i8) -> u8 {
    (rank as u8) * 8 + (file as u8)
}

#[inline]
fn nearest_sq(dir: usize, bb: u64) -> u8 {
    match dir {
        0 | 1 | 4 | 5 => bb.trailing_zeros() as u8,
        _ => (63 - bb.leading_zeros()) as u8,
    }
}

#[inline]
fn dir_between(from: u8, to: u8) -> Option<usize> {
    let ff = file_of(from);
    let fr = rank_of(from);
    let tf = file_of(to);
    let tr = rank_of(to);

    let df = tf - ff;
    let dr = tr - fr;

    let step_f = df.signum();
    let step_r = dr.signum();

    if df == 0 && dr != 0 {
        match (step_f, step_r) {
            (0, 1) => Some(0),
            (0, -1) => Some(2),
            _ => None,
        }
    } else if dr == 0 && df != 0 {
        match (step_f, step_r) {
            (1, 0) => Some(1),
            (-1, 0) => Some(3),
            _ => None,
        }
    } else if df.abs() == dr.abs() && df != 0 {
        match (step_f, step_r) {
            (1, 1) => Some(4),
            (-1, 1) => Some(5),
            (1, -1) => Some(6),
            (-1, -1) => Some(7),
            _ => None,
        }
    } else {
        None
    }
}

#[inline]
fn mask_king_to_target(ksq: u8, dir: usize, target: u8) -> u64 {
    let mut m = 1u64 << ksq;

    let mut f = file_of(ksq) + DF[dir];
    let mut r = rank_of(ksq) + DR[dir];

    while f >= 0 && f < 8 && r >= 0 && r < 8 {
        let s = sq_of(f, r);
        m |= 1u64 << s;
        if s == target {
            break;
        }
        f += DF[dir];
        r += DR[dir];
    }

    m
}

impl CheckState {
    pub fn empty() -> Self {
        Self {
            checkers: 0,
            checker_count: 0,
            check_mask: !0,
            unsafe_mask: 0,
            pinned: 0,
            pin_rays: [0; 64],
        }
    }
    pub fn build(pos: &Position) -> CheckState {
        let stm = pos.stm;
        let enemy_color = stm.other();
        let occ = pos.occ;
        let our_occ = pos.occ(stm);
        let their_occ = pos.occ(enemy_color);
        let ksq = pos.king_square[stm.idx()] as u8;
        let ksq_usize = ksq as usize;

        let enemy_pawns = pos.bb[enemy_color.idx()][Piece::Pawn.idx()];
        let enemy_knights = pos.bb[enemy_color.idx()][Piece::Knight.idx()];
        let enemy_king = 1u64 << pos.king_square[enemy_color.idx()];
        let enemy_bq = pos.bb[enemy_color.idx()][Piece::Bishop.idx()]
            | pos.bb[enemy_color.idx()][Piece::Queen.idx()];
        let enemy_rq = pos.bb[enemy_color.idx()][Piece::Rook.idx()]
            | pos.bb[enemy_color.idx()][Piece::Queen.idx()];

        let checkers = (PSEUDO.knight[ksq_usize] & enemy_knights)
            | (PSEUDO.king[ksq_usize] & enemy_king)
            | (PSEUDO.pawn_attacks[stm.idx()][ksq_usize] & enemy_pawns)
            | (magic_bitboards::bishop_attacks_slow(ksq, occ) & enemy_bq)
            | (magic_bitboards::rook_attacks_slow(ksq, occ) & enemy_rq);

        let checker_count = checkers.count_ones() as u8;

        let unsafe_mask = unsafe_for_king(pos);

        let mut pinned = 0u64;
        let mut pin_rays = [0u64; 64];

        for dir in 0..8 {
            let ray = RAYS[dir][ksq_usize];
            let blockers = ray & occ;
            if blockers == 0 {
                continue;
            }

            let first = nearest_sq(dir, blockers);
            let first_mask = 1u64 << first;

            if (our_occ & first_mask) == 0 {
                continue;
            }

            let remaining = blockers & !first_mask;
            if remaining == 0 {
                continue;
            }

            let attacker_sq = nearest_sq(dir, remaining);
            let attacker_mask = 1u64 << attacker_sq;

            if (their_occ & attacker_mask) == 0 {
                continue;
            }

            let (_, attacker_piece) = pos
                .piece_at_sq(attacker_sq)
                .expect("Should have piece at attacker_sq");

            let ortho = dir < 4;
            let enemy_slider = if ortho {
                attacker_piece == Piece::Rook || attacker_piece == Piece::Queen
            } else {
                attacker_piece == Piece::Bishop || attacker_piece == Piece::Queen
            };

            if enemy_slider {
                pinned |= first_mask;
                pin_rays[first as usize] = mask_king_to_target(ksq, dir, attacker_sq);
            }
        }

        let check_mask = if checker_count == 0 {
            !0u64
        } else if checker_count >= 2 {
            0u64
        } else {
            let c = checkers.trailing_zeros() as u8;
            let (_, attacker_piece) = pos.piece_at_sq(c).expect("Should have piece at checker");
            let slider = attacker_piece == Piece::Rook
                || attacker_piece == Piece::Bishop
                || attacker_piece == Piece::Queen;

            if slider {
                if let Some(dir) = dir_between(ksq, c) {
                    mask_king_to_target(ksq, dir, c)
                } else {
                    1u64 << c
                }
            } else {
                1u64 << c
            }
        };

        CheckState {
            checkers,
            checker_count,
            check_mask,
            unsafe_mask,
            pinned,
            pin_rays,
        }
    }
}
