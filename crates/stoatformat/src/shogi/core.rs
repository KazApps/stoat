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
use std::fmt::{Display, Formatter, Write};
use std::str::FromStr;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Color {
    Sente,
    Gote,
}

impl Color {
    pub const COUNT: usize = 2;
    pub const ALL: [Self; Self::COUNT] = [Self::Sente, Self::Gote];

    #[must_use]
    pub const fn flip(self) -> Self {
        match self {
            Self::Sente => Self::Gote,
            Self::Gote => Self::Sente,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum PieceType {
    Pawn,
    Lance,
    Knight,
    Silver,
    Bishop,
    Rook,
    Gold,
    King,
    ProPawn,
    ProLance,
    ProKnight,
    ProSilver,
    Horse,
    Dragon,
}

impl PieceType {
    pub const COUNT: usize = 14;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Pawn,
        Self::Lance,
        Self::Knight,
        Self::Silver,
        Self::Bishop,
        Self::Rook,
        Self::Gold,
        Self::King,
        Self::ProPawn,
        Self::ProLance,
        Self::ProKnight,
        Self::ProSilver,
        Self::Horse,
        Self::Dragon,
    ];

    pub const HAND_PIECE_TYPES: [Self; 7] = [
        Self::Pawn,
        Self::Lance,
        Self::Knight,
        Self::Silver,
        Self::Bishop,
        Self::Rook,
        Self::Gold,
    ];

    pub const MAX_IN_HAND: [u32; Self::HAND_PIECE_TYPES.len()] = [18, 4, 4, 4, 2, 2, 4];

    #[must_use]
    pub fn is_promoted(self) -> bool {
        self as u8 & 0b1000 != 0
    }

    #[must_use]
    pub fn can_promote(self) -> bool {
        self as u8 <= Self::Rook as u8
    }

    /// # Panics
    ///
    /// Panics if `self` cannot promote
    #[must_use]
    pub fn promoted(self) -> Self {
        assert!(self.can_promote());
        Self::try_from(self as u8 | 0b1000).unwrap()
    }

    #[must_use]
    pub fn unpromoted(self) -> Self {
        Self::try_from(self as u8 & 0b0111).unwrap()
    }

    #[must_use]
    pub fn with_color(self, color: Color) -> Piece {
        Piece::new(color, self)
    }

    const STRS: [&str; Self::COUNT] = [
        "P", "L", "N", "S", "B", "R", "G", "K", "+P", "+L", "+N", "+S", "+B", "+R",
    ];
}

impl Display for PieceType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(Self::STRS[*self])
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum PieceStrError {
    WrongLength,
    InvalidPiece,
}

impl FromStr for PieceType {
    type Err = PieceStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() || s.len() > 2 {
            return Err(PieceStrError::WrongLength);
        }

        Self::ALL
            .into_iter()
            .find(|&piece| Self::STRS[piece] == s)
            .ok_or(PieceStrError::InvalidPiece)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Piece {
    SentePawn,
    GotePawn,
    SenteLance,
    GoteLance,
    SenteKnight,
    GoteKnight,
    SenteSilver,
    GoteSilver,
    SenteBishop,
    GoteBishop,
    SenteRook,
    GoteRook,
    SenteGold,
    GoteGold,
    SenteKing,
    GoteKing,
    SenteProPawn,
    GoteProPawn,
    SenteProLance,
    GoteProLance,
    SenteProKnight,
    GoteProKnight,
    SenteProSilver,
    GoteProSilver,
    SenteHorse,
    GoteHorse,
    SenteDragon,
    GoteDragon,
}

impl Piece {
    pub const COUNT: usize = 28;
    pub const ALL: [Self; Self::COUNT] = [
        Self::SentePawn,
        Self::GotePawn,
        Self::SenteLance,
        Self::GoteLance,
        Self::SenteKnight,
        Self::GoteKnight,
        Self::SenteSilver,
        Self::GoteSilver,
        Self::SenteBishop,
        Self::GoteBishop,
        Self::SenteRook,
        Self::GoteRook,
        Self::SenteGold,
        Self::GoteGold,
        Self::SenteKing,
        Self::GoteKing,
        Self::SenteProPawn,
        Self::GoteProPawn,
        Self::SenteProLance,
        Self::GoteProLance,
        Self::SenteProKnight,
        Self::GoteProKnight,
        Self::SenteProSilver,
        Self::GoteProSilver,
        Self::SenteHorse,
        Self::GoteHorse,
        Self::SenteDragon,
        Self::GoteDragon,
    ];

    #[must_use]
    pub fn new(color: Color, piece_type: PieceType) -> Self {
        Piece::try_from(color as u8 | ((piece_type as u8) << 1)).unwrap()
    }

    #[must_use]
    pub fn color(self) -> Color {
        Color::try_from(self as u8 & 1).unwrap()
    }

    #[must_use]
    pub fn piece_type(self) -> PieceType {
        PieceType::try_from(self as u8 >> 1).unwrap()
    }

    #[must_use]
    pub fn is_promoted(self) -> bool {
        self as u8 & 0b10000 != 0
    }

    #[must_use]
    pub fn can_promote(self) -> bool {
        self as u8 <= Self::GoteRook as u8
    }

    /// # Panics
    ///
    /// Panics if `self` cannot promote
    #[must_use]
    pub fn promoted(self) -> Self {
        assert!(self.can_promote());
        Self::try_from(self as u8 | 0b10000).unwrap()
    }

    #[must_use]
    pub fn unpromoted(self) -> Self {
        Self::try_from(self as u8 & 0b01111).unwrap()
    }

    #[rustfmt::skip]
    const STRS: [&str; Self::COUNT] = [
        "P", "p", "L", "l", "N", "n", "S", "s", "B", "b", "R", "r", "G", "g", "K", "k",
        "+P", "+p", "+L", "+l", "+N", "+n", "+S", "+s", "+B", "+b", "+R", "+r",
    ];
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(Self::STRS[*self])
    }
}

impl FromStr for Piece {
    type Err = PieceStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() || s.len() > 2 {
            return Err(PieceStrError::WrongLength);
        }

        Self::ALL
            .into_iter()
            .find(|&piece| Self::STRS[piece] == s)
            .ok_or(PieceStrError::InvalidPiece)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum File {
    File1,
    File2,
    File3,
    File4,
    File5,
    File6,
    File7,
    File8,
    File9,
}

impl File {
    pub const COUNT: usize = 9;
    pub const ALL: [Self; Self::COUNT] = [
        Self::File1,
        Self::File2,
        Self::File3,
        Self::File4,
        Self::File5,
        Self::File6,
        Self::File7,
        Self::File8,
        Self::File9,
    ];

    #[must_use]
    pub fn relative(self, color: Color) -> Self {
        if color == Color::Sente {
            self
        } else {
            Self::try_from(Self::COUNT as u8 - 1 - self as u8).unwrap()
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Rank {
    Rank1,
    Rank2,
    Rank3,
    Rank4,
    Rank5,
    Rank6,
    Rank7,
    Rank8,
    Rank9,
}

impl Rank {
    pub const COUNT: usize = 9;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Rank1,
        Self::Rank2,
        Self::Rank3,
        Self::Rank4,
        Self::Rank5,
        Self::Rank6,
        Self::Rank7,
        Self::Rank8,
        Self::Rank9,
    ];

    #[must_use]
    pub fn relative(self, color: Color) -> Self {
        if color == Color::Sente {
            self
        } else {
            Self::try_from(Self::COUNT as u8 - 1 - self as u8).unwrap()
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
#[rustfmt::skip]
pub enum Square {
    S11, S12, S13, S14, S15, S16, S17, S18, S19,
    S21, S22, S23, S24, S25, S26, S27, S28, S29,
    S31, S32, S33, S34, S35, S36, S37, S38, S39,
    S41, S42, S43, S44, S45, S46, S47, S48, S49,
    S51, S52, S53, S54, S55, S56, S57, S58, S59,
    S61, S62, S63, S64, S65, S66, S67, S68, S69,
    S71, S72, S73, S74, S75, S76, S77, S78, S79,
    S81, S82, S83, S84, S85, S86, S87, S88, S89,
    S91, S92, S93, S94, S95, S96, S97, S98, S99,
}

impl Square {
    pub const COUNT: usize = 81;

    #[rustfmt::skip]
    pub const ALL: [Self; Self::COUNT] = [
        Self::S11, Self::S12, Self::S13, Self::S14, Self::S15, Self::S16, Self::S17, Self::S18, Self::S19,
        Self::S21, Self::S22, Self::S23, Self::S24, Self::S25, Self::S26, Self::S27, Self::S28, Self::S29,
        Self::S31, Self::S32, Self::S33, Self::S34, Self::S35, Self::S36, Self::S37, Self::S38, Self::S39,
        Self::S41, Self::S42, Self::S43, Self::S44, Self::S45, Self::S46, Self::S47, Self::S48, Self::S49,
        Self::S51, Self::S52, Self::S53, Self::S54, Self::S55, Self::S56, Self::S57, Self::S58, Self::S59,
        Self::S61, Self::S62, Self::S63, Self::S64, Self::S65, Self::S66, Self::S67, Self::S68, Self::S69,
        Self::S71, Self::S72, Self::S73, Self::S74, Self::S75, Self::S76, Self::S77, Self::S78, Self::S79,
        Self::S81, Self::S82, Self::S83, Self::S84, Self::S85, Self::S86, Self::S87, Self::S88, Self::S89,
        Self::S91, Self::S92, Self::S93, Self::S94, Self::S95, Self::S96, Self::S97, Self::S98, Self::S99,
    ];

    #[must_use]
    pub fn from_file_rank(file: File, rank: Rank) -> Self {
        Square::try_from(file as u8 * 9 + rank as u8).unwrap()
    }

    #[must_use]
    pub fn file(self) -> File {
        File::try_from(self as u8 / 9).unwrap()
    }

    #[must_use]
    pub fn rank(self) -> Rank {
        Rank::try_from(self as u8 % 9).unwrap()
    }

    #[must_use]
    pub fn relative(self, color: Color) -> Self {
        if color == Color::Sente {
            self
        } else {
            Self::try_from(Self::COUNT as u8 - 1 - self as u8).unwrap()
        }
    }

    #[must_use]
    pub fn rotate180(self) -> Self {
        Self::try_from(80 - self as u8).unwrap()
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_char((b'1' + self.file() as u8) as char)?;
        f.write_char((b'a' + self.rank() as u8) as char)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SquareStrError {
    WrongLength,
    InvalidFile,
    InvalidRank,
}

impl FromStr for Square {
    type Err = SquareStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();

        if bytes.len() != 2 {
            return Err(SquareStrError::WrongLength);
        }

        let file = bytes[0];
        let rank = bytes[1];

        if !(b'1'..=b'9').contains(&file) {
            return Err(SquareStrError::InvalidFile);
        }

        if !(b'a'..=b'i').contains(&rank) {
            return Err(SquareStrError::InvalidRank);
        }

        let file = File::try_from(file - b'1').unwrap();
        let rank = Rank::try_from(rank - b'a').unwrap();

        Ok(Self::from_file_rank(file, rank))
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(i8)]
pub enum Direction {
    North = -1,
    South = 1,
    East = -9,
    West = 9,
    NorthEast = -10,
    NorthWest = 8,
    SouthEast = -8,
    SouthWest = 10,
}

impl Direction {
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
            Self::NorthEast => Self::SouthWest,
            Self::NorthWest => Self::SouthEast,
            Self::SouthEast => Self::NorthWest,
            Self::SouthWest => Self::NorthEast,
        }
    }
}

macro_rules! impl_indexed_enum {
    ($enum:ty) => {
        impl TryFrom<u8> for $enum {
            type Error = ();

            fn try_from(value: u8) -> Result<Self, Self::Error> {
                if value < Self::COUNT as u8 {
                    // SAFETY: value is in the range
                    Ok(unsafe { std::mem::transmute::<u8, $enum>(value) })
                } else {
                    Err(())
                }
            }
        }

        impl<T> std::ops::Index<$enum> for [T; <$enum>::COUNT] {
            type Output = T;

            fn index(&self, value: $enum) -> &Self::Output {
                &self[value as usize]
            }
        }

        impl<T> std::ops::IndexMut<$enum> for [T; <$enum>::COUNT] {
            fn index_mut(&mut self, value: $enum) -> &mut Self::Output {
                &mut self[value as usize]
            }
        }
    };
}

impl_indexed_enum!(Color);
impl_indexed_enum!(PieceType);
impl_indexed_enum!(Piece);
impl_indexed_enum!(File);
impl_indexed_enum!(Rank);
impl_indexed_enum!(Square);
