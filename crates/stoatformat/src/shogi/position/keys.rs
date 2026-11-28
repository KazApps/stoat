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
use crate::shogi::core::PieceType::{self, *};
use crate::shogi::core::{Color, Piece, Square};
use crate::shogi::position::zobrist;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct PositionKeys {
    pub all: u64,
    pub castle: u64,
    pub cavalry: u64,
    pub king_hand: u64,
    pub kpr: u64,
}

impl PositionKeys {
    pub fn flip_side_to_move(&mut self) {
        self.all ^= zobrist::side_to_move();
    }

    pub fn flip_piece(&mut self, piece: Piece, square: Square) {
        self.flip_piece_key(piece.piece_type(), zobrist::piece_square(piece, square));
    }

    pub fn move_piece(&mut self, piece: Piece, from: Square, to: Square) {
        self.flip_piece_key(
            piece.piece_type(),
            zobrist::piece_square(piece, from) ^ zobrist::piece_square(piece, to),
        );
    }

    pub fn flip_hand_count(&mut self, color: Color, piece_type: PieceType, count: u32) {
        self.flip_hand_key(piece_type, zobrist::piece_in_hand(color, piece_type, count));
    }

    pub fn switch_hand_count(&mut self, color: Color, piece_type: PieceType, before: u32, after: u32) {
        self.flip_hand_key(
            piece_type,
            zobrist::piece_in_hand(color, piece_type, before) ^ zobrist::piece_in_hand(color, piece_type, after),
        );
    }

    fn flip_piece_key(&mut self, piece_type: PieceType, key: u64) {
        self.all ^= key;

        if matches!(piece_type, King | Silver | Gold) {
            self.castle ^= key;
        }

        if matches!(piece_type, Knight | Bishop | Rook | Horse | Dragon) {
            self.cavalry ^= key;
        }

        if matches!(piece_type, King | Pawn | Rook | Dragon) {
            self.kpr ^= key;
        }

        if piece_type == King {
            self.king_hand ^= key;
        }
    }

    fn flip_hand_key(&mut self, piece_type: PieceType, key: u64) {
        self.all ^= key;
        self.king_hand ^= key;

        if matches!(piece_type, Knight | Bishop | Rook | Horse | Dragon) {
            self.cavalry ^= key;
        }
    }
}
