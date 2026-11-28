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

use crate::shogi::core::{PieceType, Square};
use std::num::NonZeroU16;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Move(NonZeroU16);

impl Move {
    #[must_use]
    pub fn normal(from: Square, to: Square) -> Self {
        assert_ne!(from, to);
        Self(NonZeroU16::new((from as u16) << Self::FROM_SHIFT | to as u16).unwrap())
    }

    #[must_use]
    pub fn promotion(from: Square, to: Square) -> Self {
        assert_ne!(from, to);
        Self(Self::PROMO_FLAG | (from as u16) << Self::FROM_SHIFT | to as u16)
    }

    #[must_use]
    pub fn drop(piece_type: PieceType, to: Square) -> Self {
        assert!(PieceType::HAND_PIECE_TYPES.contains(&piece_type));
        Self(Self::DROP_FLAG | (piece_type as u16) << Self::DROP_PIECE_SHIFT | to as u16)
    }

    #[must_use]
    pub fn is_drop(self) -> bool {
        self.0.get() & Self::DROP_FLAG.get() != 0
    }

    #[must_use]
    pub fn is_promotion(self) -> bool {
        self.0.get() & Self::PROMO_FLAG.get() != 0
    }

    #[must_use]
    pub fn from(self) -> Square {
        assert!(!self.is_drop());
        Square::try_from((self.0.get() >> Self::FROM_SHIFT & Self::SQUARE_MASK) as u8).unwrap()
    }

    #[must_use]
    pub fn to(self) -> Square {
        Square::try_from((self.0.get() & Self::SQUARE_MASK) as u8).unwrap()
    }

    #[must_use]
    pub fn drop_piece(self) -> PieceType {
        assert!(self.is_drop());
        PieceType::try_from((self.0.get() >> Self::DROP_PIECE_SHIFT & Self::PIECE_MASK) as u8).unwrap()
    }

    const FROM_SHIFT: i32 = 7;
    const DROP_PIECE_SHIFT: i32 = 7;

    const PROMO_FLAG: NonZeroU16 = NonZeroU16::new(1 << 14).unwrap();
    const DROP_FLAG: NonZeroU16 = NonZeroU16::new(1 << 15).unwrap();

    const SQUARE_MASK: u16 = 0b1111111;
    const PIECE_MASK: u16 = 0b111;
}
