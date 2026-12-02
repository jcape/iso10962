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
    /// Delivery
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
    /// Underlying forex assets.
    pub enum ForexUnderlying[2] {
        /// Spot – Single Currency Pair.
        PairSpot = b'T', "T";
    }
}
