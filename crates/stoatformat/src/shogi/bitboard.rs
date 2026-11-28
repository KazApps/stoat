/*
 * Stoat, a USI shogi engine
 * Copyright (C) 2026 Ciekce
 *
 * Stoat is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * Stoat is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with Stoat. If not, see <https://www.gnu.org/licenses/>.
 */

use std::ops::*;

use crate::shogi::core::{Color, Direction, File, PieceType, Rank, Square};

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct Bitboard(pub(crate) u128);

impl Bitboard {
    pub const ALL: Self = Self(0x1ffffffffffffffffffff);
    pub const EMPTY: Self = Self(0);

    #[must_use]
    pub const fn count_ones(self) -> u32 {
        self.0.count_ones()
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use]
    pub const fn is_single(self) -> bool {
        !self.is_empty() && !self.is_multiple()
    }

    #[must_use]
    pub const fn is_multiple(self) -> bool {
        self.0 & (self.0.wrapping_sub(1)) != 0
    }

    #[must_use]
    pub fn lsb(self) -> Option<Square> {
        if self.is_empty() {
            None
        } else {
            Some(Square::try_from(self.0.trailing_zeros() as u8).unwrap())
        }
    }

    pub fn pop_lsb(&mut self) -> Option<Square> {
        let sq = self.lsb()?;
        self.0 &= self.0 - 1;

        Some(sq)
    }

    #[must_use]
    pub const fn contains(self, square: Square) -> bool {
        self.0 & Self::from_square(square).0 != 0
    }

    #[must_use]
    pub(crate) const fn from_square(square: Square) -> Self {
        Self(1 << square as u128)
    }

    #[must_use]
    pub(crate) const fn and(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }

    #[must_use]
    pub(crate) const fn or(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }

    #[must_use]
    pub(crate) const fn shift(self, dir: Direction) -> Bitboard {
        let masked = self.0 & !Self::edges(dir);
        let dir = dir as i8;

        if dir > 0 {
            Self(masked << dir)
        } else {
            Self(masked >> -dir)
        }
    }

    #[must_use]
    pub(crate) const fn shift_relative(self, color: Color, dir: Direction) -> Self {
        match color {
            Color::Sente => self.shift(dir),
            Color::Gote => self.shift(dir.opposite()),
        }
    }

    #[must_use]
    const fn edges(dir: Direction) -> u128 {
        const FILE1: u128 = 0x0000000000000000001ff;
        const FILE9: u128 = 0x1ff000000000000000000;
        const RANK1: u128 = 0x001008040201008040201;
        const RANK9: u128 = 0x100804020100804020100;

        match dir {
            Direction::North => RANK1,
            Direction::South => RANK9,
            Direction::East => FILE1,
            Direction::West => FILE9,
            Direction::NorthEast => RANK1 | FILE1,
            Direction::NorthWest => RANK1 | FILE9,
            Direction::SouthEast => RANK9 | FILE1,
            Direction::SouthWest => RANK9 | FILE9,
        }
    }
}

macro_rules! impl_bitop {
    ($trait:ident :: $method:ident) => {
        impl $trait for Bitboard {
            type Output = Self;

            fn $method(self, rhs: Self) -> Self::Output {
                Self($trait::$method(self.0, rhs.0))
            }
        }
    };
}

macro_rules! impl_bitop_assign {
    ($trait:ident :: $method:ident) => {
        impl $trait for Bitboard {
            fn $method(&mut self, rhs: Self) {
                $trait::$method(&mut self.0, rhs.0)
            }
        }
    };
}

impl_bitop!(BitAnd::bitand);
impl_bitop!(BitOr::bitor);
impl_bitop!(BitXor::bitxor);
impl_bitop_assign!(BitAndAssign::bitand_assign);
impl_bitop_assign!(BitOrAssign::bitor_assign);
impl_bitop_assign!(BitXorAssign::bitxor_assign);

impl Not for Bitboard {
    type Output = Self;

    fn not(self) -> Self::Output {
        self ^ Self::ALL
    }
}

impl Shl<i32> for Bitboard {
    type Output = Self;

    fn shl(self, rhs: i32) -> Self::Output {
        assert!(rhs >= 0);
        Self(self.0 << rhs) & Self::ALL
    }
}

impl ShlAssign<i32> for Bitboard {
    fn shl_assign(&mut self, rhs: i32) {
        assert!(rhs >= 0);
        self.0 = (self.0 << rhs) & Self::ALL.0;
    }
}

impl Shr<i32> for Bitboard {
    type Output = Self;

    fn shr(self, rhs: i32) -> Self::Output {
        assert!(rhs >= 0);
        Self(self.0 >> rhs)
    }
}

impl ShrAssign<i32> for Bitboard {
    fn shr_assign(&mut self, rhs: i32) {
        assert!(rhs >= 0);
        self.0 >>= rhs;
    }
}

impl From<File> for Bitboard {
    fn from(file: File) -> Self {
        [
            Self(0x0000000000000000001ff),
            Self(0x00000000000000003fe00),
            Self(0x000000000000007fc0000),
            Self(0x000000000000ff8000000),
            Self(0x0000000001ff000000000),
            Self(0x00000003fe00000000000),
            Self(0x000007fc0000000000000),
            Self(0x000ff8000000000000000),
            Self(0x1ff000000000000000000),
        ][file]
    }
}

impl From<Rank> for Bitboard {
    fn from(rank: Rank) -> Self {
        [
            Self(0x001008040201008040201),
            Self(0x002010080402010080402),
            Self(0x004020100804020100804),
            Self(0x008040201008040201008),
            Self(0x010080402010080402010),
            Self(0x020100804020100804020),
            Self(0x040201008040201008040),
            Self(0x080402010080402010080),
            Self(0x100804020100804020100),
        ][rank]
    }
}

impl From<Square> for Bitboard {
    fn from(square: Square) -> Self {
        Self::from_square(square)
    }
}

impl IntoIterator for Bitboard {
    type Item = Square;
    type IntoIter = Biterator;

    fn into_iter(self) -> Self::IntoIter {
        Biterator(self)
    }
}

pub struct Biterator(Bitboard);

impl Iterator for Biterator {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop_lsb()
    }
}

#[must_use]
pub fn pawn_drop_mask(color: Color, pawns_bb: Bitboard) -> Bitboard {
    assert!((pawns_bb & Bitboard::from(Rank::Rank1.relative(color))).is_empty());

    let s = [0x100804020100804020100 << 1, 0x100804020100804020100][color];
    let t = (s - pawns_bb.0) & s;
    Bitboard(t - (t >> 8))
}

#[must_use]
pub fn promotion_zone(color: Color) -> Bitboard {
    Bitboard::from(Rank::Rank1.relative(color))
        | Bitboard::from(Rank::Rank2.relative(color))
        | Bitboard::from(Rank::Rank3.relative(color))
}

#[must_use]
pub fn promotion_required_zone(color: Color, piece_type: PieceType) -> Bitboard {
    match piece_type {
        PieceType::Pawn | PieceType::Lance => Bitboard::from(Rank::Rank1.relative(color)),
        PieceType::Knight => Bitboard::from(Rank::Rank1.relative(color)) | Bitboard::from(Rank::Rank2.relative(color)),
        _ => Bitboard::EMPTY,
    }
}
