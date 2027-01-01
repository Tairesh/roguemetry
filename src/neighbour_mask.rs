use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign};
use std::str::FromStr;

use super::{Direction, DIR8};

/// Which of a tile's eight neighbours match it, one bit each: the state an
/// autotiler picks a tile by.
///
/// The bit of a direction is `0x80 >> i`, where `i` is its index in [`DIR8`],
/// so the binary notation reads `N NE E SE S SW W NW` left to right:
/// `0b1000_0000` is "North only". [`Direction::Here`] has no bit.
///
/// [`Display`](fmt::Display) and [`FromStr`] use that same order as eight
/// `0`/`1` characters; with `serde` the mask is a bare number.
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct NeighbourMask(u8);

/// A string [`NeighbourMask::from_str`] rejects: anything but eight
/// characters, each `0` or `1`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NeighbourMaskParseError;

impl fmt::Display for NeighbourMaskParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a neighbour mask is eight characters, each 0 or 1")
    }
}

impl std::error::Error for NeighbourMaskParseError {}

/// The bits of the four orthogonal directions.
const ORTHOGONALS: u8 = 0xAA;

const fn bit(dir: Direction) -> u8 {
    match dir.dir8_index() {
        Some(i) => 0x80 >> i,
        None => 0,
    }
}

impl NeighbourMask {
    /// No neighbour matches.
    pub const EMPTY: Self = Self(0);
    /// All eight neighbours match.
    pub const ALL: Self = Self(0xFF);

    /// The mask of a raw value; every `u8` is one.
    #[inline]
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    /// The raw value, `0..=255`.
    #[inline]
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// The mask of the directions `matches` returns `true` for; it is asked
    /// once for each direction of [`DIR8`], in order.
    #[must_use]
    pub fn from_fn(mut matches: impl FnMut(Direction) -> bool) -> Self {
        DIR8.into_iter().filter(|&dir| matches(dir)).collect()
    }

    /// Whether the neighbour in `dir` matches; `false` for [`Direction::Here`].
    #[inline]
    #[must_use]
    pub const fn contains(self, dir: Direction) -> bool {
        self.0 & bit(dir) != 0
    }

    /// Mark the neighbour in `dir` as matching; [`Direction::Here`] changes nothing.
    #[inline]
    pub const fn insert(&mut self, dir: Direction) {
        self.0 |= bit(dir);
    }

    /// Mark the neighbour in `dir` as not matching; [`Direction::Here`] changes nothing.
    #[inline]
    pub const fn remove(&mut self, dir: Direction) {
        self.0 &= !bit(dir);
    }

    /// This mask with the neighbour in `dir` matching.
    #[inline]
    #[must_use]
    pub const fn with(self, dir: Direction) -> Self {
        Self(self.0 | bit(dir))
    }

    /// This mask with the neighbour in `dir` not matching.
    #[inline]
    #[must_use]
    pub const fn without(self, dir: Direction) -> Self {
        Self(self.0 & !bit(dir))
    }

    /// This mask without the diagonals that cannot change the picture: a
    /// diagonal neighbour counts only when both orthogonal neighbours next to
    /// it match (`NorthEast` needs `North` and `East`, and so on round).
    ///
    /// The 256 masks collapse to 47; collapsing a collapsed mask returns it.
    #[inline]
    #[must_use]
    pub const fn collapsed(self) -> Self {
        // Rotating by one puts each neighbour's bit on the slot next to it, so
        // a diagonal slot holds a 1 in both rotations only when the
        // orthogonals on both sides of it match.
        let both_sides = self.0.rotate_right(1) & self.0.rotate_left(1);
        Self(self.0 & (ORTHOGONALS | both_sides))
    }
}

impl From<u8> for NeighbourMask {
    fn from(bits: u8) -> Self {
        Self(bits)
    }
}

impl From<NeighbourMask> for u8 {
    fn from(mask: NeighbourMask) -> Self {
        mask.0
    }
}

/// Eight characters, `1` where the neighbour matches, in the order
/// `N NE E SE S SW W NW`. Always exactly eight: a width or an alignment in
/// the format string is ignored.
impl fmt::Display for NeighbourMask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08b}", self.0)
    }
}

/// The inverse of `Display`.
impl FromStr for NeighbourMask {
    type Err = NeighbourMaskParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // `from_str_radix` alone would take a leading `+`.
        if s.len() != 8 || s.starts_with('+') {
            return Err(NeighbourMaskParseError);
        }
        u8::from_str_radix(s, 2)
            .map(Self)
            .map_err(|_| NeighbourMaskParseError)
    }
}

impl FromIterator<Direction> for NeighbourMask {
    fn from_iter<I: IntoIterator<Item = Direction>>(iter: I) -> Self {
        iter.into_iter().fold(Self::EMPTY, Self::with)
    }
}

impl BitOr for NeighbourMask {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitAnd for NeighbourMask {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl BitOrAssign for NeighbourMask {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAndAssign for NeighbourMask {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

#[cfg(test)]
mod tests {
    use super::{NeighbourMask, NeighbourMaskParseError};
    use crate::{Direction, DIR8};

    #[test]
    fn each_direction_owns_the_bit_of_its_dir8_index() {
        for (i, dir) in DIR8.into_iter().enumerate() {
            assert_eq!(NeighbourMask::EMPTY.with(dir).bits(), 0x80u8 >> i);
        }
    }

    #[test]
    fn empty_and_all_are_the_two_ends() {
        assert_eq!(NeighbourMask::EMPTY.bits(), 0);
        assert_eq!(NeighbourMask::ALL.bits(), 0xFF);
        assert_eq!(NeighbourMask::default(), NeighbourMask::EMPTY);
    }

    #[test]
    fn insert_and_remove_round_trip_for_every_direction() {
        for dir in DIR8 {
            let mut mask = NeighbourMask::EMPTY;
            assert!(!mask.contains(dir));
            mask.insert(dir);
            assert!(mask.contains(dir));
            assert_eq!(mask, NeighbourMask::EMPTY.with(dir));
            // Setting a set bit and clearing a clear one change nothing.
            mask.insert(dir);
            assert_eq!(mask, NeighbourMask::EMPTY.with(dir));
            mask.remove(dir);
            assert_eq!(mask, NeighbourMask::EMPTY);
            mask.remove(dir);
            assert_eq!(mask, NeighbourMask::EMPTY);
            assert_eq!(NeighbourMask::EMPTY.without(dir), NeighbourMask::EMPTY);
            assert_eq!(NeighbourMask::ALL.with(dir), NeighbourMask::ALL);

            let mut full = NeighbourMask::ALL;
            assert!(full.contains(dir));
            full.remove(dir);
            assert!(!full.contains(dir));
            assert_eq!(full, NeighbourMask::ALL.without(dir));
            assert_eq!(full.bits().count_ones(), 7);
        }
    }

    #[test]
    fn here_changes_nothing() {
        let mut mask = NeighbourMask::from_bits(0xA5);
        mask.insert(Direction::Here);
        assert_eq!(mask.bits(), 0xA5);
        mask.remove(Direction::Here);
        assert_eq!(mask.bits(), 0xA5);
        assert_eq!(mask.with(Direction::Here).bits(), 0xA5);
        assert_eq!(mask.without(Direction::Here).bits(), 0xA5);
        assert!(!NeighbourMask::ALL.contains(Direction::Here));
    }

    #[test]
    fn from_fn_asks_dir8_in_order() {
        let mut asked = Vec::new();
        let mask = NeighbourMask::from_fn(|dir| {
            asked.push(dir);
            matches!(dir, Direction::North | Direction::SouthWest)
        });
        assert_eq!(asked, DIR8);
        assert_eq!(mask.bits(), 0x84);
    }

    #[test]
    fn collects_from_directions() {
        let mask: NeighbourMask = [
            Direction::East,
            Direction::Here,
            Direction::East,
            Direction::NorthWest,
        ]
        .into_iter()
        .collect();
        assert_eq!(mask.bits(), 0x21);
    }

    #[test]
    fn converts_to_and_from_u8() {
        assert_eq!(NeighbourMask::from(0x42u8).bits(), 0x42);
        assert_eq!(u8::from(NeighbourMask::from_bits(0x42)), 0x42);
    }

    #[test]
    fn or_and_and_work_on_the_bits() {
        let a = NeighbourMask::from_bits(0xC0);
        let b = NeighbourMask::from_bits(0x60);
        assert_eq!((a | b).bits(), 0xE0);
        assert_eq!((a & b).bits(), 0x40);

        let mut c = a;
        c |= b;
        assert_eq!(c.bits(), 0xE0);
        c &= b;
        assert_eq!(c.bits(), 0x60);
        let mut d = a;
        d &= b;
        assert_eq!(d.bits(), 0x40);
    }

    #[test]
    fn displays_as_eight_bits_clockwise_from_north() {
        let only = |dir| NeighbourMask::EMPTY.with(dir).to_string();
        assert_eq!(only(Direction::North), "10000000");
        assert_eq!(only(Direction::East), "00100000");
        assert_eq!(only(Direction::NorthWest), "00000001");
        assert_eq!(NeighbourMask::ALL.to_string(), "11111111");
        assert_eq!(NeighbourMask::EMPTY.to_string(), "00000000");
        // A width in the format string is ignored.
        assert_eq!(format!("{:>12}", NeighbourMask::ALL), "11111111");
    }

    #[test]
    fn parses_what_it_displays() {
        for bits in 0..=u8::MAX {
            let mask = NeighbourMask::from_bits(bits);
            assert_eq!(mask.to_string().parse(), Ok(mask));
        }
    }

    #[test]
    fn rejects_anything_but_eight_zeros_and_ones() {
        for bad in [
            "",
            "1",
            "1000000",
            "100000000",
            "000000001",
            // `from_str_radix` would take this one.
            "+1000000",
            "-1000000",
            " 1000000",
            "1000000 ",
            " 10000000",
            "10000000 ",
            "10000000\n",
            "10000002",
            "1000000a",
            "１0000000",
            // Eight bytes, so the length check lets it through.
            "１00000",
        ] {
            assert_eq!(
                bad.parse::<NeighbourMask>(),
                Err(NeighbourMaskParseError),
                "{bad:?}"
            );
        }
        let _: &dyn std::error::Error = &NeighbourMaskParseError;
        assert_eq!(
            NeighbourMaskParseError.to_string(),
            "a neighbour mask is eight characters, each 0 or 1"
        );
    }

    #[test]
    fn collapsing_drops_a_diagonal_lacking_an_orthogonal() {
        let collapsed = |s: &str| s.parse::<NeighbourMask>().unwrap().collapsed().to_string();
        assert_eq!(collapsed("01000000"), "00000000");
        assert_eq!(collapsed("10100000"), "10100000");
        assert_eq!(collapsed("11100000"), "11100000");
        assert_eq!(collapsed("11000000"), "10000000");
        // SE sits between E and S, SW between S and W.
        assert_eq!(collapsed("00111000"), "00111000");
        assert_eq!(collapsed("00110000"), "00100000");
        assert_eq!(collapsed("00011000"), "00001000");
        assert_eq!(collapsed("00001110"), "00001110");
        assert_eq!(collapsed("00001100"), "00001000");
        assert_eq!(collapsed("00000110"), "00000010");
        // NW sits between W and N, across the ends of the byte.
        assert_eq!(collapsed("10000011"), "10000011");
        assert_eq!(collapsed("10000001"), "10000000");
        assert_eq!(collapsed("00000011"), "00000010");
        assert_eq!(collapsed("11111111"), "11111111");
        assert_eq!(collapsed("01010101"), "00000000");
    }

    #[test]
    fn collapsing_is_idempotent_and_leaves_47_masks() {
        let mut distinct = std::collections::HashSet::new();
        for bits in 0..=u8::MAX {
            let once = NeighbourMask::from_bits(bits).collapsed();
            assert_eq!(once.collapsed(), once);
            // Orthogonals are never touched.
            assert_eq!(once.bits() & 0xAA, bits & 0xAA);
            distinct.insert(once);
        }
        assert_eq!(distinct.len(), 47);
    }

    /// The test that fails without `serde(transparent)`.
    #[cfg(feature = "serde")]
    #[test]
    fn deserializes_from_a_bare_number() {
        use serde::de::value::{Error, U8Deserializer};
        use serde::Deserialize;

        let mask = NeighbourMask::deserialize(U8Deserializer::<Error>::new(0x80)).unwrap();
        assert_eq!(mask, NeighbourMask::EMPTY.with(Direction::North));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_as_a_bare_number() {
        // serde implements `Serializer` for `&mut fmt::Formatter`.
        struct Wire(NeighbourMask);
        impl std::fmt::Display for Wire {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                serde::Serialize::serialize(&self.0, f)
            }
        }
        assert_eq!(Wire(NeighbourMask::from_bits(0x80)).to_string(), "128");
    }
}
