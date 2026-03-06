use crate::{
    magic_bitboards::{self, bishop_attacks_slow, rook_attacks_slow},
    move_encoder::{Move, Promo},
    move_list::{self, MoveList},
    position::{self, Color, Piece, Position},
    pseudo_moves::PSEUDO,
};

pub fn from_square(sq: u8, pos: &Position) -> MoveList {
    generate(pos).filter_from(sq)
}

pub fn generate(pos: &Position) -> MoveList {
    let mut move_list = MoveList::new();

    add_king_moves(pos, &mut move_list);
    if pos.check_state.checker_count >= 2 {
        return move_list;
    }
    add_pawn_moves(pos, &mut move_list);
    add_knight_moves(pos, &mut move_list);
    add_qrb_moves(pos, &mut move_list);

    move_list
}

fn add_king_moves(pos: &Position, move_list: &mut MoveList) {
    let cs = pos.check_state;
    let stm = pos.stm;
    let our_occ = match stm {
        Color::White => pos.white_occ,
        Color::Black => pos.black_occ,
    };
    let enemy_occ = match stm {
        Color::White => pos.black_occ,
        Color::Black => pos.white_occ,
    };
    let from_sq: u8 = pos.king_square[stm.idx()];
    let mut moves: u64 = PSEUDO.king[from_sq as usize] & !our_occ & !cs.unsafe_mask;

    while moves != 0 {
        let to_sq = moves.trailing_zeros() as u8;
        let is_cap = enemy_occ & (1u64 << to_sq) != 0;
        let mv = if is_cap {
            Move::capture(from_sq, to_sq)
        } else {
            Move::quiet(from_sq, to_sq)
        };
        move_list.push(mv);
        moves &= moves - 1;
    }

    if cs.checker_count == 0 {
        let ks_transport = match stm {
            Color::White => (1u64 << position::F1) | (1u64 << position::G1),
            Color::Black => (1u64 << position::F8) | (1u64 << position::G8),
        };

        let qs_transport = match stm {
            Color::White => (1u64 << position::C1) | (1u64 << position::D1),
            Color::Black => (1u64 << position::C8) | (1u64 << position::D8),
        };

        if pos.can_castle_ks(stm) && cs.unsafe_mask & ks_transport == 0 {
            move_list.push(Move::castle(from_sq, stm.ks_castle_square()));
        }
        if pos.can_castle_qs(stm) && cs.unsafe_mask & qs_transport == 0 {
            move_list.push(Move::castle(from_sq, stm.qs_castle_square()));
        }
    }
}

fn add_pawn_moves(pos: &Position, move_list: &mut MoveList) {
    let cs = &pos.check_state;
    let stm = pos.stm;
    let open = !pos.occ;
    let enemy_occ = pos.occ(stm.other());

    let mut pawns = pos.bb[stm.idx()][Piece::Pawn.idx()];

    let ep_froms = if let Some(ep_sq) = pos.ep_square {
        PSEUDO.pawn_attacks[stm.other().idx()][ep_sq as usize]
    } else {
        0
    };

    while pawns != 0 {
        let from_sq = pawns.trailing_zeros() as u8;
        let from_bb = 1u64 << from_sq;
        let rank = from_sq / 8;
        let pinned = (cs.pinned & from_bb) != 0;
        let pin_ray = if pinned {
            cs.pin_rays[from_sq as usize]
        } else {
            !0u64
        };

        let push_sq = from_sq as i8 + stm.push_offset();
        let double_push_sq = from_sq as i8 + stm.double_push_offset();

        if (0..64).contains(&push_sq) {
            let push_bb = 1u64 << (push_sq as u8);

            if (open & push_bb) != 0 {
                if (pin_ray & push_bb) != 0 && (cs.check_mask & push_bb) != 0 {
                    if rank == stm.promo_rank() {
                        move_list.push(Move::promo(from_sq, push_sq as u8, Promo::Queen, false));
                        move_list.push(Move::promo(from_sq, push_sq as u8, Promo::Rook, false));
                        move_list.push(Move::promo(from_sq, push_sq as u8, Promo::Bishop, false));
                        move_list.push(Move::promo(from_sq, push_sq as u8, Promo::Knight, false));
                    } else {
                        move_list.push(Move::quiet(from_sq, push_sq as u8));
                    }
                }

                if rank == stm.start_rank() && (0..64).contains(&double_push_sq) {
                    let double_bb = 1u64 << (double_push_sq as u8);

                    if (open & double_bb) != 0
                        && (pin_ray & double_bb) != 0
                        && (cs.check_mask & double_bb) != 0
                    {
                        move_list.push(Move::double_push(from_sq, double_push_sq as u8));
                    }
                }
            }
        }

        let mut caps = PSEUDO.pawn_attacks[stm.idx()][from_sq as usize] & enemy_occ;

        if pinned {
            caps &= pin_ray;
        }
        caps &= cs.check_mask;

        while caps != 0 {
            let cap_sq = caps.trailing_zeros() as u8;
            let cap_bb = 1u64 << cap_sq;

            if rank == stm.promo_rank() {
                move_list.push(Move::promo(from_sq, cap_sq, Promo::Queen, true));
                move_list.push(Move::promo(from_sq, cap_sq, Promo::Rook, true));
                move_list.push(Move::promo(from_sq, cap_sq, Promo::Bishop, true));
                move_list.push(Move::promo(from_sq, cap_sq, Promo::Knight, true));
            } else {
                move_list.push(Move::capture(from_sq, cap_sq));
            }

            caps &= caps - 1;
        }

        if let Some(ep_sq) = pos.ep_square {
            let ep_bb = 1u64 << ep_sq;

            if (ep_froms & from_bb) != 0
                && (!pinned || (pin_ray & ep_bb) != 0)
                && cs.checker_count <= 1
            {
                let cap_sq = match stm {
                    Color::White => ep_sq - 8,
                    Color::Black => ep_sq + 8,
                };

                let occ_after = (pos.occ & !from_bb & !(1u64 << cap_sq)) | ep_bb;

                let king_sq = pos.king_square[stm.idx()] as u8;

                if !square_is_attacked_after_ep(
                    pos,
                    king_sq,
                    stm.other(),
                    occ_after,
                    from_sq,
                    cap_sq,
                    ep_sq,
                ) {
                    move_list.push(Move::en_passant(from_sq, ep_sq));
                }
            }
        }

        pawns &= pawns - 1;
    }
}
fn square_is_attacked_after_ep(
    pos: &Position,
    sq: u8,
    attacker: Color,
    occ: u64,
    from_sq: u8,
    cap_sq: u8,
    ep_sq: u8,
) -> bool {
    let mut bb = pos.bb;

    bb[pos.stm.idx()][Piece::Pawn.idx()] &= !(1u64 << from_sq);
    bb[pos.stm.idx()][Piece::Pawn.idx()] |= 1u64 << ep_sq;

    bb[attacker.idx()][Piece::Pawn.idx()] &= !(1u64 << cap_sq);

    let enemy_knights = bb[attacker.idx()][Piece::Knight.idx()];
    let enemy_bishops = bb[attacker.idx()][Piece::Bishop.idx()];
    let enemy_rooks = bb[attacker.idx()][Piece::Rook.idx()];
    let enemy_queens = bb[attacker.idx()][Piece::Queen.idx()];
    let enemy_king = bb[attacker.idx()][Piece::King.idx()];
    let enemy_pawns = bb[attacker.idx()][Piece::Pawn.idx()];

    let sqi = sq as usize;

    if (PSEUDO.knight[sqi] & enemy_knights) != 0 {
        return true;
    }

    if (PSEUDO.king[sqi] & enemy_king) != 0 {
        return true;
    }

    let pawn_attackers = match attacker {
        Color::White => PSEUDO.pawn_attacks[Color::Black.idx()][sqi],
        Color::Black => PSEUDO.pawn_attacks[Color::White.idx()][sqi],
    };
    if (pawn_attackers & enemy_pawns) != 0 {
        return true;
    }

    if (magic_bitboards::bishop_attacks_slow(sq, occ) & (enemy_bishops | enemy_queens)) != 0 {
        return true;
    }

    if (magic_bitboards::rook_attacks_slow(sq, occ) & (enemy_rooks | enemy_queens)) != 0 {
        return true;
    }

    false
}
fn add_knight_moves(pos: &Position, move_list: &mut MoveList) {
    let cs = pos.check_state;
    let stm = pos.stm;
    let our_occ = pos.occ(stm);
    let enemy_occ = pos.occ(stm.other());
    let mut knights = pos.bb[stm.idx()][Piece::Knight.idx()];

    while knights != 0 {
        let from_sq = knights.trailing_zeros() as u8;

        let mut moves = PSEUDO.knight[from_sq as usize] & !our_occ;
        if cs.pinned & (1u64 << from_sq) != 0 {
            moves &= cs.pin_rays[from_sq as usize];
        }
        moves &= cs.check_mask;

        while moves != 0 {
            let to_sq = moves.trailing_zeros() as u8;

            if enemy_occ & (1u64 << to_sq) != 0 {
                move_list.push(Move::capture(from_sq, to_sq));
            } else {
                move_list.push(Move::quiet(from_sq, to_sq));
            }
            moves &= moves - 1;
        }
        knights &= knights - 1;
    }
}

fn add_qrb_moves(pos: &Position, move_list: &mut MoveList) {
    let cs = pos.check_state;
    let stm = pos.stm;
    let occ = pos.occ;
    let our_occ = pos.occ(stm);
    let mut bishops = pos.bb[stm.idx()][Piece::Bishop.idx()];
    let mut rooks = pos.bb[stm.idx()][Piece::Rook.idx()];
    let mut queens = pos.bb[stm.idx()][Piece::Queen.idx()];

    while bishops != 0 {
        let from_sq = bishops.trailing_zeros() as u8;

        let mut moves = bishop_attacks_slow(from_sq, occ) & !our_occ;
        if cs.pinned & (1u64 << from_sq) != 0 {
            moves &= cs.pin_rays[from_sq as usize];
        }
        moves &= cs.check_mask;

        while moves != 0 {
            let to_sq = moves.trailing_zeros() as u8;

            if (1u64 << to_sq) & occ != 0 {
                move_list.push(Move::capture(from_sq, to_sq));
            } else {
                move_list.push(Move::quiet(from_sq, to_sq));
            }

            moves &= moves - 1;
        }

        bishops &= bishops - 1;
    }

    while rooks != 0 {
        let from_sq = rooks.trailing_zeros() as u8;

        let mut moves = rook_attacks_slow(from_sq, occ) & !our_occ;
        if cs.pinned & (1u64 << from_sq) != 0 {
            moves &= cs.pin_rays[from_sq as usize];
        }
        moves &= cs.check_mask;

        while moves != 0 {
            let to_sq = moves.trailing_zeros() as u8;

            if (1u64 << to_sq) & occ != 0 {
                move_list.push(Move::capture(from_sq, to_sq));
            } else {
                move_list.push(Move::quiet(from_sq, to_sq));
            }

            moves &= moves - 1;
        }

        rooks &= rooks - 1;
    }

    while queens != 0 {
        let from_sq = queens.trailing_zeros() as u8;

        let mut moves =
            (bishop_attacks_slow(from_sq, occ) | rook_attacks_slow(from_sq, occ)) & !our_occ;
        if cs.pinned & (1u64 << from_sq) != 0 {
            moves &= cs.pin_rays[from_sq as usize];
        }
        moves &= cs.check_mask;

        while moves != 0 {
            let to_sq = moves.trailing_zeros() as u8;

            if (1u64 << to_sq) & occ != 0 {
                move_list.push(Move::capture(from_sq, to_sq));
            } else {
                move_list.push(Move::quiet(from_sq, to_sq));
            }

            moves &= moves - 1;
        }

        queens &= queens - 1;
    }
}
