pub fn rook_attacks_slow(sq: u8, occ: u64) -> u64 {
    let mut attacks = 0u64;
    let file = sq % 8;
    let rank = sq / 8;

    for r in (rank + 1)..8 {
        let s = r * 8 + file;
        attacks |= 1u64 << s;
        if occ & (1u64 << s) != 0 {
            break;
        }
    }

    for r in (0..rank).rev() {
        let s = r * 8 + file;
        attacks |= 1u64 << s;
        if occ & (1u64 << s) != 0 {
            break;
        }
    }

    for f in (file + 1)..8 {
        let s = rank * 8 + f;
        attacks |= 1u64 << s;
        if occ & (1u64 << s) != 0 {
            break;
        }
    }

    for f in (0..file).rev() {
        let s = rank * 8 + f;
        attacks |= 1u64 << s;
        if occ & (1u64 << s) != 0 {
            break;
        }
    }
    attacks
}

pub fn bishop_attacks_slow(sq: u8, occ: u64) -> u64 {
    let mut attacks = 0u64;
    let file = (sq % 8) as i8;
    let rank = (sq / 8) as i8;

    {
        let (mut f, mut r) = (file + 1, rank + 1);
        while f < 8 && r < 8 {
            let s = r * 8 + f;
            attacks |= 1u64 << s;
            if occ & (1u64 << s) != 0 {
                break;
            }
            f += 1;
            r += 1;
        }
    }

    {
        let (mut f, mut r) = (file + 1, rank - 1);
        while f < 8 && r >= 0 {
            let s = r * 8 + f;
            attacks |= 1u64 << s;
            if occ & (1u64 << s) != 0 {
                break;
            }
            f += 1;
            r -= 1;
        }
    }

    {
        let (mut f, mut r) = (file - 1, rank - 1);
        while f >= 0 && r >= 0 {
            let s = r * 8 + f;
            attacks |= 1u64 << s;
            if occ & (1u64 << s) != 0 {
                break;
            }
            f -= 1;
            r -= 1;
        }
    }

    {
        let (mut f, mut r) = (file - 1, rank + 1);
        while f >= 0 && r < 8 {
            let s = r * 8 + f;
            attacks |= 1u64 << s;
            if occ & (1u64 << s) != 0 {
                break;
            }
            f -= 1;
            r += 1;
        }
    }

    attacks
}
