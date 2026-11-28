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

use crate::shogi::core::PieceType;

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct Hand(u32);

impl Hand {
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use]
    pub const fn count(self, piece_type: PieceType) -> u32 {
        (self.0 & Self::LAYOUT.masks[piece_type as usize]) >> Self::LAYOUT.offsets[piece_type as usize]
    }

    #[must_use]
    pub fn is_superior(self, other: Self) -> bool {
        self != other && self.0.wrapping_sub(other.0) & Self::LAYOUT.borrow_mask == 0
    }

    #[must_use]
    pub fn is_inferior(self, other: Self) -> bool {
        other.is_superior(self)
    }

    pub(super) fn set(&mut self, piece_type: PieceType, count: u32) {
        let offset = Self::LAYOUT.offsets[piece_type as usize];
        let mask = Self::LAYOUT.masks[piece_type as usize];

        assert!(count <= mask >> offset);

        self.0 = (self.0 & !mask) | (count << offset);
    }

    const LAYOUT: Layout = {
        let mut layout = Layout {
            offsets: [0; PieceType::HAND_PIECE_TYPES.len()],
            masks: [0; PieceType::HAND_PIECE_TYPES.len()],
            borrow_mask: 0,
            piece_types: [PieceType::Pawn; u32::BITS as usize],
        };

        let mut offset = 0;
        let mut i = 0;

        while i < PieceType::HAND_PIECE_TYPES.len() {
            let bits = PieceType::MAX_IN_HAND[i].ilog2() + 1;

            layout.offsets[i] = offset;
            layout.masks[i] = ((1 << bits) - 1) << offset;
            layout.borrow_mask |= 1 << (offset + bits);

            let mut bit = offset;

            while bit < offset + bits {
                layout.piece_types[bit as usize] = PieceType::HAND_PIECE_TYPES[i];
                bit += 1;
            }

            offset += bits + 1;
            i += 1;
        }

        assert!(offset <= u32::BITS);

        layout
    };
}

struct Layout {
    offsets: [u32; PieceType::HAND_PIECE_TYPES.len()],
    masks: [u32; PieceType::HAND_PIECE_TYPES.len()],
    borrow_mask: u32,
    piece_types: [PieceType; u32::BITS as usize],
}

impl IntoIterator for Hand {
    type Item = (PieceType, u32);
    type IntoIter = HandIterator;

    fn into_iter(self) -> Self::IntoIter {
        HandIterator(self)
    }
}

pub struct HandIterator(Hand);

impl Iterator for HandIterator {
    type Item = (PieceType, u32);

    fn next(&mut self) -> Option<Self::Item> {
        let hand = &mut self.0;

        if hand.is_empty() {
            return None;
        }

        let piece_type = Hand::LAYOUT.piece_types[hand.0.trailing_zeros() as usize];
        let count = hand.count(piece_type);

        hand.set(piece_type, 0);

        Some((piece_type, count))
    }
}
