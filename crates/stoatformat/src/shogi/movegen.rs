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
use crate::shogi::attacks::{king_attacks, piece_attacks, ray_between};
use crate::shogi::bitboard::{Bitboard, pawn_drop_mask, promotion_required_zone, promotion_zone};
use crate::shogi::core::{Color, PieceType, Rank, Square};
use crate::shogi::position::Position;
use crate::shogi::shogimove::Move;
use std::mem::MaybeUninit;
use std::ops::Deref;

pub struct MoveList {
    moves: [MaybeUninit<Move>; Self::CAPACITY],
    len: usize,
}

impl MoveList {
    pub const CAPACITY: usize = 600;

    #[must_use]
    pub const fn new() -> Self {
        Self {
            moves: [MaybeUninit::uninit(); Self::CAPACITY],
            len: 0,
        }
    }

    /// # Panics
    ///
    /// Panics if the list is full
    pub fn push(&mut self, mv: Move) {
        self.moves[self.len].write(mv);
        self.len += 1;
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

impl Default for MoveList {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for MoveList {
    type Target = [Move];

    fn deref(&self) -> &Self::Target {
        // SAFETY: the first `len` moves are initialised by `push`
        unsafe { self.moves[..self.len].assume_init_ref() }
    }
}

pub fn generate_all<const GENERATE_UNLIKELY_MOVES: bool>(dst: &mut MoveList, pos: &Position) {
    let dst_mask = !pos.color_bb(pos.side_to_move());
    generate::<true, GENERATE_UNLIKELY_MOVES>(dst, pos, dst_mask);
}

pub fn generate_captures<const GENERATE_UNLIKELY_MOVES: bool>(dst: &mut MoveList, pos: &Position) {
    let dst_mask = pos.color_bb(pos.side_to_move().flip());
    generate::<false, GENERATE_UNLIKELY_MOVES>(dst, pos, dst_mask);
}

pub fn generate_non_captures<const GENERATE_UNLIKELY_MOVES: bool>(dst: &mut MoveList, pos: &Position) {
    let dst_mask = !pos.occupancy();
    generate::<true, GENERATE_UNLIKELY_MOVES>(dst, pos, dst_mask);
}

pub fn generate_recaptures<const GENERATE_UNLIKELY_MOVES: bool>(
    dst: &mut MoveList,
    pos: &Position,
    capture_square: Square,
) {
    assert!(pos.color_bb(pos.side_to_move().flip()).contains(capture_square));

    let dst_mask = Bitboard::from(capture_square);
    generate::<false, GENERATE_UNLIKELY_MOVES>(dst, pos, dst_mask);
}

fn generate<const GENERATE_DROPS: bool, const GENERATE_UNLIKELY_MOVES: bool>(
    dst: &mut MoveList,
    pos: &Position,
    mut dst_mask: Bitboard,
) {
    let stm = pos.side_to_move();
    let occ = pos.occupancy();
    let ksq = pos.king_square(stm);

    for to in king_attacks(ksq) & dst_mask {
        dst.push(Move::normal(ksq, to));
    }

    if pos.checkers().is_multiple() {
        return;
    }

    let mut drop_mask = dst_mask & !occ;

    if let Some(checker) = pos.checkers().lsb() {
        let check_ray = ray_between(ksq, checker);

        dst_mask &= check_ray | pos.checkers();
        drop_mask &= check_ray;
    }

    for piece_type in PieceType::ALL {
        if piece_type == PieceType::King {
            continue;
        }

        for from in pos.piece_bb(stm, piece_type) {
            let attacks = piece_attacks(stm, piece_type, from, occ) & dst_mask;

            if piece_type.can_promote() {
                for to in attacks & promotion_mask(stm, from) {
                    dst.push(Move::promotion(from, to));
                }
            }

            for to in attacks & non_promotion_mask::<GENERATE_UNLIKELY_MOVES>(stm, piece_type, from) {
                dst.push(Move::normal(from, to))
            }
        }
    }

    if GENERATE_DROPS {
        if drop_mask.is_empty() {
            return;
        }

        for (piece_type, _) in pos.hand(stm) {
            let restriction = if piece_type == PieceType::Pawn {
                pawn_drop_mask(stm, pos.piece_bb(stm, PieceType::Pawn))
            } else {
                !promotion_required_zone(stm, piece_type)
            };

            for to in drop_mask & restriction {
                dst.push(Move::drop(piece_type, to));
            }
        }
    }
}

fn promotion_mask(color: Color, from: Square) -> Bitboard {
    let zone = promotion_zone(color);
    if zone.contains(from) { Bitboard::ALL } else { zone }
}

fn non_promotion_mask<const GENERATE_UNLIKELY_MOVES: bool>(
    color: Color,
    piece_type: PieceType,
    from: Square,
) -> Bitboard {
    let mask = !promotion_required_zone(color, piece_type);

    if GENERATE_UNLIKELY_MOVES {
        return mask;
    }

    match piece_type {
        PieceType::Pawn | PieceType::Bishop | PieceType::Rook => mask & !promotion_mask(color, from),
        PieceType::Lance => mask & !Bitboard::from(Rank::Rank2.relative(color)),
        _ => mask,
    }
}
