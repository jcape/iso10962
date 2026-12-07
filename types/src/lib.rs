//! ISO 10962 Types for Classification of Financial Instruments.

#![cfg_attr(doc, doc = include_str!("../README.md"))]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![no_std]

pub mod civ;
pub mod debt;
pub mod equities;
pub mod financing;
pub mod forwards;
pub mod futures;
pub mod misc;
pub mod options;
pub mod referential;
pub mod rights;
pub mod shared;
pub mod spot;
pub mod strategies;
pub mod swaps;

mod error;
mod macros;
mod mask;

use crate::{
    civ::Civ,
    debt::Debt,
    equities::Equity,
    financing::Financing,
    forwards::Forward,
    futures::Future,
    misc::Misc,
    options::{Listed, Unlisted},
    referential::Referential,
    rights::Right,
    spot::Spot,
    strategies::Strategy,
    swaps::Swap,
};
use core::mem;

pub use crate::{
    error::{Error, Result},
    mask::{Mask, MaskBuilder},
};

/// The length of a CFI code, in bytes.
pub const CFI_LENGTH: usize = 6;

/// The byte index of the category character.
const CATEGORY_IDX: usize = 0;

/// The byte index of the group character.
const GROUP_IDX: usize = 1;

/// A trait implemented by CFI code attributes used to parse a code.
pub trait Attr: Sized {
    /// Attempt to parse the given ASCII byte as this attribute.
    ///
    /// # Errors
    ///
    /// - A specific value if a given character position contains an invald value.
    fn from_code_byte(value: u8) -> Result<Self>;

    /// Get the ASCII byte used to represent this attribute in a CFI code.
    fn as_code_byte(&self) -> u8;
}

/// A trait implemented by CFI code attributes used to parse a code out of a byte slice.
pub trait AttrPos<const INDEX: usize>: Sized + Attr {
    /// Attempt to parse the given ASCII byte from the given 6-byte slice.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the length of the byte string is not [`CFI_LENGTH`].
    /// - A more specific error if a given character position contains an invalid value.
    #[inline]
    fn from_cfi_bytes(value: &[u8]) -> Result<Self> {
        if value.len() != CFI_LENGTH {
            return Err(Error::InvalidLength);
        }

        Self::from_code_byte(value[INDEX])
    }
}

/// A CFI group is a collection of attributes.
pub trait CfiGroup: Sized {
    /// The type of the first attribute.
    type Attr1: AttrPos<2>;

    /// The type of the second attribute.
    type Attr2: AttrPos<3>;

    /// The type of the third attribute.
    type Attr3: AttrPos<4>;

    /// The type of the fourth attribute.
    type Attr4: AttrPos<5>;

    /// Retrieve the first attribute.
    fn attribute1(&self) -> Self::Attr1;

    /// Retrieve the second attribute.
    fn attribute2(&self) -> Self::Attr2;

    /// Retrieve the third attribute.
    fn attribute3(&self) -> Self::Attr3;

    /// Retrieve the fourth attribute.
    fn attribute4(&self) -> Self::Attr4;

    /// Parse the given value into bytes.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the length of the byte string is not [`CFI_LENGTH`].
    /// - A more specific error if a given character position contains an invalid value.
    fn from_cfi_bytes(value: &[u8]) -> Result<Self>;
}

/// The category of a CFI code, the first character.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum Category {
    /// `E`: Equities.
    Equity = b'E',

    /// `D`: Debt instruments.
    Debt = b'D',

    /// `C`: Collective investment vehicles.
    Civ = b'C',

    /// `R`: Entitlement (rights).
    Right = b'R',

    /// `O`: Listed options.
    ListedOption = b'O',

    /// `F`: Futures.
    Future = b'F',

    /// `S`: Swaps.
    Swap = b'S',

    /// `H`: Non-listed and complex listed options.
    UnlistedOption = b'H',

    /// `I`: Spot.
    Spot = b'I',

    /// `J`: Forwards.
    Forward = b'J',

    /// `K`: Strategies.
    Strategy = b'K',

    /// `L`: Financing.
    Financing = b'L',

    /// `T`: Referential Instruments.
    Referential = b'T',

    /// `M`: Misc / Other Instruments.
    Misc = b'M',
}

/// The group of a CFI code, the second character.
///
/// This is the union of the group characters used by every category. A character's meaning
/// depends on the category, so each variant is named after its character and its documentation
/// lists what it means in each category that uses it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum Group {
    /// `A`:
    ///
    /// - Asset-backed securities ([`Category::Debt`]).
    /// - Allotment (bonus) rights ([`Category::Right`]).
    A = b'A',

    /// `B`:
    ///
    /// - Real estate investment trust (REITs) ([`Category::Civ`]).
    /// - Bonds ([`Category::Debt`]).
    /// - Baskets ([`Category::Referential`]).
    B = b'B',

    /// `C`:
    ///
    /// - Common/ordinary convertible shares ([`Category::Equity`]).
    /// - Convertible bonds ([`Category::Debt`]).
    /// - Call options ([`Category::ListedOption`]).
    /// - Commodities futures ([`Category::Future`]).
    /// - Credit ([`Category::Swap`]).
    /// - Credit ([`Category::UnlistedOption`]).
    /// - Credit ([`Category::Forward`]).
    /// - Credit ([`Category::Strategy`]).
    /// - Currencies ([`Category::Referential`]).
    /// - Combined instruments ([`Category::Misc`]).
    C = b'C',

    /// `D`:
    ///
    /// - Depositary receipts on equities ([`Category::Equity`]).
    /// - Depositary receipts on debt instruments ([`Category::Debt`]).
    /// - Depositary receipts on entitlements ([`Category::Right`]).
    /// - Stock dividends ([`Category::Referential`]).
    D = b'D',

    /// `E`:
    ///
    /// - Exchange traded funds (ETFs) ([`Category::Civ`]).
    /// - Structured instruments (without capital protection) ([`Category::Debt`]).
    /// - Equity ([`Category::Swap`]).
    /// - Equity ([`Category::UnlistedOption`]).
    /// - Equity ([`Category::Forward`]).
    /// - Equity ([`Category::Strategy`]).
    E = b'E',

    /// `F`:
    ///
    /// - Preferred/preference convertible shares ([`Category::Equity`]).
    /// - Funds of funds ([`Category::Civ`]).
    /// - Mini-future certificates, constant leverage certificates ([`Category::Right`]).
    /// - Financial futures ([`Category::Future`]).
    /// - Foreign exchange ([`Category::Swap`]).
    /// - Foreign exchange ([`Category::UnlistedOption`]).
    /// - Foreign exchange ([`Category::Spot`]).
    /// - Foreign exchange ([`Category::Forward`]).
    /// - Foreign exchange ([`Category::Strategy`]).
    F = b'F',

    /// `G`:
    ///
    /// - Mortgage-backed securities ([`Category::Debt`]).
    G = b'G',

    /// `H`:
    ///
    /// - Hedge funds ([`Category::Civ`]).
    H = b'H',

    /// `I`:
    ///
    /// - Standard (vanilla) investment funds/mutual funds ([`Category::Civ`]).
    /// - Indices ([`Category::Referential`]).
    I = b'I',

    /// `L`:
    ///
    /// - Limited partnership units ([`Category::Equity`]).
    /// - Loan-lease ([`Category::Financing`]).
    L = b'L',

    /// `M`:
    ///
    /// - Others (miscellaneous) ([`Category::Equity`]).
    /// - Others (miscellaneous) ([`Category::Civ`]).
    /// - Others (miscellaneous) ([`Category::Debt`]).
    /// - Others (miscellaneous) ([`Category::Right`]).
    /// - Others (miscellaneous) ([`Category::ListedOption`]).
    /// - Others (miscellaneous) ([`Category::Swap`]).
    /// - Others (miscellaneous) ([`Category::UnlistedOption`]).
    /// - Others (miscellaneous) ([`Category::Strategy`]).
    /// - Others (miscellaneous) ([`Category::Referential`]).
    /// - Other assets (miscellaneous) ([`Category::Misc`]).
    M = b'M',

    /// `N`:
    ///
    /// - Municipal bonds ([`Category::Debt`]).
    N = b'N',

    /// `P`:
    ///
    /// - Preferred/preference shares ([`Category::Equity`]).
    /// - Private equity funds ([`Category::Civ`]).
    /// - Purchase rights ([`Category::Right`]).
    /// - Put options ([`Category::ListedOption`]).
    P = b'P',

    /// `R`:
    ///
    /// - Rates ([`Category::Swap`]).
    /// - Rates ([`Category::UnlistedOption`]).
    /// - Rates ([`Category::Forward`]).
    /// - Rates ([`Category::Strategy`]).
    /// - Repurchase agreements ([`Category::Financing`]).
    /// - Interest rates ([`Category::Referential`]).
    R = b'R',

    /// `S`:
    ///
    /// - Common/ordinary shares ([`Category::Equity`]).
    /// - Pension funds ([`Category::Civ`]).
    /// - Structured instruments (capital protection) ([`Category::Debt`]).
    /// - Subscription rights ([`Category::Right`]).
    /// - Securities lending ([`Category::Financing`]).
    S = b'S',

    /// `T`:
    ///
    /// - Medium-term notes ([`Category::Debt`]).
    /// - Commodities ([`Category::Swap`]).
    /// - Commodities ([`Category::UnlistedOption`]).
    /// - Commodities ([`Category::Spot`]).
    /// - Commodities ([`Category::Forward`]).
    /// - Commodities ([`Category::Strategy`]).
    /// - Commodities ([`Category::Referential`]).
    T = b'T',

    /// `W`:
    ///
    /// - Bonds with warrants attached ([`Category::Debt`]).
    /// - Warrants ([`Category::Right`]).
    W = b'W',

    /// `Y`:
    ///
    /// - Structured instruments (participation) ([`Category::Equity`]).
    /// - Money market instruments ([`Category::Debt`]).
    /// - Mixed assets ([`Category::Strategy`]).
    Y = b'Y',
}

impl Category {
    /// Parse the given ASCII byte into a category.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidCategory`] if the byte is not a known category.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use iso10962_types::{Category, Error};
    ///
    /// assert_eq!(Category::from_byte(b'E'), Ok(Category::Equity));
    /// assert_eq!(Category::from_byte(b'Z'), Err(Error::InvalidCategory('Z')));
    /// ```
    #[inline]
    pub const fn from_byte(value: u8) -> Result<Self> {
        match value {
            b'E' => Ok(Self::Equity),
            b'D' => Ok(Self::Debt),
            b'C' => Ok(Self::Civ),
            b'R' => Ok(Self::Right),
            b'O' => Ok(Self::ListedOption),
            b'F' => Ok(Self::Future),
            b'S' => Ok(Self::Swap),
            b'H' => Ok(Self::UnlistedOption),
            b'I' => Ok(Self::Spot),
            b'J' => Ok(Self::Forward),
            b'K' => Ok(Self::Strategy),
            b'L' => Ok(Self::Financing),
            b'T' => Ok(Self::Referential),
            b'M' => Ok(Self::Misc),
            other => Err(Error::InvalidCategory(other as char)),
        }
    }
}

impl Group {
    /// Parse the given ASCII byte into a group.
    ///
    /// - This only checks that some category uses the byte as a group.
    /// - It does not check that the group is valid for a particular category.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidGroup`] if no category uses the byte as a group.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use iso10962_types::{Error, Group};
    ///
    /// assert_eq!(Group::from_byte(b'S'), Ok(Group::S));
    /// assert_eq!(Group::from_byte(b'Z'), Err(Error::InvalidGroup('Z')));
    /// ```
    #[inline]
    pub const fn from_byte(value: u8) -> Result<Self> {
        match value {
            b'A' => Ok(Self::A),
            b'B' => Ok(Self::B),
            b'C' => Ok(Self::C),
            b'D' => Ok(Self::D),
            b'E' => Ok(Self::E),
            b'F' => Ok(Self::F),
            b'G' => Ok(Self::G),
            b'H' => Ok(Self::H),
            b'I' => Ok(Self::I),
            b'L' => Ok(Self::L),
            b'M' => Ok(Self::M),
            b'N' => Ok(Self::N),
            b'P' => Ok(Self::P),
            b'R' => Ok(Self::R),
            b'S' => Ok(Self::S),
            b'T' => Ok(Self::T),
            b'W' => Ok(Self::W),
            b'Y' => Ok(Self::Y),
            other => Err(Error::InvalidGroup(other as char)),
        }
    }
}

macros::impl_attr_union! {
    /// The first attribute of a CFI code, the third character.
    ///
    /// - This is the union of the letters used at this position by every group.
    /// - A letter's meaning depends on the category and group.
    /// - `X` is left out, because it is a wildcard in a [`Mask`].
    pub enum Attr1[2] {
        A = b'A',
        B = b'B',
        C = b'C',
        D = b'D',
        E = b'E',
        F = b'F',
        G = b'G',
        H = b'H',
        I = b'I',
        J = b'J',
        K = b'K',
        L = b'L',
        M = b'M',
        N = b'N',
        O = b'O',
        P = b'P',
        Q = b'Q',
        R = b'R',
        S = b'S',
        T = b'T',
        U = b'U',
        V = b'V',
        W = b'W',
        Y = b'Y',
        Z = b'Z',
    }
}

macros::impl_attr_union! {
    /// The second attribute of a CFI code, the fourth character.
    ///
    /// - This is the union of the letters used at this position by every group.
    /// - A letter's meaning depends on the category and group.
    /// - `X` is left out, because it is a wildcard in a [`Mask`].
    pub enum Attr2[3] {
        A = b'A',
        B = b'B',
        C = b'C',
        D = b'D',
        E = b'E',
        F = b'F',
        G = b'G',
        H = b'H',
        I = b'I',
        J = b'J',
        K = b'K',
        L = b'L',
        M = b'M',
        N = b'N',
        O = b'O',
        P = b'P',
        Q = b'Q',
        R = b'R',
        S = b'S',
        T = b'T',
        U = b'U',
        V = b'V',
        W = b'W',
        Y = b'Y',
        Z = b'Z',
    }
}

macros::impl_attr_union! {
    /// The third attribute of a CFI code, the fifth character.
    ///
    /// - This is the union of the letters used at this position by every group.
    /// - A letter's meaning depends on the category and group.
    /// - `X` is left out, because it is a wildcard in a [`Mask`].
    pub enum Attr3[4] {
        A = b'A',
        B = b'B',
        C = b'C',
        D = b'D',
        E = b'E',
        F = b'F',
        G = b'G',
        H = b'H',
        I = b'I',
        J = b'J',
        K = b'K',
        L = b'L',
        M = b'M',
        N = b'N',
        O = b'O',
        P = b'P',
        Q = b'Q',
        R = b'R',
        S = b'S',
        T = b'T',
        U = b'U',
        V = b'V',
    }
}

macros::impl_attr_union! {
    /// The fourth attribute of a CFI code, the sixth character.
    ///
    /// - This is the union of the letters used at this position by every group.
    /// - A letter's meaning depends on the category and group.
    /// - `X` is left out, because it is a wildcard in a [`Mask`].
    pub enum Attr4[5] {
        A = b'A',
        B = b'B',
        C = b'C',
        D = b'D',
        E = b'E',
        F = b'F',
        G = b'G',
        H = b'H',
        I = b'I',
        L = b'L',
        M = b'M',
        N = b'N',
        P = b'P',
        Q = b'Q',
        R = b'R',
        S = b'S',
        T = b'T',
        U = b'U',
        Y = b'Y',
    }
}

/// A hierarchical enumeration of CFI Codes.
///
/// # Examples
///
/// ```rust
/// use iso10962_types::{CFI_LENGTH, Code};
/// use std::mem;
///
/// assert_eq!(CFI_LENGTH, mem::size_of::<Code>());
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum Code {
    /// `E`: Equities.
    ///
    /// Financial instruments representing an ownership interest in an entity or pool of assets.
    Equity(Equity) = Category::Equity as u8,

    /// `D`: Debt instruments.
    ///
    /// Financial instruments evidencing monies owed by the issuer to the holder on terms as
    /// specified.
    Debt(debt::Debt) = Category::Debt as u8,

    /// `C`: Collective investment vehicles.
    ///
    /// Securities representing a portion of assets pooled by investors run by a management company
    /// whose share capital remains separate from such assets and includes issues of shares or
    /// units in the form of, for example, a unit trust, mutual fund, OICVM, OPCVM, SICAV or SICAF.
    Civ(civ::Civ) = Category::Civ as u8,

    /// `R`: Entitlement (rights).
    ///
    /// Financial instruments providing the holder with the privilege to subscribe to or receive
    /// specific assets on terms specified.
    Right(rights::Right) = Category::Right as u8,

    /// `O`: Listed options.
    ///
    /// This Category classifies listed options, which are contracts that grant to the holder
    /// either the privilege to purchase or the privilege to sell the assets specified at a
    /// predetermined price or formula at or within a time in the future. Where a listed option
    /// cannot be classified within this Category, refer to non-listed and complex listed options.
    ListedOption(options::Listed) = Category::ListedOption as u8,

    /// `F`: Futures.
    ///
    /// Contracts, listed on an exchange or regulated market, which obligate the buyer to receive
    /// and the seller to deliver in the future the assets specified at an agreed price. This
    /// includes forwards on regulated markets.
    Future(futures::Future) = Category::Future as u8,

    /// `S`: Swaps.
    ///
    /// A swap is an agreement or contract where two counterparties agree to exchange periodic
    /// streams of cash flows with each other. Swaps can be executed with a variety of asset
    /// classes, as listed below.
    Swap(swaps::Swap) = Category::Swap as u8,

    /// `H`: Non-listed and complex listed options.
    ///
    /// This category includes OTC or unlisted options and also includes any listed option which is
    /// not captured by the listed options category. An option grants the holder either the
    /// privilege to purchase or the privilege to sell the assets specified at a predetermined
    /// price or formula at or within a time in the future.
    UnlistedOption(options::Unlisted) = Category::UnlistedOption as u8,

    /// `I`: Spot.
    ///
    /// Contracts conducted on the spot market which are bought and sold for cash with immediate
    /// delivery based on market convention for the asset.
    Spot(spot::Spot) = Category::Spot as u8,

    /// `J`: Forwards.
    ///
    /// Contracts, which are not exchange traded or listed, entered between two parties to buy or
    /// sell the underlying asset at a specified future date at the price specified at the outset
    /// of the contract.
    Forward(Forward) = Category::Forward as u8,

    /// `K`: Strategies.
    ///
    /// This subclause defines a classification of derivative strategies. Strategies are the
    /// simultaneous trading of two or more derivative instruments.
    Strategy(Strategy) = Category::Strategy as u8,

    /// `L`: Financing.
    ///
    /// Financing is a collateralized loan agreement entered into between two parties where one
    /// party, the lender, lends (temporarily) the underlying asset which is secured with cash or
    /// other acceptable collateral (securities or other assets) provided by the borrower.
    /// Depending on the exact type of financing transaction, a simultaneous agreement to reverse
    /// the agreement may be entered into at the same time with an agreed-upon future date for the
    /// reverse transaction to take place.
    Financing(Financing) = Category::Financing as u8,

    /// `T`: Referential Instruments.
    ///
    /// Indicators that are used as a reference for other financial instruments.
    Referential(Referential) = Category::Referential as u8,

    /// `M`: Misc / Other Instruments.
    ///
    /// Financial instruments that do not fit the above categories as defined.
    Misc(Misc) = Category::Misc as u8,
}

impl Code {
    /// Parse the given byte slice into a code.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the bytes given are not [`CFI_LENGTH`].
    ///
    /// # Examples
    ///
    /// Parse forward contracts:
    ///
    /// ```rust
    /// use iso10962_types::Code;
    ///
    /// let equity_forward = Code::from_bytes(b"JESXCP").expect("valid code");
    /// let forex_forward = Code::from_bytes(b"JFRXRC").expect("valid code");
    ///
    /// assert!(matches!(equity_forward, Code::Forward(_)));
    /// assert!(matches!(forex_forward, Code::Forward(_)));
    /// ```
    #[inline]
    pub const fn from_bytes(src: &[u8]) -> Result<Self> {
        if src.len() != CFI_LENGTH {
            return Err(Error::InvalidLength);
        }

        match src[CATEGORY_IDX] {
            b'E' => match Equity::from_bytes(src) {
                Ok(value) => Ok(Self::Equity(value)),
                Err(error) => Err(error),
            },
            b'D' => match Debt::from_bytes(src) {
                Ok(value) => Ok(Self::Debt(value)),
                Err(error) => Err(error),
            },
            b'C' => match Civ::from_bytes(src) {
                Ok(value) => Ok(Self::Civ(value)),
                Err(error) => Err(error),
            },
            b'R' => match Right::from_bytes(src) {
                Ok(value) => Ok(Self::Right(value)),
                Err(error) => Err(error),
            },
            b'O' => match Listed::from_bytes(src) {
                Ok(value) => Ok(Self::ListedOption(value)),
                Err(error) => Err(error),
            },
            b'F' => match Future::from_bytes(src) {
                Ok(value) => Ok(Self::Future(value)),
                Err(error) => Err(error),
            },
            b'S' => match Swap::from_bytes(src) {
                Ok(value) => Ok(Self::Swap(value)),
                Err(error) => Err(error),
            },
            b'H' => match Unlisted::from_bytes(src) {
                Ok(value) => Ok(Self::UnlistedOption(value)),
                Err(error) => Err(error),
            },
            b'I' => match Spot::from_bytes(src) {
                Ok(value) => Ok(Self::Spot(value)),
                Err(error) => Err(error),
            },
            b'J' => match Forward::from_bytes(src) {
                Ok(value) => Ok(Self::Forward(value)),
                Err(error) => Err(error),
            },
            b'K' => match Strategy::from_bytes(src) {
                Ok(value) => Ok(Self::Strategy(value)),
                Err(error) => Err(error),
            },
            b'L' => match Financing::from_bytes(src) {
                Ok(value) => Ok(Self::Financing(value)),
                Err(error) => Err(error),
            },
            b'T' => match Referential::from_bytes(src) {
                Ok(value) => Ok(Self::Referential(value)),
                Err(error) => Err(error),
            },
            b'M' => match Misc::from_bytes(src) {
                Ok(value) => Ok(Self::Misc(value)),
                Err(error) => Err(error),
            },
            other => Err(Error::InvalidCategory(other as char)),
        }
    }

    /// Parse the given string slice into a code.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the bytes given are not [`CFI_LENGTH`].
    /// - Other errors if one of the characters given is not one of the supported character
    ///   sequences in this standard.
    ///
    /// # Examples
    ///
    /// Parse derivative strategies:
    ///
    /// ```rust
    /// use iso10962_types::Code;
    ///
    /// let rate_strategy = Code::from_str_slice("KRXXXX").expect("valid code");
    /// let mixed_strategy = Code::from_str_slice("KYXXXX").expect("valid code");
    ///
    /// assert!(matches!(rate_strategy, Code::Strategy(_)));
    /// assert!(matches!(mixed_strategy, Code::Strategy(_)));
    /// ```
    ///
    /// Parse financing agreements:
    ///
    /// ```rust
    /// use iso10962_types::Code;
    ///
    /// let loan_lease = Code::from_str_slice("LLAXXC").expect("valid code");
    /// let securities_lending = Code::from_str_slice("LSGTXT").expect("valid code");
    ///
    /// assert!(matches!(loan_lease, Code::Financing(_)));
    /// assert!(matches!(securities_lending, Code::Financing(_)));
    /// ```
    ///
    /// Parse referential instruments:
    ///
    /// ```rust
    /// use iso10962_types::Code;
    ///
    /// let currency = Code::from_str_slice("TCNXXX").expect("valid code");
    /// let index = Code::from_str_slice("TIECNX").expect("valid code");
    ///
    /// assert!(matches!(currency, Code::Referential(_)));
    /// assert!(matches!(index, Code::Referential(_)));
    /// ```
    ///
    /// Parse miscellaneous instruments:
    ///
    /// ```rust
    /// use iso10962_types::Code;
    ///
    /// let combined = Code::from_str_slice("MCSTXB").expect("valid code");
    /// let other = Code::from_str_slice("MMNXXX").expect("valid code");
    ///
    /// assert!(matches!(combined, Code::Misc(_)));
    /// assert!(matches!(other, Code::Misc(_)));
    /// ```
    #[inline]
    pub const fn from_str_slice(src: &str) -> Result<Self> {
        Self::from_bytes(src.as_bytes())
    }

    /// Get the category of this code.
    #[inline]
    #[must_use]
    pub const fn category(&self) -> Category {
        match self {
            Self::Equity(_) => Category::Equity,
            Self::Debt(_) => Category::Debt,
            Self::Civ(_) => Category::Civ,
            Self::Right(_) => Category::Right,
            Self::ListedOption(_) => Category::ListedOption,
            Self::Future(_) => Category::Future,
            Self::Swap(_) => Category::Swap,
            Self::UnlistedOption(_) => Category::UnlistedOption,
            Self::Spot(_) => Category::Spot,
            Self::Forward(_) => Category::Forward,
            Self::Strategy(_) => Category::Strategy,
            Self::Financing(_) => Category::Financing,
            Self::Referential(_) => Category::Referential,
            Self::Misc(_) => Category::Misc,
        }
    }

    /// Get the ASCII bytes of this code.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Alignment, size, and contents are guaranteed to be 6 bytes of US ASCII in all cases."
    )]
    pub const fn as_bytes(&self) -> &[u8; CFI_LENGTH] {
        // SAFETY: An invariant of all types in this enum hierarchy is that alignment, size, and
        //         contents are guaranted 6 bytes of US ASCII in all cases.
        unsafe { mem::transmute::<&Code, &[u8; CFI_LENGTH]>(self) }
    }

    /// Retrieve the string representation of this code.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "The in-memory representation of a Code is 6 ASCII-7 characters."
    )]
    pub const fn as_str(&self) -> &str {
        // SAFETY: The in-memory representation of a Code is 6 ASCII-7 characters.
        unsafe { str::from_utf8_unchecked(self.as_bytes()) }
    }

    /// Transform this enum into it's underlying ASCII bytes.
    #[inline]
    #[must_use]
    #[expect(
        unsafe_code,
        reason = "Alignment, size, and contents are guaranteed to be 6 bytes of US ASCII in all cases."
    )]
    pub const fn into_bytes(self) -> [u8; CFI_LENGTH] {
        // SAFETY: An invariant of all types in this enum hierarchy is that alignment, size, and
        //         contents are guaranted 6 bytes of US ASCII in all cases.
        unsafe { mem::transmute::<Code, [u8; CFI_LENGTH]>(self) }
    }

    /// Safely write the 6-byte ASCII representation of this code into the given byte array.
    #[inline]
    #[expect(clippy::missing_panics_doc, reason = "Panic is not actually possible")]
    pub const fn write_byte_array(&self, dst: &mut [u8; CFI_LENGTH]) {
        assert!(
            self.write_bytes(dst).is_ok(),
            "Somehow the slice of [u8; 6] triggered an error?"
        );
    }

    /// Write the bytes for this code into the given slice.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] when the destination buffer is not at least six bytes.
    #[inline]
    pub const fn write_bytes(&self, dst: &mut [u8]) -> Result<()> {
        if dst.len() < CFI_LENGTH {
            return Err(Error::InvalidLength);
        }

        dst[CATEGORY_IDX] = self.category() as u8;

        match self {
            Self::Equity(value) => value.write_bytes(dst),
            Self::Debt(value) => value.write_bytes(dst),
            Self::Civ(value) => value.write_bytes(dst),
            Self::Right(value) => value.write_bytes(dst),
            Self::ListedOption(value) => value.write_bytes(dst),
            Self::Future(value) => value.write_bytes(dst),
            Self::Swap(value) => value.write_bytes(dst),
            Self::UnlistedOption(value) => value.write_bytes(dst),
            Self::Spot(value) => value.write_bytes(dst),
            Self::Forward(value) => value.write_bytes(dst),
            Self::Strategy(value) => value.write_bytes(dst),
            Self::Financing(value) => value.write_bytes(dst),
            Self::Referential(value) => value.write_bytes(dst),
            Self::Misc(value) => value.write_bytes(dst),
        }
    }
}

macros::impl_attr! {
    /// Form (negotiability, transmission).
    pub enum Form[5] {
        /// Bearer (the owner is not registered in the books of the issuer or of the
        /// registrar).
        Bearer = b'B', "B";

        /// Registered (securities are recorded in the name of the owner on the books of the
        /// issuer or the issuer's registrar and can only be transferred to another owner when
        /// endorsed by the registered owner).
        Registered = b'R', "R";

        /// Bearer/registered (securities are issued in both bearer and registered form but
        /// with the same identification number).
        BearerRegistered = b'N', "N";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Not applicable/undefined.
    pub enum NotApplicable[2, 3, 4, 5] {
        /// Not applicable/undefined.
        Undefined = b'X', "X";
    }
}

macros::impl_attr! {
    /// Standardized/non-standardized.
    ///
    /// Indicates whether the terms of the contract are standardized or not.
    pub enum Standardized[4, 5] {
        /// Standardized (the underlying instruments, exercise price, expiration date and contract
        /// size of the options are standardized; these options are traded on special option
        /// exchanges).
        Standardized = b'S', "S";

        /// Non-standardized (options traded on option exchanges which have non-standard delivery
        /// or expiry terms).
        NonStandardized = b'N', "N";
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[yare::parameterized(
        bearer = {Form::Bearer, Form::is_bearer},
        registered = {Form::Registered, Form::is_registered},
        bearer_registered = {Form::BearerRegistered, Form::is_bearer_registered},
        other = {Form::Other, Form::is_other},
    )]
    fn form_is(form: Form, func: fn(&Form) -> bool) {
        assert!(func(&form));
    }

    #[yare::parameterized(
        bearer = {Form::Bearer, b'B'},
        registered = {Form::Registered, b'R'},
        bearer_registered = {Form::BearerRegistered, b'N'},
        other = {Form::Other, b'M'},
    )]
    fn form_as_code_byte(form: Form, expected: u8) {
        assert_eq!(form.as_code_byte(), expected);
        assert_eq!(Form::from_byte(expected), Ok(form));
    }

    #[yare::parameterized(
        equity = {Category::Equity, b'E'},
        debt = {Category::Debt, b'D'},
        civ = {Category::Civ, b'C'},
        right = {Category::Right, b'R'},
        listed_option = {Category::ListedOption, b'O'},
        future = {Category::Future, b'F'},
        swap = {Category::Swap, b'S'},
        unlisted_option = {Category::UnlistedOption, b'H'},
        spot = {Category::Spot, b'I'},
        forward = {Category::Forward, b'J'},
        strategy = {Category::Strategy, b'K'},
        financing = {Category::Financing, b'L'},
        referential = {Category::Referential, b'T'},
        misc = {Category::Misc, b'M'},
    )]
    fn category_byte(category: Category, expected: u8) {
        assert_eq!(category as u8, expected);
        assert_eq!(Category::from_byte(expected), Ok(category));
    }

    #[yare::parameterized(
        a = {Group::A, b'A'},
        b = {Group::B, b'B'},
        c = {Group::C, b'C'},
        d = {Group::D, b'D'},
        e = {Group::E, b'E'},
        f = {Group::F, b'F'},
        g = {Group::G, b'G'},
        h = {Group::H, b'H'},
        i = {Group::I, b'I'},
        l = {Group::L, b'L'},
        m = {Group::M, b'M'},
        n = {Group::N, b'N'},
        p = {Group::P, b'P'},
        r = {Group::R, b'R'},
        s = {Group::S, b'S'},
        t = {Group::T, b'T'},
        w = {Group::W, b'W'},
        y = {Group::Y, b'Y'},
    )]
    fn group_byte(group: Group, expected: u8) {
        assert_eq!(group as u8, expected);
        assert_eq!(Group::from_byte(expected), Ok(group));
    }

    #[test]
    fn attr_union_bytes() {
        let attr1 = b"ABCDEFGHIJKLMNOPQRSTUVWYZ";
        let attr2 = b"ABCDEFGHIJKLMNOPQRSTUVWYZ";
        let attr3 = b"ABCDEFGHIJKLMNOPQRSTUV";
        let attr4 = b"ABCDEFGHILMNPQRSTUY";

        for value in 0..=u8::MAX {
            let check = |letters: &[u8], idx: usize, parsed: Result<u8>| {
                if letters.contains(&value) {
                    assert_eq!(parsed, Ok(value));
                } else {
                    assert_eq!(parsed, Err(Error::InvalidAttribute(idx, value as char)));
                }
            };

            check(attr1, 2, Attr1::from_byte(value).map(|attr| attr as u8));
            check(attr2, 3, Attr2::from_byte(value).map(|attr| attr as u8));
            check(attr3, 4, Attr3::from_byte(value).map(|attr| attr as u8));
            check(attr4, 5, Attr4::from_byte(value).map(|attr| attr as u8));
        }
    }

    #[yare::parameterized(
        x = {b'X'},
        z = {b'Z'},
        lowercase = {b'e'},
        nul = {0},
    )]
    fn category_from_byte_invalid(value: u8) {
        assert_eq!(
            Category::from_byte(value),
            Err(Error::InvalidCategory(value as char))
        );
    }

    #[yare::parameterized(
        x = {b'X'},
        z = {b'Z'},
        lowercase = {b'a'},
        nul = {0},
    )]
    fn group_from_byte_invalid(value: u8) {
        assert_eq!(
            Group::from_byte(value),
            Err(Error::InvalidGroup(value as char))
        );
    }

    #[test]
    fn not_applicable_as_code_byte() {
        let value = NotApplicable::Undefined;
        assert_eq!(value.as_code_byte(), b'X');
    }

    #[yare::parameterized(
        common = {b"ESVUFR"},
        bond = {b"DBFTFR"},
        etf = {b"CEOGEU"},
        warrant = {b"RWSTCE"},
        listed_option = {b"OCASPS"},
        future = {b"FFICSX"},
        swap = {b"SRCCSD"},
        unlisted_option = {b"HRAAVC"},
        spot = {b"IFXXXP"},
        forward = {b"JESXCP"},
        strategy = {b"KRXXXX"},
        financing = {b"LRSTXH"},
        referential = {b"TIECNX"},
        misc = {b"MCAUXR"},
    )]
    fn code_into_bytes_round_trip(src: &[u8; CFI_LENGTH]) {
        let code = Code::from_bytes(src).expect("valid code");
        assert_eq!(&code.into_bytes(), src);
        assert_eq!(code.category() as u8, src[0]);
    }
}
