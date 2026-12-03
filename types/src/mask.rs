//! CFI code masks, used to match codes with wildcards.

use crate::{AttrPos, CATEGORY_IDX, CFI_LENGTH, Category, Code, GROUP_IDX};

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
///
/// Match any fully-paid, registered, freely-transferable common share, regardless of its
/// voting rights (`ESXUFR`):
///
/// ```rust
/// use iso10962_types::{
///     Category, Code, Form, Group, MaskBuilder,
///     equities::{PaymentStatus, VotingRight},
///     shared::Ownership,
/// };
///
/// let mask = MaskBuilder::new()
///     .category(Some(Category::Equity))
///     .group(Some(Group::S))
///     .attr::<2, VotingRight>(None)
///     .attr(Some(Ownership::Free))
///     .attr(Some(PaymentStatus::Fully))
///     .attr(Some(Form::Registered))
///     .build();
///
/// assert_eq!(mask.as_bytes(), b"ESXUFR");
/// assert_eq!(mask, Code::from_bytes(b"ESVUFR").expect("valid code"));
/// assert_eq!(mask, Code::from_bytes(b"ESNUFR").expect("valid code"));
/// assert_ne!(mask, Code::from_bytes(b"ESVUFB").expect("valid code"));
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Mask([u8; CFI_LENGTH]);

impl Mask {
    /// Get the bytes of this mask.
    #[inline]
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; CFI_LENGTH] {
        &self.0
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
        self.matches(&other.to_bytes())
    }
}

impl PartialEq<Mask> for Code {
    #[inline]
    fn eq(&self, other: &Mask) -> bool {
        other.matches(&self.to_bytes())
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
        Self {
            mask: Mask([WILDCARD; CFI_LENGTH]),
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
    pub const fn group(mut self, group: Option<crate::Group>) -> Self {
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
        Form, Group, NotApplicable,
        equities::{PaymentStatus, VotingRight},
        shared::Ownership,
    };

    #[test]
    fn new_is_all_wildcards() {
        assert_eq!(MaskBuilder::new().build().as_bytes(), b"XXXXXX");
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
