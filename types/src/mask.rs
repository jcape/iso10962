//! CFI code masks, used to match codes with wildcards.

use crate::{
    Attr1, Attr2, Attr3, Attr4, AttrPos, CATEGORY_IDX, CFI_LENGTH, Category, Code, Error,
    GROUP_IDX, Group, Result,
};

/// The byte used as a wildcard in a [`Mask`].
const WILDCARD: u8 = b'X';

/// A 6-byte CFI code pattern in which `X` bytes are wildcards.
///
/// A mask compares equal to a [`Code`] when every non-`X` byte of the mask equals the
/// corresponding byte of the code. Masks are built with a [`MaskBuilder`].
///
/// # Examples
///
/// Match any code whose group byte is `S`, regardless of category or attributes:
///
/// ```rust
/// use iso10962_types::{Code, Group, MaskBuilder};
///
/// let mask = MaskBuilder::new().group(Some(Group::S)).build();
///
/// let common_shares = Code::from_bytes(b"ESVUFR").expect("valid code");
/// let securities_lending = Code::from_bytes(b"LSCNXF").expect("valid code");
/// let preferred_shares = Code::from_bytes(b"EPVRFR").expect("valid code");
///
/// assert_eq!(mask, common_shares);
/// assert_eq!(securities_lending, mask);
/// assert_ne!(mask, preferred_shares);
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Mask([u8; CFI_LENGTH]);

impl Mask {
    /// A mask of all wildcards (`XXXXXX`), which matches every code.
    pub const ANY: Self = Self([WILDCARD; CFI_LENGTH]);

    /// Masks covering most CAT[^cat] reportable equities.
    ///
    /// - `ES` is common stock.
    /// - `EP` is preferred stock.
    /// - `EC` is convertible common stock, and `EF` is convertible preferred stock.
    /// - `ED` is ADRs and other receipts for stock.
    /// - `EL` is units in a partnership, like MLPs.
    /// - `EY` and `EM` are tracking stocks, units, and other kinds of stock.
    /// - `CE`, `CI`, `CB`, and `CM` are funds, like ETFs, closed-end funds, and REITs.
    /// - `DE` is ETNs.
    /// - `RW`, `RS`, and `RA` are warrants and rights.
    ///
    /// Some ETNs and units use other codes. These masks do not match them.
    ///
    /// [^cat]: The US Consolidated Audit Trail.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use iso10962_types::{Code, Mask};
    ///
    /// let common_shares = Code::from_bytes(b"ESVUFR").expect("valid code");
    /// let securities_lending = Code::from_bytes(b"LSCNXF").expect("valid code");
    ///
    /// assert!(Mask::US_CAT_REPORTABLE_EQUITIES.iter().any(|mask| *mask == common_shares));
    /// assert!(!Mask::US_CAT_REPORTABLE_EQUITIES.iter().any(|mask| *mask == securities_lending));
    /// ```
    pub const US_CAT_REPORTABLE_EQUITIES: &[Self] = &[
        Self(*b"ESXXXX"),
        Self(*b"EPXXXX"),
        Self(*b"ECXXXX"),
        Self(*b"EFXXXX"),
        Self(*b"EDXXXX"),
        Self(*b"ELXXXX"),
        Self(*b"EYXXXX"),
        Self(*b"EMXXXX"),
        Self(*b"CEXXXX"),
        Self(*b"CIXXXX"),
        Self(*b"CBXXXX"),
        Self(*b"CMXXXX"),
        Self(*b"DEXXXX"),
        Self(*b"RWXXXX"),
        Self(*b"RSXXXX"),
        Self(*b"RAXXXX"),
    ];

    /// Masks covering most CAT[^cat] reportable options.
    ///
    /// - Stock options (`OCXSXX` and `OPXSXX`)
    /// - Index options (`OCXIXX` and `OPXIXX`)
    /// - Rights options (`OCXDXX` and `OPXDXX`)
    ///
    /// [^cat]: The US Consolidated Audit Trail.
    pub const US_CAT_REPORTABLE_OPTIONS: &[Self] = &[
        Self(*b"OCXSXX"),
        Self(*b"OCXDXX"),
        Self(*b"OCXIXX"),
        Self(*b"OPXSXX"),
        Self(*b"OPXDXX"),
        Self(*b"OPXIXX"),
    ];

    /// Parse the given bytes into a mask.
    ///
    /// - Any byte may be `X`, which is a wildcard.
    /// - Each other byte must be valid at its position in some CFI code.
    /// - The bytes are not checked against each other. For example, `EBXXXX` is allowed even
    ///   though no equity group uses `B`.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the byte slice is not [`CFI_LENGTH`] bytes.
    /// - [`Error::InvalidCategory`] if the first byte is not a known category.
    /// - [`Error::InvalidGroup`] if the second byte is not a known group.
    /// - [`Error::InvalidAttribute`] if a later byte is not a known attribute at its position.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use iso10962_types::{Code, Error, Mask};
    ///
    /// let mask = Mask::from_bytes(b"ESXXXX").expect("valid mask");
    /// let common_shares = Code::from_bytes(b"ESVUFR").expect("valid code");
    ///
    /// assert_eq!(mask, common_shares);
    /// assert_eq!(Mask::from_bytes(b"ZSXXXX"), Err(Error::InvalidCategory('Z')));
    /// assert_eq!(Mask::from_bytes(b"XXXXXW"), Err(Error::InvalidAttribute(5, 'W')));
    /// ```
    #[inline]
    pub const fn from_bytes(src: &[u8]) -> Result<Self> {
        let Some(bytes) = src.first_chunk::<CFI_LENGTH>() else {
            return Err(Error::InvalidLength);
        };
        if src.len() != CFI_LENGTH {
            return Err(Error::InvalidLength);
        }

        let mut idx = 0;
        while idx < CFI_LENGTH {
            let value = bytes[idx];
            let valid = value == WILDCARD
                || match idx {
                    CATEGORY_IDX => Category::from_byte(value).is_ok(),
                    GROUP_IDX => Group::from_byte(value).is_ok(),
                    2 => Attr1::from_byte(value).is_ok(),
                    3 => Attr2::from_byte(value).is_ok(),
                    4 => Attr3::from_byte(value).is_ok(),
                    _ => Attr4::from_byte(value).is_ok(),
                };

            if !valid {
                return Err(match idx {
                    CATEGORY_IDX => Error::InvalidCategory(value as char),
                    GROUP_IDX => Error::InvalidGroup(value as char),
                    _ => Error::InvalidAttribute(idx, value as char),
                });
            }

            idx += 1;
        }

        Ok(Self(*bytes))
    }

    /// Get the bytes of this mask.
    #[inline]
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; CFI_LENGTH] {
        &self.0
    }

    /// Get the string representation of this mask.
    #[inline]
    #[must_use]
    #[expect(unsafe_code, reason = "A mask is a wrapper`round 6 ASCII-7 bytes.")]
    pub const fn as_str(&self) -> &str {
        // SAFETY: Masks can only be created from valid ASCII strings or via the builder which
        //         requires an ASCII character representation at each position.
        unsafe { str::from_utf8_unchecked(&self.0) }
    }

    /// Whether the given CFI code bytes match this mask, treating `X` bytes in the mask as
    /// wildcards.
    #[inline]
    #[must_use]
    pub const fn matches(&self, bytes: &[u8; CFI_LENGTH]) -> bool {
        let mut idx = 0;
        while idx < CFI_LENGTH {
            if self.0[idx] != WILDCARD && self.0[idx] != bytes[idx] {
                return false;
            }
            idx += 1;
        }

        true
    }
}

impl PartialEq<Code> for Mask {
    #[inline]
    fn eq(&self, other: &Code) -> bool {
        self.matches(other.as_bytes())
    }
}

impl PartialEq<Mask> for Code {
    #[inline]
    fn eq(&self, other: &Mask) -> bool {
        other.matches(self.as_bytes())
    }
}

/// A builder for a [`Mask`].
///
/// The mask starts as all wildcards (`XXXXXX`). Passing `None` to any setter writes a wildcard
/// to that position.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MaskBuilder {
    /// The mask being built.
    mask: Mask,
}

impl Default for MaskBuilder {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl MaskBuilder {
    /// Create a new builder with an all-wildcard mask.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self::from_mask(Mask::ANY)
    }

    /// Create a new builder from the given mask.
    #[inline]
    #[must_use]
    pub const fn from_mask(mask: Mask) -> Self {
        Self { mask }
    }

    /// Try to create a new mask builder from the given bytes.
    ///
    /// # Errors
    ///
    /// - The same errors as [`Mask::from_bytes`].
    #[inline]
    pub const fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match Mask::from_bytes(bytes) {
            Ok(mask) => Ok(Self::from_mask(mask)),
            Err(error) => Err(error),
        }
    }

    /// Set the category (first) byte, or a wildcard if `None`.
    #[inline]
    #[must_use]
    pub const fn category(mut self, category: Option<Category>) -> Self {
        self.mask.0[CATEGORY_IDX] = match category {
            Some(category) => category as u8,
            None => WILDCARD,
        };

        self
    }

    /// Set the group (second) byte, or a wildcard if `None`.
    #[inline]
    #[must_use]
    pub const fn group(mut self, group: Option<Group>) -> Self {
        self.mask.0[GROUP_IDX] = match group {
            Some(group) => group as u8,
            None => WILDCARD,
        };
        self
    }

    /// Set the attribute byte at position `N`, or a wildcard if `None`.
    ///
    /// The position is taken from the attribute's [`AttrPos`] implementation. Attributes that
    /// are valid in more than one position, such as [`NotApplicable`](crate::NotApplicable),
    /// need the position given explicitly (e.g. `attr::<3, _>(..)`).
    #[inline]
    #[must_use]
    pub fn attr<const N: usize, A: AttrPos<N>>(mut self, attr: Option<A>) -> Self {
        const { assert!(N > GROUP_IDX && N < CFI_LENGTH, "not an attribute position") };

        self.mask.0[N] = attr.map_or(WILDCARD, |attr| attr.as_code_byte());

        self
    }

    /// Get the mask built so far.
    #[inline]
    #[must_use]
    pub const fn build(self) -> Mask {
        self.mask
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{
        Form, NotApplicable,
        equities::{PaymentStatus, VotingRight},
        shared::Ownership,
    };

    #[test]
    fn new_is_all_wildcards() {
        assert_eq!(Mask::ANY.as_bytes(), b"XXXXXX");
        assert_eq!(MaskBuilder::new().build(), Mask::ANY);
        assert_eq!(MaskBuilder::default(), MaskBuilder::new());
    }

    #[test]
    fn builder_writes_positions() {
        let mask = MaskBuilder::new()
            .category(Some(Category::Equity))
            .group(Some(Group::S))
            .attr(Some(VotingRight::Voting))
            .attr(Some(Ownership::Restricted))
            .attr(Some(PaymentStatus::Partial))
            .attr(Some(Form::Bearer))
            .build();
        assert_eq!(mask.as_bytes(), b"ESVTPB");
    }

    #[test]
    fn builder_none_writes_wildcard() {
        let mask = MaskBuilder::new()
            .category(Some(Category::Equity))
            .group(Some(Group::S))
            .attr(Some(VotingRight::Voting))
            .attr(Some(Form::Bearer))
            .category(None)
            .group(None)
            .attr::<2, VotingRight>(None)
            .attr::<5, Form>(None)
            .build();
        assert_eq!(mask.as_bytes(), b"XXXXXX");
    }

    #[test]
    fn builder_explicit_position() {
        let mask = MaskBuilder::new()
            .category(Some(Category::Misc))
            .attr::<4, _>(Some(NotApplicable::Undefined))
            .build();
        assert_eq!(mask.as_bytes(), b"MXXXXX");
    }

    #[yare::parameterized(
        all_wildcard = {b"XXXXXX"},
        code = {b"ESVUFR"},
        group_only = {b"XSXXXX"},
        mismatched_group = {b"EBXXXX"},
        cat_option = {b"OCXSXX"},
        last_attr = {b"XXXXXY"},
    )]
    fn from_bytes_valid(bytes: &[u8; CFI_LENGTH]) {
        let mask = Mask::from_bytes(bytes).expect("valid mask");
        assert_eq!(mask.as_bytes(), bytes);
        assert_eq!(
            MaskBuilder::from_bytes(bytes).map(MaskBuilder::build),
            Ok(mask)
        );
    }

    #[test]
    fn from_bytes_predefined() {
        let predefined = Mask::US_CAT_REPORTABLE_EQUITIES
            .iter()
            .chain(Mask::US_CAT_REPORTABLE_OPTIONS)
            .chain([&Mask::ANY]);
        for mask in predefined {
            assert_eq!(Mask::from_bytes(mask.as_bytes()), Ok(*mask));
        }
    }

    #[yare::parameterized(
        empty = {b"", Error::InvalidLength},
        short = {b"ESXXX", Error::InvalidLength},
        long = {b"ESXXXXX", Error::InvalidLength},
        category = {b"ZXXXXX", Error::InvalidCategory('Z')},
        lowercase_category = {b"eXXXXX", Error::InvalidCategory('e')},
        group = {b"XZXXXX", Error::InvalidGroup('Z')},
        attr1 = {b"XXxXXX", Error::InvalidAttribute(2, 'x')},
        attr2 = {b"XXX\0XX", Error::InvalidAttribute(3, '\0')},
        attr3 = {b"XXXXWX", Error::InvalidAttribute(4, 'W')},
        attr4 = {b"XXXXXJ", Error::InvalidAttribute(5, 'J')},
        first_error = {b"ZZXXXX", Error::InvalidCategory('Z')},
    )]
    fn from_bytes_invalid(bytes: &[u8], expected: Error) {
        assert_eq!(Mask::from_bytes(bytes), Err(expected));
        assert_eq!(MaskBuilder::from_bytes(bytes), Err(expected));
    }

    #[yare::parameterized(
        all_wildcard = {b"XXXXXX", b"ESVUFR"},
        exact = {b"ESVUFR", b"ESVUFR"},
        group_only = {b"XSXXXX", b"ESVUFR"},
        group_only_other_category = {b"XSXXXX", b"LSCNXF"},
        any_voting = {b"ESXUFR", b"ESNUFR"},
        category_only = {b"TXXXXX", b"TIECNX"},
        not_applicable_wildcard = {b"KRXXXX", b"KRXXXX"},
    )]
    fn code_matches(mask: &[u8; CFI_LENGTH], code: &[u8; CFI_LENGTH]) {
        let mask = Mask(*mask);
        let code = Code::from_bytes(code).expect("valid code");
        assert_eq!(mask, code);
        assert_eq!(code, mask);
        assert_eq!(Mask::ANY, code);
    }

    #[yare::parameterized(
        equities = {Mask::US_CAT_REPORTABLE_EQUITIES, 16},
        options = {Mask::US_CAT_REPORTABLE_OPTIONS, 6},
    )]
    fn us_cat_reportable_are_unique(masks: &[Mask], len: usize) {
        assert_eq!(masks.len(), len);
        for (idx, mask) in masks.iter().enumerate() {
            assert!(!masks[idx + 1..].contains(mask), "duplicate mask {mask:?}");
        }
    }

    #[test]
    fn us_cat_reportable_equities_are_group_masks() {
        for mask in Mask::US_CAT_REPORTABLE_EQUITIES {
            let bytes = mask.as_bytes();
            assert_ne!(bytes[CATEGORY_IDX], WILDCARD);
            assert_ne!(bytes[GROUP_IDX], WILDCARD);
            assert_eq!(&bytes[GROUP_IDX + 1..], b"XXXX");
        }
    }

    #[test]
    fn us_cat_reportable_options_are_underlying_masks() {
        for mask in Mask::US_CAT_REPORTABLE_OPTIONS {
            let bytes = mask.as_bytes();
            assert_eq!(bytes[CATEGORY_IDX], Category::ListedOption as u8);
            assert!(matches!(bytes[GROUP_IDX], b'C' | b'P'));
            assert_eq!(bytes[2], WILDCARD);
            assert!(matches!(bytes[3], b'S' | b'D' | b'I'));
            assert_eq!(&bytes[4..], b"XX");
        }
    }

    #[test]
    fn us_cat_reportable_lists_are_disjoint() {
        for mask in Mask::US_CAT_REPORTABLE_OPTIONS {
            assert!(!Mask::US_CAT_REPORTABLE_EQUITIES.contains(mask));
        }
    }

    #[yare::parameterized(
        common = {b"ESVUFR"},
        strategy = {b"KRXXXX"},
        referential = {b"TIECNX"},
    )]
    fn us_cat_reportable_options_do_not_match(code: &[u8; CFI_LENGTH]) {
        let code = Code::from_bytes(code).expect("valid code");
        assert!(
            !Mask::US_CAT_REPORTABLE_OPTIONS
                .iter()
                .any(|mask| *mask == code)
        );
    }

    #[yare::parameterized(
        common = {b"ESVUFR", true},
        preferred = {b"EPVRFR", true},
        other_equity = {b"EMXXXR", true},
        securities_lending = {b"LSCNXF", false},
        referential = {b"TIECNX", false},
        combined = {b"MCSTXB", false},
    )]
    fn us_cat_reportable_equities_match(code: &[u8; CFI_LENGTH], expected: bool) {
        let code = Code::from_bytes(code).expect("valid code");
        assert_eq!(
            Mask::US_CAT_REPORTABLE_EQUITIES
                .iter()
                .any(|mask| *mask == code),
            expected
        );
    }

    #[yare::parameterized(
        wrong_category = {b"LXXXXX", b"ESVUFR"},
        wrong_group = {b"XPXXXX", b"ESVUFR"},
        wrong_attr = {b"ESXUFB", b"ESVUFR"},
        group_other_category = {b"XSXXXX", b"MCSTXB"},
    )]
    fn code_does_not_match(mask: &[u8; CFI_LENGTH], code: &[u8; CFI_LENGTH]) {
        let mask = Mask(*mask);
        let code = Code::from_bytes(code).expect("valid code");
        assert_ne!(mask, code);
        assert_ne!(code, mask);
    }
}
