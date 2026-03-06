use crate::position;

pub const FILE_A: u64 = 0x0101010101010101;
pub const FILE_B: u64 = 0x0202020202020202;
pub const FILE_C: u64 = 0x0404040404040404;
pub const FILE_D: u64 = 0x0808080808080808;
pub const FILE_E: u64 = 0x1010101010101010;
pub const FILE_F: u64 = 0x2020202020202020;
pub const FILE_G: u64 = 0x4040404040404040;
pub const FILE_H: u64 = 0x8080808080808080;
pub const FILES: [u64; 8] = [
    FILE_A, FILE_B, FILE_C, FILE_D, FILE_E, FILE_F, FILE_G, FILE_H,
];

pub const RANK_1: u64 = 0x00000000000000FF;
pub const RANK_2: u64 = 0x000000000000FF00;
pub const RANK_3: u64 = 0x0000000000FF0000;
pub const RANK_4: u64 = 0x00000000FF000000;
pub const RANK_5: u64 = 0x000000FF00000000;
pub const RANK_6: u64 = 0x0000FF0000000000;
pub const RANK_7: u64 = 0x00FF000000000000;
pub const RANK_8: u64 = 0xFF00000000000000;
pub const RANKS: [u64; 8] = [
    RANK_1, RANK_2, RANK_3, RANK_4, RANK_5, RANK_6, RANK_7, RANK_8,
];

pub const DIR_N: usize = 0;
pub const DIR_E: usize = 1;
pub const DIR_S: usize = 2;
pub const DIR_W: usize = 3;
pub const DIR_NE: usize = 4;
pub const DIR_NW: usize = 5;
pub const DIR_SE: usize = 6;
pub const DIR_SW: usize = 7;

const DIR_DF: [i8; 8] = [0, 1, 0, -1, 1, -1, 1, -1];
const DIR_DR: [i8; 8] = [1, 0, -1, 0, 1, 1, -1, -1];

#[inline]
pub const fn file_of(sq: u8) -> i8 {
    (sq & 7) as i8
}

#[inline]
pub const fn rank_of(sq: u8) -> i8 {
    (sq >> 3) as i8
}

#[inline]
pub const fn sq_of(file: i8, rank: i8) -> u8 {
    (rank as u8) * 8 + (file as u8)
}

#[inline]
const fn ray_from(sq: u8, dir: usize) -> u64 {
    let mut f = file_of(sq);
    let mut r = rank_of(sq);

    let df = DIR_DF[dir];
    let dr = DIR_DR[dir];

    // move one step first (ray excludes origin square)
    f += df;
    r += dr;

    let mut bb: u64 = 0;
    while f >= 0 && f < 8 && r >= 0 && r < 8 {
        let s = sq_of(f, r);
        bb |= 1u64 << s;
        f += df;
        r += dr;
    }

    bb
}

const fn gen_rays() -> [[u64; 64]; 8] {
    let mut table = [[0u64; 64]; 8];

    let mut dir = 0;
    while dir < 8 {
        let mut sq = 0;
        while sq < 64 {
            table[dir][sq] = ray_from(sq as u8, dir);
            sq += 1;
        }
        dir += 1;
    }

    table
}

pub const RAYS: [[u64; 64]; 8] = gen_rays();

pub const CASTLING_WQ: u64 =
    (1u64 << position::B1) | (1u64 << position::C1) | (1u64 << position::D1);
pub const CASTLING_WK: u64 = (1u64 << position::F1) | (1u64 << position::G1);
pub const CASTLING_BQ: u64 =
    (1u64 << position::B8) | (1u64 << position::C8) | (1u64 << position::D8);
pub const CASTLING_BK: u64 = (1u64 << position::F8) | (1u64 << position::G8);

pub fn as_string(mask: u64) -> String {
    let mut mask = mask;
    let mut ch_array: [[char; 8]; 8] = [['.'; 8]; 8];
    while mask != 0 {
        let sq = mask.trailing_zeros();
        if mask & (1u64 << sq) != 0 {
            ch_array[7 - (sq / 8) as usize][(sq % 8) as usize] = '#';
        }
        mask &= mask - 1;
    }

    ch_array
        .map(|rank| rank.iter().collect::<String>())
        .join("\n")
}
