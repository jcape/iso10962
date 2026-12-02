//! Forwards category support.

use crate::{NotApplicable, macros};

macros::impl_category! {
    /// Forwards.
    ///
    /// Contracts, which are not exchange traded or listed, entered between two parties to buy or
    /// sell the underlying asset at a specified future date at the price specified at the outset
    /// of the contract.
    pub enum Forward {
        /// Equity.
        ///
        /// Forward contracts to buy or sell the underlying equity stock, equity index or basket of
        /// equity stock.
        Equity(Equity) = b'E', "E";

        /// Foreign exchange.
        ///
        /// Forward contracts to buy or sell the foreign currency.
        Forex(Forex) = b'F', "F";

        /// Credit.
        ///
        /// Forward contracts to buy or sell the credit product.
        Credit(Credit) = b'C', "C";

        /// Rates.
        ///
        /// Forward contracts to buy or sell the financial rates product.
        Rate(Rate) = b'R', "R";

        /// Commodities.
        ///
        /// Forward contracts to buy or sell the commodity asset.
        Commodity(Commodity) = b'T', "T";
    }
}

macros::impl_group! {
    /// Equity.
    ///
    /// Forward contracts to buy or sell the underlying equity stock, equity index or basket of
    /// equity stock.
    pub struct Equity {
        /// Underlying assets.
        ///
        /// Indicates the type of underlying equity product that the forward contract buyer will
        /// buy, and that the seller will sell, at the specified future date and price.
        pub underlying: EquityUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Return or payout trigger.
        ///
        /// Method used to determine contract value if different from standard forward price of
        /// underlying instrument.
        pub payout: Payout, 3;

        /// Delivery.
        pub delivery: Delivery, 4;
    }
}

macros::impl_group! {
    /// Foreign exchange.
    ///
    /// Forward contracts to buy or sell the foreign currency.
    pub struct Forex {
        /// Underlying assets.
        pub underlying: ForexUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Return or payout trigger.
        pub payout: ForexPayout, 3;

        /// Delivery.
        pub delivery: Delivery, 4;
    }
}

macros::impl_group! {
    /// Credit.
    ///
    /// Forward contracts to buy or sell the credit product.
    pub struct Credit {
        /// Underlying assets.
        pub underlying: CreditUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Return or payout trigger.
        ///
        /// Method used to determine contract value if different from standard forward price of
        /// underlying instrument.
        pub payout: Payout, 3;

        /// Delivery.
        pub delivery: Delivery, 4;
    }
}

macros::impl_group! {
    /// Rates.
    ///
    /// Forward contracts to buy or sell the financial rates product.
    pub struct Rate {
        /// Underlying assets.
        pub underlying: RateUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Return or payout trigger.
        ///
        /// Method used to determine contract value if different from standard forward price of
        /// underlying instrument.
        pub payout: Payout, 3;

        /// Delivery.
        pub delivery: Delivery, 4;
    }
}

macros::impl_group! {
    /// Commodities.
    ///
    /// Forward contracts to buy or sell the commodity asset.
    pub struct Commodity {
        /// Underlying assets.
        pub underlying: CommodityUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Return or payout trigger.
        ///
        /// Method used to determine contract value if different from standard forward price of
        /// underlying instrument.
        pub payout: Payout, 3;

        /// Delivery.
        pub delivery: Delivery, 4;
    }
}

macros::impl_attr! {
    /// Underlying asset for equity forwards.
    ///
    /// Forward contracts to buy or sell the underlying equity stock, equity index or basket of
    /// equity stock.
    pub enum EquityUnderlying[2] {
        /// Single stock (single equity stock).
        SingleStock = b'S', "S";

        /// Index.
        Index = b'I', "I";

        /// Basket (a defined basket of instruments).
        Basket = b'B', "B";

        /// Options.
        Option = b'O', "O";

        /// Futures.
        Future = b'F', "F";
    }
}

macros::impl_attr! {
    /// Return or payout trigger.
    ///
    /// Method used to determine contract value if different from standard forward price of
    /// underlying instrument.
    pub enum Payout[4] {
        /// CFD.
        Cfd = b'C', "C";

        /// Spread-bet.
        ///
        /// The payout is determined by the movement in the reference price of the underlying
        /// instrument to its price at expiry (or the price when the holder wishes to close out)
        /// multiplied by an agreed amount per point movement.
        SpreadBet = b'S', "S";

        /// Forward price of underlying instrument.
        ///
        /// The agreed-upon price for the time of delivery.
        ForwardPrice = b'F', "F";
    }
}

macros::impl_attr! {
    /// Delivery.
    pub enum Delivery[5] {
        /// Cash.
        ///
        /// The contract will settle as cash on the performance of the contract at maturity.
        Cash = b'C', "C";

        /// Physical.
        ///
        /// The contract will settle with the delivery of shares on the performance of the contract
        /// at maturity.
        Physical = b'P', "P";
    }
}

macros::impl_attr! {
    /// Underlying assets for foreign exchange forwards.
    pub enum ForexUnderlying[2] {
        /// Spot – single currency pair.
        SpotPair = b'T', "T";

        /// Spot – currency index.
        SpotIndex = b'U', "U";

        /// Spot – custom basket of currencies.
        SpotBasket = b'V', "V";

        /// Forward – single currency pair.
        ForwardPair = b'R', "R";

        /// Forward – currency index.
        ForwardIndex = b'S', "S";

        /// Forward – custom basket of currencies.
        ForwardBasket = b'W', "W";

        /// Options – single currency pair.
        OptionPair = b'O', "O";

        /// Options – currency index.
        OptionIndex = b'J', "J";

        /// Options – custom basket of currencies.
        OptionBasket = b'K', "K";

        /// Futures – single currency pair.
        FuturePair = b'F', "F";

        /// Futures – currency index.
        FutureIndex = b'L', "L";

        /// Futures – custom basket of currencies.
        FutureBasket = b'N', "N";
    }
}

macros::impl_attr! {
    /// Return or payout trigger for foreign exchange forwards.
    pub enum ForexPayout[4] {
        /// CFD.
        Cfd = b'C', "C";

        /// Spread-bet.
        SpreadBet = b'S', "S";

        /// Forward price of underlying instrument.
        ForwardPrice = b'F', "F";

        /// Rolling spot.
        ///
        /// An indefinitely renewed position in which no currency is actually delivered until a
        /// party closes out its position.
        RollingSpot = b'R', "R";
    }
}

macros::impl_attr! {
    /// Underlying assets for credit forwards.
    pub enum CreditUnderlying[2] {
        /// Single name.
        SingleName = b'A', "A";

        /// Index.
        Index = b'I', "I";

        /// Basket.
        Basket = b'B', "B";

        /// CDS on a single name.
        CdsSingleName = b'C', "C";

        /// CDS on an index.
        CdsIndex = b'D', "D";

        /// CDS on a basket.
        ///
        /// Where the underlying risk is multiple reference entities or multiple reference
        /// obligations.
        CdsBasket = b'G', "G";

        /// Options.
        Option = b'O', "O";
    }
}

macros::impl_attr! {
    /// Underlying assets for rates forwards.
    pub enum RateUnderlying[2] {
        /// Interest rate index.
        InterestRateIndex = b'I', "I";

        /// Options.
        Option = b'O', "O";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Underlying assets for commodities forwards.
    pub enum CommodityUnderlying[2] {
        /// Agriculture.
        Agriculture = b'A', "A";

        /// Basket – single-commodity.
        ///
        /// A custom basket containing constituents from one of the underlying assets identified
        /// for this attribute.
        BasketSingle = b'B', "B";

        /// Basket – multi-commodity.
        ///
        /// A custom basket containing constituents from two or more of the underlying assets
        /// identified for this attribute.
        BasketMulti = b'C', "C";

        /// Freight.
        Freight = b'G', "G";

        /// Index – single-commodity.
        ///
        /// An option where the underlying reference entity is a commodity index.
        IndexSingle = b'I', "I";

        /// Index – multi-commodity.
        ///
        /// An index containing constituents from two or more of the underlying assets identified
        /// for this attribute.
        IndexMulti = b'H', "H";

        /// Energy.
        Energy = b'J', "J";

        /// Metals.
        Metals = b'K', "K";

        /// Environmental.
        Environmental = b'N', "N";

        /// Polypropylene products.
        Polypropylene = b'P', "P";

        /// Fertilizer.
        Fertilizer = b'S', "S";

        /// Paper.
        Paper = b'T', "T";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Error;

    #[yare::parameterized(
        equity = {b"JESXCP", Forward::is_equity},
        forex = {b"JFRXRC", Forward::is_forex},
        credit = {b"JCGXSC", Forward::is_credit},
        rate = {b"JRIXFP", Forward::is_rate},
        commodity = {b"JTHXCC", Forward::is_commodity},
    )]
    fn parse_group(src: &[u8; 6], func: fn(&Forward) -> bool) {
        let forward = Forward::from_bytes(src).expect("valid forward");
        assert!(func(&forward));
    }

    #[yare::parameterized(
        bad_group = {b"JZSXCP", Error::InvalidGroup('Z')},
        bad_underlying = {b"JEZXCP", Error::InvalidAttribute(2, 'Z')},
        undefined_underlying = {b"JEXXCP", Error::InvalidAttribute(2, 'X')},
        undefined_payout = {b"JESXXP", Error::InvalidAttribute(4, 'X')},
        undefined_delivery = {b"JESXCX", Error::InvalidAttribute(5, 'X')},
        bad_attr2 = {b"JESACP", Error::InvalidAttribute(3, 'A')},
        forex_only_payout = {b"JESXRP", Error::InvalidAttribute(4, 'R')},
        bad_delivery = {b"JESXCZ", Error::InvalidAttribute(5, 'Z')},
    )]
    fn parse_error(src: &[u8; 6], expected: Error) {
        assert_eq!(Forward::from_bytes(src), Err(expected));
    }

    #[test]
    fn parse_fields() {
        let Ok(Forward::Forex(forex)) = Forward::from_bytes(b"JFWXRP") else {
            panic!("expected a forex forward");
        };
        assert_eq!(forex.underlying(), ForexUnderlying::ForwardBasket);
        assert_eq!(forex.attr2(), NotApplicable::Undefined);
        assert_eq!(forex.payout(), ForexPayout::RollingSpot);
        assert_eq!(forex.delivery(), Delivery::Physical);
    }
}
