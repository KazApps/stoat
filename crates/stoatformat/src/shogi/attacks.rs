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

use crate::shogi::bitboard::Bitboard;
use crate::shogi::core::Direction::*;
use crate::shogi::core::{
    Color, Direction,
    PieceType::{self, *},
    Square,
};

macro_rules! generate_attacks {
    (|$bit:ident| [$($attack:expr),+]) => {{
        let mut attacks = [Bitboard::EMPTY; Square::COUNT];
        let mut i = 0;

        while i < Square::COUNT {
            let $bit = Bitboard::from_square(Square::ALL[i]);
            attacks[i] = Bitboard::EMPTY$(.or($attack))+;
            i += 1;
        }

        attacks
    }};
}

macro_rules! generate_sided_attacks {
    (|$color:ident, $bit:ident| [$($attack:expr),+]) => {{
        let $color = Color::Sente;
        let sente_attacks = generate_attacks!(|$bit| [$($attack),+]);
        let $color = Color::Gote;
        let gote_attacks = generate_attacks!(|$bit| [$($attack),+]);

        [sente_attacks, gote_attacks]
    }};
}

macro_rules! generate_rays {
    (|$past_a:ident, $past_b:ident| $ray:expr) => {{
        let mut rays = [[Bitboard::EMPTY; Square::COUNT]; Square::COUNT];
        let mut i = 0;

        while i < Square::COUNT {
            let mut j = 0;

            while j < Square::COUNT {
                let $past_a = generate_past_ray(Square::ALL[i], Square::ALL[j]);
                let $past_b = generate_past_ray(Square::ALL[j], Square::ALL[i]);

                rays[i][j] = $ray;
                j += 1;
            }

            i += 1;
        }

        rays
    }};
}

#[must_use]
pub fn pawn_attacks(color: Color, square: Square) -> Bitboard {
    static PAWN_ATTACKS: [[Bitboard; Square::COUNT]; Color::COUNT] =
        generate_sided_attacks!(|color, bit| [bit.shift_relative(color, North)]);

    PAWN_ATTACKS[color][square]
}

#[must_use]
pub fn lance_attacks(color: Color, square: Square, occupied: Bitboard) -> Bitboard {
    match color {
        Color::Sente => line_attacks(ray(square, North), Bitboard::EMPTY, occupied),
        Color::Gote => line_attacks(Bitboard::EMPTY, ray(square, South), occupied),
    }
}

#[must_use]
pub fn knight_attacks(color: Color, square: Square) -> Bitboard {
    static KNIGHT_ATTACKS: [[Bitboard; Square::COUNT]; Color::COUNT] = generate_sided_attacks!(|color, bit| [
        bit.shift_relative(color, North).shift_relative(color, NorthEast),
        bit.shift_relative(color, North).shift_relative(color, NorthWest)
    ]);

    KNIGHT_ATTACKS[color][square]
}

#[must_use]
pub fn silver_attacks(color: Color, square: Square) -> Bitboard {
    static SILVER_ATTACKS: [[Bitboard; Square::COUNT]; Color::COUNT] = generate_sided_attacks!(|color, bit| [
        bit.shift(NorthEast),
        bit.shift(NorthWest),
        bit.shift(SouthEast),
        bit.shift(SouthWest),
        bit.shift_relative(color, North)
    ]);

    SILVER_ATTACKS[color][square]
}

#[must_use]
pub fn gold_attacks(color: Color, square: Square) -> Bitboard {
    static GOLD_ATTACKS: [[Bitboard; Square::COUNT]; Color::COUNT] = generate_sided_attacks!(|color, bit| [
        bit.shift(North),
        bit.shift(South),
        bit.shift(East),
        bit.shift(West),
        bit.shift_relative(color, NorthEast),
        bit.shift_relative(color, NorthWest)
    ]);

    GOLD_ATTACKS[color][square]
}

#[must_use]
pub fn bishop_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    line_attacks(ray(square, NorthEast), ray(square, SouthWest), occupied)
        | line_attacks(ray(square, SouthEast), ray(square, NorthWest), occupied)
}

#[must_use]
pub fn rook_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    line_attacks(ray(square, North), ray(square, South), occupied)
        | line_attacks(ray(square, East), ray(square, West), occupied)
}

#[must_use]
pub fn horse_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    bishop_attacks(square, occupied) | king_attacks(square)
}

#[must_use]
pub fn dragon_attacks(square: Square, occupied: Bitboard) -> Bitboard {
    rook_attacks(square, occupied) | king_attacks(square)
}

#[must_use]
pub fn king_attacks(square: Square) -> Bitboard {
    static KING_ATTACKS: [Bitboard; Square::COUNT] = generate_attacks!(|bit| [
        bit.shift(North),
        bit.shift(South),
        bit.shift(East),
        bit.shift(West),
        bit.shift(NorthEast),
        bit.shift(NorthWest),
        bit.shift(SouthEast),
        bit.shift(SouthWest)
    ]);

    KING_ATTACKS[square]
}

#[must_use]
pub fn piece_attacks(color: Color, piece_type: PieceType, square: Square, occupied: Bitboard) -> Bitboard {
    match piece_type {
        Pawn => pawn_attacks(color, square),
        Lance => lance_attacks(color, square, occupied),
        Knight => knight_attacks(color, square),
        Silver => silver_attacks(color, square),
        Gold | ProPawn | ProLance | ProKnight | ProSilver => gold_attacks(color, square),
        Bishop => bishop_attacks(square, occupied),
        Rook => rook_attacks(square, occupied),
        Horse => horse_attacks(square, occupied),
        Dragon => dragon_attacks(square, occupied),
        King => king_attacks(square),
    }
}

#[must_use]
pub fn non_sliding_attacks(color: Color, piece_type: PieceType, square: Square) -> Bitboard {
    match piece_type {
        Pawn | Lance => pawn_attacks(color, square),
        Knight => knight_attacks(color, square),
        Silver => silver_attacks(color, square),
        Gold | ProPawn | ProLance | ProKnight | ProSilver => gold_attacks(color, square),
        Bishop | Rook => Bitboard::EMPTY,
        King | Horse | Dragon => king_attacks(square),
    }
}

#[must_use]
pub fn ray_between(a: Square, b: Square) -> Bitboard {
    static BETWEEN_RAYS: [[Bitboard; Square::COUNT]; Square::COUNT] =
        generate_rays!(|past_a, past_b| past_a.and(past_b));

    BETWEEN_RAYS[a][b]
}

#[must_use]
pub fn ray_intersecting(a: Square, b: Square) -> Bitboard {
    static INTERSECTING_RAYS: [[Bitboard; Square::COUNT]; Square::COUNT] =
        generate_rays!(|past_a, past_b| past_a.or(past_b));

    INTERSECTING_RAYS[a][b]
}

#[must_use]
pub fn ray_past(a: Square, b: Square) -> Bitboard {
    static RAY_PAST: [[Bitboard; Square::COUNT]; Square::COUNT] = generate_rays!(|past_a, _past_b| past_a);
    RAY_PAST[a][b]
}

fn ray(square: Square, dir: Direction) -> Bitboard {
    RAYS[ray_index(dir)][square]
}

fn line_attacks(lower: Bitboard, upper: Bitboard, occupied: Bitboard) -> Bitboard {
    let (lower, upper, occupied) = (lower.0, upper.0, occupied.0);
    let nearest_lower = 1 << (lower & occupied | 1).ilog2();
    let upper_blockers = upper & occupied;
    let between = upper_blockers ^ upper_blockers.wrapping_sub(nearest_lower);

    Bitboard((lower | upper) & between)
}

const fn ray_index(dir: Direction) -> usize {
    match dir {
        North => 0,
        South => 1,
        East => 2,
        West => 3,
        NorthEast => 4,
        NorthWest => 5,
        SouthEast => 6,
        SouthWest => 7,
    }
}

const fn generate_ray(bit: Bitboard, dir: Direction) -> Bitboard {
    let mut ray = Bitboard::EMPTY;
    let mut bit = bit.shift(dir);

    while !bit.is_empty() {
        ray = ray.or(bit);
        bit = bit.shift(dir);
    }

    ray
}

const fn generate_past_ray(a: Square, b: Square) -> Bitboard {
    let mut i = 0;

    while i < DIRECTIONS.len() {
        let ray = RAYS[i][a as usize];

        if ray.contains(b) {
            return ray;
        }

        i += 1;
    }

    Bitboard::EMPTY
}

static RAYS: [[Bitboard; Square::COUNT]; 8] = {
    let dirs = [North, South, East, West, NorthEast, NorthWest, SouthEast, SouthWest];

    let mut rays = [[Bitboard::EMPTY; Square::COUNT]; 8];
    let mut i = 0;

    while i < dirs.len() {
        let dir = dirs[i];
        rays[i] = generate_attacks!(|bit| [generate_ray(bit, dir)]);
        i += 1;
    }

    rays
};

const DIRECTIONS: [Direction; 8] = [North, South, East, West, NorthEast, NorthWest, SouthEast, SouthWest];
