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
use crate::shogi::core::{Color, Piece, PieceType, Square};

const SIDE_TO_MOVE_COUNT: usize = 1;
const PIECE_SQUARES_COUNT: usize = Piece::COUNT * Square::COUNT;

const SIDE_TO_MOVE_OFFSET: usize = 0;
const PIECE_SQUARES_OFFSET: usize = SIDE_TO_MOVE_OFFSET + SIDE_TO_MOVE_COUNT;

const PIECES_IN_HAND_OFFSETS: [usize; PieceType::HAND_PIECE_TYPES.len() + 1] = {
    let mut offsets = [PIECE_SQUARES_OFFSET + PIECE_SQUARES_COUNT; PieceType::HAND_PIECE_TYPES.len() + 1];
    let mut i = 0;

    while i < PieceType::HAND_PIECE_TYPES.len() {
        offsets[i + 1] = offsets[i] + (PieceType::MAX_IN_HAND[i] as usize + 1) * Color::COUNT;
        i += 1;
    }

    offsets
};

const TOTAL_COUNT: usize = PIECES_IN_HAND_OFFSETS[PieceType::HAND_PIECE_TYPES.len()];

static KEYS: [u64; TOTAL_COUNT] = {
    let mut keys = [0; TOTAL_COUNT];
    let mut state = 0x590d3524d1d6301cu64;
    let mut i = 0;

    while i < TOTAL_COUNT {
        state = state.wrapping_add(0x9e3779b97f4a7c15);

        let mut z = state;

        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);

        keys[i] = z ^ (z >> 31);
        i += 1;
    }

    keys
};

#[must_use]
pub const fn side_to_move() -> u64 {
    KEYS[SIDE_TO_MOVE_OFFSET]
}

#[must_use]
pub const fn piece_square(piece: Piece, square: Square) -> u64 {
    KEYS[PIECE_SQUARES_OFFSET + square as usize * Piece::COUNT + piece as usize]
}

#[must_use]
pub fn piece_in_hand(color: Color, piece_type: PieceType, count: u32) -> u64 {
    assert!(PieceType::HAND_PIECE_TYPES.contains(&piece_type));
    assert!(count <= PieceType::MAX_IN_HAND[piece_type as usize]);
    KEYS[PIECES_IN_HAND_OFFSETS[piece_type as usize] + count as usize * Color::COUNT + color as usize]
}
