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
use crate::shogi::attacks::{
    bishop_attacks, gold_attacks, king_attacks, knight_attacks, lance_attacks, non_sliding_attacks, pawn_attacks,
    piece_attacks, ray_between, ray_intersecting, rook_attacks, silver_attacks,
};
use crate::shogi::bitboard::{Bitboard, pawn_drop_mask, promotion_required_zone, promotion_zone};
use crate::shogi::core::{Color, File, Piece, PieceStrError, PieceType, Rank, Square};
use crate::shogi::movegen::{MoveList, generate_all};
use crate::shogi::position::hand::Hand;
use crate::shogi::position::keys::PositionKeys;
use crate::shogi::shogimove::Move;
use std::fmt::{Display, Formatter, Write};
use std::str::FromStr;

pub mod hand;
mod keys;
mod zobrist;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Position {
    colors: [Bitboard; Color::COUNT],
    pieces: [Bitboard; PieceType::COUNT],
    mailbox: [Option<Piece>; Square::COUNT],
    hands: [Hand; Color::COUNT],
    keys: PositionKeys,
    checkers: Bitboard,
    pinned: [Bitboard; Color::COUNT],
    king_squares: [Square; Color::COUNT],
    side_to_move: Color,
    move_count: u16,
}

impl Position {
    #[must_use]
    pub fn startpos() -> Self {
        "lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1"
            .parse()
            .unwrap()
    }

    #[must_use]
    pub fn apply_move(&self, mv: Move) -> Self {
        let mut new_pos = *self;
        let stm = self.side_to_move();

        if mv.is_drop() {
            new_pos.drop_piece(mv.to(), mv.drop_piece().with_color(stm));
        } else {
            let piece = self.piece_on(mv.from()).unwrap();

            if mv.is_promotion() {
                new_pos.promote_piece(mv.from(), mv.to(), piece);
            } else {
                new_pos.move_piece(mv.from(), mv.to(), piece);
            }
        }

        new_pos.move_count = new_pos.move_count.wrapping_add(1);
        new_pos.flip_side_to_move();
        new_pos.update_attacks_after_move(mv.to());

        new_pos
    }

    #[must_use]
    pub fn apply_null_move(&self) -> Self {
        assert!(!self.is_in_check());

        let mut new_pos = *self;

        new_pos.move_count = new_pos.move_count.wrapping_add(1);
        new_pos.flip_side_to_move();
        new_pos.checkers = Bitboard::EMPTY;
        new_pos.update_sliding_checkers_and_pins();

        new_pos
    }

    #[must_use]
    pub fn occupancy(&self) -> Bitboard {
        self.colors[Color::Sente] | self.colors[Color::Gote]
    }

    #[must_use]
    pub fn color_bb(&self, color: Color) -> Bitboard {
        self.colors[color]
    }

    #[must_use]
    pub fn piece_type_bb(&self, piece_type: PieceType) -> Bitboard {
        self.pieces[piece_type]
    }

    #[must_use]
    pub fn piece_bb(&self, color: Color, piece_type: PieceType) -> Bitboard {
        self.color_bb(color) & self.piece_type_bb(piece_type)
    }

    #[must_use]
    pub fn piece_on(&self, square: Square) -> Option<Piece> {
        self.mailbox[square]
    }

    #[must_use]
    pub fn hand(&self, color: Color) -> Hand {
        self.hands[color]
    }

    #[must_use]
    pub fn key(&self) -> u64 {
        self.keys.all
    }

    #[must_use]
    pub fn board_key(&self) -> u64 {
        self.keys.board
    }

    #[must_use]
    pub fn castle_key(&self) -> u64 {
        self.keys.castle
    }

    #[must_use]
    pub fn cavalry_key(&self) -> u64 {
        self.keys.cavalry
    }

    #[must_use]
    pub fn king_hand_key(&self) -> u64 {
        self.keys.king_hand
    }

    #[must_use]
    pub fn kpr_key(&self) -> u64 {
        self.keys.kpr
    }

    #[must_use]
    pub fn is_in_check(&self) -> bool {
        !self.checkers.is_empty()
    }

    #[must_use]
    pub fn checkers(&self) -> Bitboard {
        self.checkers
    }

    #[must_use]
    pub fn pinned(&self, color: Color) -> Bitboard {
        self.pinned[color]
    }

    #[must_use]
    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    #[must_use]
    pub fn move_count(&self) -> u16 {
        self.move_count
    }

    #[must_use]
    pub fn king_square(&self, color: Color) -> Square {
        self.king_squares[color]
    }

    #[must_use]
    pub fn is_entering_king_win(&self) -> bool {
        if self.is_in_check() {
            return false;
        }

        let stm = self.side_to_move();
        let zone = promotion_zone(stm);

        let king = Bitboard::from(self.king_square(stm));

        if (zone & king).is_empty() {
            return false;
        }

        let pieces = zone & self.color_bb(stm) & !king;

        if pieces.count_ones() < 10 {
            return false;
        }

        let bishop_rooks = self.piece_type_bb(PieceType::Bishop)
            | self.piece_type_bb(PieceType::Rook)
            | self.piece_type_bb(PieceType::Horse)
            | self.piece_type_bb(PieceType::Dragon);

        let mut score = pieces.count_ones() + 4 * (pieces & bishop_rooks).count_ones();

        for (piece_type, count) in self.hand(stm) {
            score += match piece_type {
                PieceType::Bishop | PieceType::Rook => 5,
                _ => 1,
            } * count
        }

        score >= [28, 27][stm]
    }

    pub fn is_pseudo_legal(&self, mv: Move) -> bool {
        let stm = self.side_to_move();
        let mut checkers = self.checkers();

        let (block_mask, capture_mask) = match (checkers.pop_lsb(), checkers.pop_lsb()) {
            (None, _) => (Bitboard::ALL, Bitboard::ALL),
            (Some(checker), None) => (ray_between(self.king_square(stm), checker), Bitboard::from(checker)),
            (Some(_), Some(_)) => (Bitboard::EMPTY, Bitboard::EMPTY),
        };

        let to = mv.to();

        if mv.is_drop() {
            let piece_type = mv.drop_piece();

            if self.hand(stm).count(piece_type) == 0 {
                return false;
            }

            if self.occupancy().contains(to) {
                return false;
            }

            let drop_mask = match piece_type {
                PieceType::Pawn => pawn_drop_mask(stm, self.piece_bb(stm, PieceType::Pawn)),
                _ => !promotion_required_zone(stm, piece_type),
            };

            if !drop_mask.contains(to) {
                return false;
            }

            return block_mask.contains(to);
        }

        let from = mv.from();

        let Some(moving) = self.piece_on(from) else {
            return false;
        };

        if moving.color() != stm {
            return false;
        }

        if self.color_bb(stm).contains(to) {
            return false;
        }

        if mv.is_promotion() {
            if !moving.can_promote() {
                return false;
            }

            let zone = promotion_zone(stm);

            if !zone.contains(from) && !zone.contains(to) {
                return false;
            }
        } else if promotion_required_zone(stm, moving.piece_type()).contains(to) {
            return false;
        }

        if moving.piece_type() != PieceType::King && !(block_mask | capture_mask).contains(to) {
            return false;
        }

        piece_attacks(stm, moving.piece_type(), from, self.occupancy()).contains(to)
    }

    #[must_use]
    pub fn is_legal(&self, mv: Move) -> bool {
        let stm = self.side_to_move();
        let nstm = stm.flip();
        let stm_ksq = self.king_square(stm);
        let nstm_ksq = self.king_square(nstm);

        if mv.is_drop() {
            if mv.drop_piece() == PieceType::Pawn && pawn_attacks(stm, mv.to()).contains(nstm_ksq) {
                let pos = self.apply_move(mv);
                let mut moves = MoveList::new();

                generate_all::<false>(&mut moves, &pos);

                return moves.iter().any(|&mv| pos.is_legal(mv));
            }

            return true;
        }

        if mv.from() == stm_ksq {
            return !self.is_attacked(nstm, mv.to(), self.occupancy() ^ Bitboard::from(stm_ksq));
        }

        !self.pinned(stm).contains(mv.from()) || ray_intersecting(mv.from(), stm_ksq).contains(mv.to())
    }

    #[must_use]
    pub fn is_capture(&self, mv: Move) -> bool {
        self.piece_on(mv.to()).is_some()
    }

    #[must_use]
    pub fn is_attacked(&self, attacker: Color, square: Square, occupied: Bitboard) -> bool {
        !self.attackers_to(attacker, square, occupied).is_empty()
    }

    #[must_use]
    pub fn attackers_to(&self, attacker: Color, square: Square, occupied: Bitboard) -> Bitboard {
        let defender = attacker.flip();

        let horses = self.piece_bb(attacker, PieceType::Horse);
        let dragons = self.piece_bb(attacker, PieceType::Dragon);

        let pawns = self.piece_bb(attacker, PieceType::Pawn);
        let lances = self.piece_bb(attacker, PieceType::Lance);
        let knights = self.piece_bb(attacker, PieceType::Knight);
        let silvers = self.piece_bb(attacker, PieceType::Silver);
        let golds = (self.piece_type_bb(PieceType::Gold)
            | self.piece_type_bb(PieceType::ProPawn)
            | self.piece_type_bb(PieceType::ProLance)
            | self.piece_type_bb(PieceType::ProKnight)
            | self.piece_type_bb(PieceType::ProSilver))
            & self.color_bb(attacker);
        let bishops = self.piece_bb(attacker, PieceType::Bishop) | horses;
        let rooks = self.piece_bb(attacker, PieceType::Rook) | dragons;
        let kings = self.piece_bb(attacker, PieceType::King) | horses | dragons;

        (pawns & pawn_attacks(defender, square))
            | (lances & lance_attacks(defender, square, occupied))
            | (knights & knight_attacks(defender, square))
            | (silvers & silver_attacks(defender, square))
            | (golds & gold_attacks(defender, square))
            | (bishops & bishop_attacks(square, occupied))
            | (rooks & rook_attacks(square, occupied))
            | (kings & king_attacks(square))
    }

    fn empty() -> Self {
        Self {
            colors: [Bitboard::EMPTY; Color::COUNT],
            pieces: [Bitboard::EMPTY; PieceType::COUNT],
            mailbox: [None; Square::COUNT],
            hands: [Hand::default(); Color::COUNT],
            keys: PositionKeys::default(),
            checkers: Bitboard::EMPTY,
            pinned: [Bitboard::EMPTY; Color::COUNT],
            king_squares: [Square::S11; Color::COUNT],
            side_to_move: Color::Sente,
            move_count: 1,
        }
    }

    fn validate(&self) -> Result<(), SfenError> {
        for color in Color::ALL {
            if !self.piece_bb(color, PieceType::King).is_single() {
                return Err(SfenError::WrongNumberOfKings);
            }

            for piece_type in [PieceType::Pawn, PieceType::Lance, PieceType::Knight] {
                if !(self.piece_bb(color, piece_type) & promotion_required_zone(color, piece_type)).is_empty() {
                    return Err(SfenError::UnmovablePiece);
                }
            }
        }

        for piece_type in PieceType::HAND_PIECE_TYPES {
            let mut count = self.piece_type_bb(piece_type).count_ones()
                + self.hand(Color::Sente).count(piece_type)
                + self.hand(Color::Gote).count(piece_type);

            if piece_type.can_promote() {
                count += self.piece_type_bb(piece_type.promoted()).count_ones();
            }

            if count > PieceType::MAX_IN_HAND[piece_type as usize] {
                return Err(SfenError::TooManyPieces);
            }
        }

        let stm = self.side_to_move();

        if self.is_attacked(stm, self.king_square(stm.flip()), self.occupancy()) {
            return Err(SfenError::OpponentInCheck);
        }

        Ok(())
    }

    fn add_piece(&mut self, square: Square, piece: Piece) {
        assert!(self.piece_on(square).is_none());

        let color = piece.color();
        let piece_type = piece.piece_type();

        self.colors[color] |= Bitboard::from(square);
        self.pieces[piece_type] |= Bitboard::from(square);
        self.mailbox[square] = Some(piece);
        self.keys.flip_piece(piece, square);

        if piece_type == PieceType::King {
            self.king_squares[color] = square;
        }
    }

    fn move_piece(&mut self, from: Square, to: Square, piece: Piece) {
        let color = piece.color();
        let piece_type = piece.piece_type();

        if let Some(captured) = self.piece_on(to) {
            self.capture_piece(color, to, captured);
        }

        let from_to = Bitboard::from(from) | Bitboard::from(to);

        self.colors[color] ^= from_to;
        self.pieces[piece_type] ^= from_to;
        self.mailbox[from] = None;
        self.mailbox[to] = Some(piece);
        self.keys.move_piece(piece, from, to);

        if piece_type == PieceType::King {
            self.king_squares[color] = to;
        }
    }

    fn promote_piece(&mut self, from: Square, to: Square, piece: Piece) {
        if let Some(captured) = self.piece_on(to) {
            self.capture_piece(piece.color(), to, captured);
        }

        let promoted = piece.promoted();

        self.colors[piece.color()] ^= Bitboard::from(from) | Bitboard::from(to);
        self.pieces[piece.piece_type()] ^= Bitboard::from(from);
        self.pieces[promoted.piece_type()] |= Bitboard::from(to);
        self.mailbox[from] = None;
        self.mailbox[to] = Some(promoted);
        self.keys.flip_piece(piece, from);
        self.keys.flip_piece(promoted, to);
    }

    fn drop_piece(&mut self, square: Square, piece: Piece) {
        let color = piece.color();
        let piece_type = piece.piece_type();
        let count = self.hand(color).count(piece_type);

        assert!(count > 0);

        self.add_piece(square, piece);
        self.set_hand_count(color, piece_type, count - 1);
    }

    fn capture_piece(&mut self, color: Color, square: Square, captured: Piece) {
        assert_ne!(captured.color(), color);
        assert_ne!(captured.piece_type(), PieceType::King);

        let piece_type = captured.piece_type();
        let hand_piece_type = piece_type.unpromoted();
        let count = self.hand(color).count(hand_piece_type);

        self.colors[captured.color()] ^= Bitboard::from(square);
        self.pieces[piece_type] ^= Bitboard::from(square);
        self.keys.flip_piece(captured, square);
        self.set_hand_count(color, hand_piece_type, count + 1);
    }

    fn flip_side_to_move(&mut self) {
        self.side_to_move = self.side_to_move.flip();
        self.keys.flip_side_to_move();
    }

    fn set_hand_count(&mut self, color: Color, piece_type: PieceType, count: u32) {
        let before = self.hands[color].count(piece_type);

        self.hands[color].set(piece_type, count);
        self.keys.switch_hand_count(color, piece_type, before, count);
    }

    fn update_attacks(&mut self) {
        let stm = self.side_to_move();

        self.checkers = self.attackers_to(stm.flip(), self.king_square(stm), self.occupancy());
        self.update_sliding_checkers_and_pins();
    }

    fn update_attacks_after_move(&mut self, to: Square) {
        let stm = self.side_to_move();
        let piece = self.piece_on(to).unwrap();

        self.checkers = non_sliding_attacks(stm, piece.piece_type(), self.king_square(stm)) & Bitboard::from(to);
        self.update_sliding_checkers_and_pins();
    }

    fn update_sliding_checkers_and_pins(&mut self) {
        self.update_sided_sliding_checkers_and_pins(Color::Sente);
        self.update_sided_sliding_checkers_and_pins(Color::Gote);
    }

    fn update_sided_sliding_checkers_and_pins(&mut self, defender: Color) {
        self.pinned[defender] = Bitboard::EMPTY;

        let attacker = defender.flip();
        let defender_ksq = self.king_square(defender);
        let defender_occ = self.color_bb(defender);
        let attacker_occ = self.color_bb(attacker);
        let attacker_lances = self.piece_bb(attacker, PieceType::Lance);
        let attacker_bishops =
            (self.piece_type_bb(PieceType::Bishop) | self.piece_type_bb(PieceType::Horse)) & attacker_occ;
        let attacker_rooks =
            (self.piece_type_bb(PieceType::Rook) | self.piece_type_bb(PieceType::Dragon)) & attacker_occ;

        let potential_attackers = (lance_attacks(defender, defender_ksq, attacker_occ) & attacker_lances)
            | (bishop_attacks(defender_ksq, attacker_occ) & attacker_bishops)
            | (rook_attacks(defender_ksq, attacker_occ) & attacker_rooks);

        for potential_attacker in potential_attackers {
            let maybe_pinned = defender_occ & ray_between(potential_attacker, defender_ksq);

            if defender == self.side_to_move() && maybe_pinned.is_empty() {
                self.checkers |= Bitboard::from(potential_attacker);
            } else if maybe_pinned.is_single() {
                self.pinned[defender] |= maybe_pinned;
            }
        }
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for rank in Rank::ALL {
            let pieces = File::ALL.map(|file| self.piece_on(Square::from_file_rank(file, rank)));

            for group in pieces.chunk_by(|a, b| a.is_none() && b.is_none()).rev() {
                match group[0] {
                    Some(piece) => write!(f, "{}", piece)?,
                    None => write!(f, "{}", group.len())?,
                }
            }

            if rank != Rank::Rank9 {
                f.write_char('/')?;
            }
        }

        match self.side_to_move() {
            Color::Sente => f.write_str(" b ")?,
            Color::Gote => f.write_str(" w ")?,
        }

        if self.hand(Color::Sente).is_empty() && self.hand(Color::Gote).is_empty() {
            f.write_char('-')?;
        }

        for color in Color::ALL {
            for piece_type in [
                PieceType::Rook,
                PieceType::Bishop,
                PieceType::Gold,
                PieceType::Silver,
                PieceType::Knight,
                PieceType::Lance,
                PieceType::Pawn,
            ] {
                let count = self.hand(color).count(piece_type);

                if count > 0 {
                    if count > 1 {
                        write!(f, "{count}")?;
                    }

                    write!(f, "{}", piece_type.with_color(color))?;
                }
            }
        }

        write!(f, " {}", self.move_count)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SfenError {
    NonAsciiString,
    WrongNumberOfParts,
    WrongNumberOfFiles,
    WrongNumberOfRanks,
    InvalidPiece(PieceStrError),
    InvalidSideToMove,
    InvalidPieceInHand,
    InvalidCountInHand,
    MissingPieceInHand,
    InvalidMoveCount,
    WrongNumberOfKings,
    UnmovablePiece,
    TooManyPieces,
    OpponentInCheck,
}

impl FromStr for Position {
    type Err = SfenError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.is_ascii() {
            return Err(SfenError::NonAsciiString);
        }

        let parts: Vec<&str> = s.split_ascii_whitespace().collect();

        let (board, stm, hand, move_count) = match parts[..] {
            [board, stm, hand] => (board, stm, hand, None),
            [board, stm, hand, move_count] => (board, stm, hand, Some(move_count)),
            _ => return Err(SfenError::WrongNumberOfParts),
        };

        let ranks: Vec<&str> = board.split('/').collect();

        if ranks.len() != Rank::COUNT {
            return Err(SfenError::WrongNumberOfRanks);
        }

        let mut pos = Self::empty();

        for (rank, rank_str) in Rank::ALL.into_iter().zip(ranks) {
            let mut files = File::ALL.into_iter().rev();

            for token in rank_str.split_inclusive(|c| c != '+') {
                if let [digit @ b'1'..=b'9'] = *token.as_bytes() {
                    files
                        .nth(usize::from(digit - b'1'))
                        .ok_or(SfenError::WrongNumberOfFiles)?;

                    continue;
                }

                let file = files.next().ok_or(SfenError::WrongNumberOfFiles)?;
                let piece = token.parse().map_err(SfenError::InvalidPiece)?;

                pos.add_piece(Square::from_file_rank(file, rank), piece);
            }

            if files.next().is_some() {
                return Err(SfenError::WrongNumberOfFiles);
            }
        }

        match stm {
            "b" => {}
            "w" => pos.flip_side_to_move(),
            _ => return Err(SfenError::InvalidSideToMove),
        }

        if hand != "-" {
            let is_piece = |c: char| !c.is_ascii_digit();

            for token in hand.split_inclusive(is_piece) {
                let (count, piece) = token.split_at(token.find(is_piece).ok_or(SfenError::MissingPieceInHand)?);
                let piece: Piece = piece.parse().map_err(|_| SfenError::InvalidPieceInHand)?;
                let color = piece.color();
                let piece_type = piece.piece_type();

                if piece_type == PieceType::King {
                    return Err(SfenError::InvalidPieceInHand);
                }

                let added = match count {
                    "" => 1,
                    _ => count.parse::<u32>().map_err(|_| SfenError::InvalidCountInHand)?,
                };

                let count = pos.hand(color).count(piece_type).saturating_add(added);

                if added == 0 || count > PieceType::MAX_IN_HAND[piece_type as usize] {
                    return Err(SfenError::InvalidCountInHand);
                }

                pos.set_hand_count(color, piece_type, count);
            }
        }

        if let Some(move_count) = move_count {
            pos.move_count = move_count.parse().map_err(|_| SfenError::InvalidMoveCount)?;
        }

        pos.validate()?;
        pos.update_attacks();

        Ok(pos)
    }
}
