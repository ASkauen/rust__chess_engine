use crate::position::{self, Piece};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Move(u32);

impl Move {
    pub const NULL: Move = Move(0);
}
const FROM_MASK: u32 = 0x3F;
const TO_MASK: u32 = 0x3F << 6;
const PROMO_MASK: u32 = 0xF << 12;
const FLAG_MASK: u32 = 0xF << 16;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Promo {
    None = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
}

impl Promo {
    #[inline]
    pub fn from_u8(x: u8) -> Promo {
        match x {
            1 => Promo::Knight,
            2 => Promo::Bishop,
            3 => Promo::Rook,
            4 => Promo::Queen,
            _ => Promo::None,
        }
    }
    #[inline]
    pub fn to_uci_char(self) -> Option<char> {
        match self {
            Promo::Knight => Some('n'),
            Promo::Bishop => Some('b'),
            Promo::Rook => Some('r'),
            Promo::Queen => Some('q'),
            Promo::None => None,
        }
    }

    pub fn piece(&self) -> position::Piece {
        match self {
            Self::Knight => Piece::Knight,
            Self::Bishop => Piece::Bishop,
            Self::Rook => Piece::Rook,
            Self::Queen => Piece::Queen,
            Self::None => Piece::Pawn,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveFlag {
    Quiet = 0,
    Capture = 1,
    DoublePush = 2,
    EnPassant = 3,
    Castle = 4,
    Promo = 5,
    PromoCapture = 6,
}

impl MoveFlag {
    #[inline]
    pub fn from_u8(x: u8) -> MoveFlag {
        match x {
            1 => MoveFlag::Capture,
            2 => MoveFlag::DoublePush,
            3 => MoveFlag::EnPassant,
            4 => MoveFlag::Castle,
            5 => MoveFlag::Promo,
            6 => MoveFlag::PromoCapture,
            _ => MoveFlag::Quiet,
        }
    }
}

impl Move {
    #[inline]
    pub fn new(from: u8, to: u8, flag: MoveFlag, promo: Promo) -> Move {
        debug_assert!(from < 64 && to < 64);
        debug_assert!((promo as u8) <= 4);
        Move((from as u32) | ((to as u32) << 6) | ((promo as u32) << 12) | ((flag as u32) << 16))
    }

    #[inline]
    pub fn quiet(from: u8, to: u8) -> Move {
        Move::new(from, to, MoveFlag::Quiet, Promo::None)
    }
    #[inline]
    pub fn capture(from: u8, to: u8) -> Move {
        Move::new(from, to, MoveFlag::Capture, Promo::None)
    }
    #[inline]
    pub fn double_push(from: u8, to: u8) -> Move {
        Move::new(from, to, MoveFlag::DoublePush, Promo::None)
    }
    #[inline]
    pub fn en_passant(from: u8, to: u8) -> Move {
        Move::new(from, to, MoveFlag::EnPassant, Promo::None)
    }
    #[inline]
    pub fn castle(from: u8, to: u8) -> Move {
        Move::new(from, to, MoveFlag::Castle, Promo::None)
    }
    #[inline]
    pub fn promo(from: u8, to: u8, promo: Promo, is_capture: bool) -> Move {
        let flag = if is_capture {
            MoveFlag::PromoCapture
        } else {
            MoveFlag::Promo
        };
        Move::new(from, to, flag, promo)
    }

    #[inline]
    pub fn from(self) -> u8 {
        (self.0 & FROM_MASK) as u8
    }
    #[inline]
    pub fn to(self) -> u8 {
        ((self.0 >> 6) & 0x3F) as u8
    }
    #[inline]
    pub fn promotion(self) -> Promo {
        Promo::from_u8(((self.0 >> 12) & 0xF) as u8)
    }
    #[inline]
    pub fn flag(self) -> MoveFlag {
        MoveFlag::from_u8(((self.0 >> 16) & 0xF) as u8)
    }

    #[inline]
    pub fn is_capture(self) -> bool {
        matches!(
            self.flag(),
            MoveFlag::Capture | MoveFlag::EnPassant | MoveFlag::PromoCapture
        )
    }
    #[inline]
    pub fn is_promo(self) -> bool {
        matches!(self.flag(), MoveFlag::Promo | MoveFlag::PromoCapture)
    }
    #[inline]
    pub fn is_castle(self) -> bool {
        self.flag() == MoveFlag::Castle
    }
    #[inline]
    pub fn is_ep(self) -> bool {
        self.flag() == MoveFlag::EnPassant
    }
    #[inline]
    pub fn is_double_push(self) -> bool {
        self.flag() == MoveFlag::DoublePush
    }

    #[inline]
    pub fn raw(self) -> u32 {
        self.0
    }

    pub fn to_uci(self) -> String {
        let mut s = String::with_capacity(5);
        push_sq_uci(&mut s, self.from());
        push_sq_uci(&mut s, self.to());
        if let Some(p) = self.promotion().to_uci_char() {
            s.push(p);
        }
        s
    }
}

#[inline]
fn push_sq_uci(out: &mut String, sq: u8) {
    let file = (sq % 8) as u8;
    let rank = (sq / 8) as u8;
    out.push((b'a' + file) as char);
    out.push((b'1' + rank) as char);
}
