//! Others (miscellaneous) category support.

use crate::{Form, NotApplicable, macros, shared::Ownership};

macros::impl_category! {
    /// Others (miscellaneous).
    ///
    /// Financial instruments that do not fit the above categories as defined.
    pub enum Misc {
        /// Combined instruments.
        ///
        /// Packages of different financial instruments issued and/or traded as one single unit
        /// (also referred to as staple security). They can be separated during their life cycle
        /// and be traded individually. In that case, CFI codes classifying each of the financial
        /// instruments involved individually shall be assigned.
        Combined(Combined) = b'C', "C";

        /// Other assets (miscellaneous).
        ///
        /// The following are other assets that do not fit the Groupings as defined.
        Other(Other) = b'M', "M";
    }
}

macros::impl_group! {
    /// Combined instruments.
    ///
    /// Packages of different financial instruments issued and/or traded as one single unit (also
    /// referred to as staple security). They can be separated during their life cycle and be
    /// traded individually. In that case, CFI codes classifying each of the financial instruments
    /// involved individually shall be assigned.
    pub struct Combined {
        /// Components.
        pub components: Components, 1;

        /// Ownership/transfer/sales restrictions.
        ///
        /// The ownership or transfer of the security is subject to special conditions including
        /// country-specific restrictions.
        pub ownership: Ownership, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Form (negotiability, transmission).
        pub form: Form, 4;
    }
}

macros::impl_group! {
    /// Other assets (miscellaneous).
    ///
    /// The following are other assets that do not fit the Groupings as defined.
    pub struct Other {
        /// Further grouping.
        pub grouping: Grouping, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_attr! {
    /// Components of a combined instrument.
    pub enum Components[2] {
        /// Combination of shares (with different characteristics).
        Shares = b'S', "S";

        /// Combination of bonds (with different characteristics).
        Bonds = b'B', "B";

        /// Share and bond.
        ShareAndBond = b'H', "H";

        /// Share and warrant.
        ShareAndWarrant = b'A', "A";

        /// Warrant and warrant (or multiple).
        Warrants = b'W', "W";

        /// Fund unit and other components.
        FundUnit = b'U', "U";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Further grouping of other assets.
    pub enum Grouping[2] {
        /// Real estate deeds.
        ///
        /// Represent ownership of property.
        RealEstateDeed = b'R', "R";

        /// Insurance policies.
        InsurancePolicy = b'I', "I";

        /// Escrow receipts.
        ///
        /// Bank guarantee that an option writer has the underlying security on deposit and that
        /// the underlying security is readily available for delivery if the option is exercised.
        EscrowReceipt = b'E', "E";

        /// Trade finance instruments.
        ///
        /// Assets based on the securitization of the movement of goods and services.
        TradeFinance = b'T', "T";

        /// Carbon credit.
        ///
        /// Certificate or permit representing the right to emit carbon dioxide.
        CarbonCredit = b'N', "N";

        /// Precious metal receipts.
        PreciousMetalReceipt = b'P', "P";

        /// Other OTC derivative products.
        OtcDerivative = b'S', "S";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Error;

    #[yare::parameterized(
        combined = {b"MCSTXB", Misc::is_combined},
        other = {b"MMRXXX", Misc::is_other},
    )]
    fn parse_group(src: &[u8; 6], func: fn(&Misc) -> bool) {
        let misc = Misc::from_bytes(src).expect("valid misc instrument");
        assert!(func(&misc));
    }

    #[yare::parameterized(
        bad_group = {b"MZSTXB", Error::InvalidGroup('Z')},
        undefined_components = {b"MCXTXB", Error::InvalidAttribute(2, 'X')},
        bad_components = {b"MCZTXB", Error::InvalidAttribute(2, 'Z')},
        undefined_ownership = {b"MCSXXB", Error::InvalidAttribute(3, 'X')},
        bad_attr3 = {b"MCSTAB", Error::InvalidAttribute(4, 'A')},
        undefined_form = {b"MCSTXX", Error::InvalidAttribute(5, 'X')},
        undefined_grouping = {b"MMXXXX", Error::InvalidAttribute(2, 'X')},
        combined_only_grouping = {b"MMHXXX", Error::InvalidAttribute(2, 'H')},
        bad_attr2 = {b"MMRTXX", Error::InvalidAttribute(3, 'T')},
        bad_attr4 = {b"MMRXXB", Error::InvalidAttribute(5, 'B')},
    )]
    fn parse_error(src: &[u8; 6], expected: Error) {
        assert_eq!(Misc::from_bytes(src), Err(expected));
    }

    #[test]
    fn parse_fields() {
        let Ok(Misc::Combined(combined)) = Misc::from_bytes(b"MCAUXR") else {
            panic!("expected a combined instrument");
        };
        assert_eq!(combined.components(), Components::ShareAndWarrant);
        assert_eq!(combined.ownership(), Ownership::Free);
        assert_eq!(combined.attr3(), NotApplicable::Undefined);
        assert_eq!(combined.form(), Form::Registered);
    }
}
