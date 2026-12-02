//! Strategies category support.

use crate::{NotApplicable, macros};

macros::impl_category! {
    /// Strategies.
    ///
    /// This subclause defines a classification of derivative strategies. Strategies are the
    /// simultaneous trading of two or more derivative instruments.
    pub enum Strategy {
        /// Rates.
        ///
        /// Interest rate derivative strategies are the simultaneous trading of two or
        /// more rate contracts in which two counterparties agree to exchange interest
        /// rate cash flows on defined dates during an agreed period, based on a
        /// specified notional amount, from a fixed rate to a floating rate, floating to
        /// fixed, or floating to floating.
        Rate(Rate) = b'R', "R";

        /// Commodities.
        ///
        /// Commodity derivative strategies are the simultaneous trading of two or more
        /// commodity contracts where the value of the contract is derived from an
        /// underlying commodity or commodity index. Commodity derivatives can be
        /// physically or cash settled. Primary underliers include metals, agricultural
        /// goods and energy.
        Commodity(Commodity) = b'T', "T";

        /// Equity.
        ///
        /// Equity derivative strategies are the simultaneous trading of two or more
        /// equity contracts where payments are linked to the change in value of an
        /// underlying equity (e.g. shares, basket of equities or index). The equity
        /// return payer pays to the equity return receiver any increase in the value of
        /// the underlying plus any dividends received. The equity return receiver pays
        /// the equity return payer any decrease in the value of the underlying plus
        /// funding cost.
        Equity(Equity) = b'E', "E";

        /// Credit.
        ///
        /// Credit derivative strategies are the simultaneous trading of two or more
        /// credit default contracts in which one party (protection seller) agrees to
        /// provide payment to the other party (protection buyer) should a credit event
        /// occur against the underlying, which could be a specified debt (the reference
        /// obligation), a specific debt issuer (reference entity), a basket of
        /// reference entities and/or reference obligations, or a credit index
        /// (reference index).
        Credit(Credit) = b'C', "C";

        /// Foreign exchange.
        ///
        /// Foreign exchange derivative strategies are the simultaneous trading of two
        /// or more foreign exchange agreements between two parties to exchange a given
        /// amount of one currency for another currency for spot delivery or for forward
        /// delivery at an agreed rate after a specified period of time.
        Forex(Forex) = b'F', "F";

        /// Mixed assets.
        ///
        /// Mixed asset derivative strategies are the simultaneous trading of two or
        /// more contracts of different asset types between two parties.
        Mixed(Mixed) = b'Y', "Y";

        /// Others (miscellaneous).
        ///
        /// Strategies that do not fit into any of the Groups described in strategies.
        Other(Other) = b'M', "M";
    }
}

macros::impl_group! {
    /// Rates.
    ///
    /// Interest rate derivative strategies are the simultaneous trading of two or more rate
    /// contracts in which two counterparties agree to exchange interest rate cash flows on
    /// defined dates during an agreed period, based on a specified notional amount, from a
    /// fixed rate to a floating rate, floating to fixed, or floating to floating.
    pub struct Rate {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Commodities.
    ///
    /// Commodity derivative strategies are the simultaneous trading of two or more
    /// commodity contracts where the value of the contract is derived from an underlying
    /// commodity or commodity index. Commodity derivatives can be physically or cash
    /// settled. Primary underliers include metals, agricultural goods and energy.
    pub struct Commodity {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Equity.
    ///
    /// Equity derivative strategies are the simultaneous trading of two or more equity
    /// contracts where payments are linked to the change in value of an underlying equity
    /// (e.g. shares, basket of equities or index). The equity return payer pays to the
    /// equity return receiver any increase in the value of the underlying plus any
    /// dividends received. The equity return receiver pays the equity return payer any
    /// decrease in the value of the underlying plus funding cost.
    pub struct Equity {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Credit.
    ///
    /// Credit derivative strategies are the simultaneous trading of two or more credit
    /// default contracts in which one party (protection seller) agrees to provide payment
    /// to the other party (protection buyer) should a credit event occur against the
    /// underlying, which could be a specified debt (the reference obligation), a specific
    /// debt issuer (reference entity), a basket of reference entities and/or reference
    /// obligations, or a credit index (reference index).
    pub struct Credit {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Foreign exchange.
    ///
    /// Foreign exchange derivative strategies are the simultaneous trading of two or more
    /// foreign exchange agreements between two parties to exchange a given amount of one
    /// currency for another currency for spot delivery or for forward delivery at an agreed
    /// rate after a specified period of time.
    pub struct Forex {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Mixed assets.
    ///
    /// Mixed asset derivative strategies are the simultaneous trading of two or more
    /// contracts of different asset types between two parties.
    pub struct Mixed {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Others (miscellaneous).
    ///
    /// Strategies that do not fit into any of the Groups described in strategies.
    pub struct Other {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Error;

    #[yare::parameterized(
        rate = {b"KRXXXX", Strategy::is_rate},
        commodity = {b"KTXXXX", Strategy::is_commodity},
        equity = {b"KEXXXX", Strategy::is_equity},
        credit = {b"KCXXXX", Strategy::is_credit},
        forex = {b"KFXXXX", Strategy::is_forex},
        mixed = {b"KYXXXX", Strategy::is_mixed},
        other = {b"KMXXXX", Strategy::is_other},
    )]
    fn parse_group(src: &[u8; crate::CFI_LENGTH], func: fn(&Strategy) -> bool) {
        let strategy = Strategy::from_bytes(src).expect("valid strategy");
        assert!(func(&strategy));
    }

    #[yare::parameterized(
        short = {b"KRXXX", Error::InvalidLength},
        bad_group = {b"KZXXXX", Error::InvalidGroup('Z')},
        bad_attr1 = {b"KRAXXX", Error::InvalidAttribute(2, 'A')},
        bad_attr2 = {b"KTXAXX", Error::InvalidAttribute(3, 'A')},
        bad_attr3 = {b"KEXXAX", Error::InvalidAttribute(4, 'A')},
        bad_attr4 = {b"KMXXXA", Error::InvalidAttribute(5, 'A')},
    )]
    fn parse_error(src: &[u8], expected: Error) {
        assert_eq!(Strategy::from_bytes(src), Err(expected));
    }

    #[test]
    fn parse_fields() {
        let Ok(Strategy::Mixed(mixed)) = Strategy::from_bytes(b"KYXXXX") else {
            panic!("expected mixed assets strategy");
        };
        assert!(mixed.attr1().is_undefined());
        assert!(mixed.attr2().is_undefined());
        assert!(mixed.attr3().is_undefined());
        assert!(mixed.attr4().is_undefined());
    }
}
