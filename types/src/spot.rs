//! Entitlement category support.

use crate::{NotApplicable, macros};

macros::impl_category! {
    /// Spot.
    ///
    /// Contracts conducted on the spot market which are bought and sold for cash with immediate
    /// delivery based on market convention for the asset.
    pub enum Spot {
        /// Spot contracts to deliver the agreed foreign currency at settlement.
        Forex(Forex) = b'E', "E";
        /// Spot contracts to physically deliver the commodity asset at settlement.
        Commodity(Commodity) = b'T', "T";
    }
}

macros::impl_group! {
    /// Foreign exchange.
    ///
    /// Spot contracts to deliver the agreed foreign currency at settlement.
    pub struct Forex {
        /// Not applicable/undefined.
        pub attr1: NotApplicable, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: Delivery, 4;
    }
}

macros::impl_group! {
    /// Commodities.
    ///
    /// Spot contracts to physically deliver the commodity asset at settlement.
    pub struct Commodity {
        /// Underlying assets.
        ///
        /// Indicates the type of underlying assets that the spot contract buyer receives, and that
        /// the seller delivers.
        pub underlying: Underlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_attr! {
    /// Foreign exchange spot delivery.
    pub enum Delivery[5] {
        /// Physical.
        Physical = b'P', "P";
    }
}

macros::impl_attr! {
    /// Underlying spot commodities.
    pub enum Underlying[2] {
        /// Agriculture.
        Agriculture = b'A', "A";

        /// Energy.
        Energy = b'J', "J";

        /// Metals.
        Metals = b'K', "K";

        /// Environmental (e.g. carbon credits and similar products).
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
