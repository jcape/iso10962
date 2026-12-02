//! Referential instruments category support.

use crate::{NotApplicable, macros};

macros::impl_category! {
    /// Referential instruments.
    ///
    /// Indicators that are used as a reference for other financial instruments.
    pub enum Referential {
        /// Currencies.
        ///
        /// An accepted form of money, including coins and paper notes, which is generally issued
        /// by a government and circulated within an economy.
        Currency(Currency) = b'C', "C";

        /// Commodities.
        ///
        /// A basic good used in commerce that is interchangeable with other commodities of the
        /// same type. Commodities are most often used as inputs in the production of other goods
        /// or services.
        Commodity(Commodity) = b'T', "T";

        /// Interest rates.
        ///
        /// Rate at which interest is paid by a borrower for the use of money that they borrow
        /// from a lender.
        InterestRate(InterestRate) = b'R', "R";

        /// Indices.
        ///
        /// An index provides a representation of the value of its constituents. Indices often
        /// serve as barometers for a given market or industry and benchmarks against which
        /// financial or economic performance is measured.
        Index(Index) = b'I', "I";

        /// Baskets.
        ///
        /// Group of securities that have been put together for a specific investment purpose.
        Basket(Basket) = b'B', "B";

        /// Stock dividends.
        ///
        /// Relate to the dividend payments of a specific underlying equity stock.
        StockDividend(StockDividend) = b'D', "D";

        /// Others (miscellaneous).
        ///
        /// Referential instruments that do not fit into any of the other Groups of referential
        /// instruments.
        Other(Other) = b'M', "M";
    }
}

macros::impl_group! {
    /// Currencies.
    ///
    /// An accepted form of money, including coins and paper notes, which is generally issued by a
    /// government and circulated within an economy.
    pub struct Currency {
        /// Type.
        pub kind: CurrencyType, 1;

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
    /// A basic good used in commerce that is interchangeable with other commodities of the same
    /// type. Commodities are most often used as inputs in the production of other goods or
    /// services.
    pub struct Commodity {
        /// Type of commodity.
        pub kind: CommodityType, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Interest rates.
    ///
    /// Rate at which interest is paid by a borrower for the use of money that they borrow from a
    /// lender.
    pub struct InterestRate {
        /// Type of interest rates.
        pub kind: InterestRateType, 1;

        /// Frequency of calculation.
        pub frequency: CalculationFrequency, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Indices.
    ///
    /// An index provides a representation of the value of its constituents. Indices often serve
    /// as barometers for a given market or industry and benchmarks against which financial or
    /// economic performance is measured.
    pub struct Index {
        /// Asset classes.
        pub asset_class: IndexAssetClass, 1;

        /// Weighting types.
        ///
        /// Type of weighting of the financial instruments in the index.
        pub weighting: Weighting, 2;

        /// Index return types.
        pub return_type: ReturnType, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Baskets.
    ///
    /// Group of securities that have been put together for a specific investment purpose.
    pub struct Basket {
        /// Composition.
        pub composition: BasketComposition, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Not applicable/undefined.
        pub attr4: NotApplicable, 4;
    }
}

macros::impl_group! {
    /// Stock dividends.
    ///
    /// Relate to the dividend payments of a specific underlying equity stock.
    pub struct StockDividend {
        /// Type of equity.
        pub equity: EquityType, 1;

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
    /// Referential instruments that do not fit into any of the other Groups of referential
    /// instruments.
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

macros::impl_attr! {
    /// Type of currency.
    pub enum CurrencyType[2] {
        /// National currency.
        ///
        /// The currency or legal tender issued by a nation's central bank or monetary authority;
        /// the national currency of a nation is usually the predominant currency used for most
        /// financial transactions in that country according to ISO 4217.
        National = b'N', "N";

        /// Legacy currency.
        ///
        /// National currency that ceased to be a legal tender.
        Legacy = b'L', "L";

        /// Bullion coins.
        ///
        /// Coins struck from precious metals and kept as a store of value or an investment,
        /// rather than used in day-to-day commerce.
        BullionCoins = b'C', "C";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Type of commodity.
    pub enum CommodityType[2] {
        /// Extraction resources (metals, precious metals, coal, oil, gas).
        Extraction = b'E', "E";

        /// Agriculture (commodities which include forestry, fishing, livestock, grain, dairy,
        /// corn, cocoa, soybeans, sugar, coffee).
        Agriculture = b'A', "A";

        /// Industrial products (construction, manufacturing).
        Industrial = b'I', "I";

        /// Services (transportation, communication, trade).
        Services = b'S', "S";

        /// Environmental (includes carbon-related, emission reduction, weather).
        Environmental = b'N', "N";

        /// Polypropylene products (includes plastics).
        Polypropylene = b'P', "P";

        /// Generated resources (includes electricity, renewable energy, or any power/energy
        /// delivered through a utility network or provider).
        Generated = b'H', "H";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Type of interest rates.
    pub enum InterestRateType[2] {
        /// Nominal.
        ///
        /// An interest rate before taking inflation into account.
        Nominal = b'N', "N";

        /// Variable.
        ///
        /// An interest rate that fluctuates over time.
        Variable = b'V', "V";

        /// Fixed.
        ///
        /// An interest rate that remains fixed for the entire term.
        Fixed = b'F', "F";

        /// Real.
        ///
        /// An interest rate that has been adjusted to remove the effects of inflation.
        Real = b'R', "R";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Frequency of calculation.
    pub enum CalculationFrequency[3] {
        /// Daily.
        Daily = b'D', "D";

        /// Weekly.
        Weekly = b'W', "W";

        /// Monthly.
        Monthly = b'N', "N";

        /// Quarterly.
        Quarterly = b'Q', "Q";

        /// Semi-annually.
        SemiAnnually = b'S', "S";

        /// Annually.
        Annually = b'A', "A";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Asset classes of an index.
    pub enum IndexAssetClass[2] {
        /// Equities.
        Equities = b'E', "E";

        /// Debt instruments.
        Debt = b'D', "D";

        /// CIVs.
        Civ = b'F', "F";

        /// Real estate.
        RealEstate = b'R', "R";

        /// Commodities.
        Commodities = b'T', "T";

        /// Currencies.
        Currencies = b'C', "C";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Weighting types.
    ///
    /// Type of weighting of the financial instruments in the index.
    pub enum Weighting[3] {
        /// Price weighted.
        ///
        /// Market index where each constituent makes up a fraction of the index that is
        /// proportional to its price; for a stock market index, this implies that stocks are
        /// included in proportions based on their quoted prices.
        Price = b'P', "P";

        /// Capitalization weighted.
        ///
        /// Index whose components are weighted according to the total market value of their
        /// outstanding shares.
        Capitalization = b'C', "C";

        /// Equal weighted.
        ///
        /// An equal-weighted index uses a type of weighting that gives the same weight or
        /// importance to each stock in a portfolio or index fund.
        Equal = b'E', "E";

        /// Modified market capitalization weighted.
        ///
        /// A modified market cap weighted index is a hybrid between equal weighting and
        /// capitalization weighting; it is similar to a general market cap with one main
        /// difference: the largest stocks are capped to a percentage of the weight of the total
        /// stock index and the excess weight will be redistributed equally among the stocks under
        /// that cap.
        ModifiedCapitalization = b'F', "F";

        /// Other weighting (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Index return types.
    pub enum ReturnType[4] {
        /// Price return.
        ///
        /// The price return is the rate of return on an investment portfolio, where the return
        /// measure takes into account only the capital appreciation of the portfolio, while the
        /// income generated by the assets in the portfolio, in the form of interest and dividends,
        /// is ignored.
        Price = b'P', "P";

        /// Net total return.
        ///
        /// A net total return is the rate of return on an investment portfolio, where the return
        /// measure takes into account all net cash distributions made to the components of an
        /// index. Net cash distributions are cash distributions after any withholding tax.
        NetTotal = b'N', "N";

        /// Gross total return.
        ///
        /// A gross total return is the rate of return on an investment portfolio, where the return
        /// measure takes into account all gross cash distributions made to the components of an
        /// index.
        GrossTotal = b'G', "G";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Composition of a basket.
    pub enum BasketComposition[2] {
        /// Equities.
        Equities = b'E', "E";

        /// Debt instruments.
        Debt = b'D', "D";

        /// CIVs.
        Civ = b'F', "F";

        /// Indices.
        Indices = b'I', "I";

        /// Commodities.
        Commodities = b'T', "T";

        /// Currencies.
        Currencies = b'C', "C";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Type of equity for stock dividends.
    pub enum EquityType[2] {
        /// Common/ordinary shares.
        Common = b'S', "S";

        /// Preferred/preference shares.
        Preferred = b'P', "P";

        /// Common/ordinary convertible shares.
        CommonConvertible = b'C', "C";

        /// Preferred/preference convertible shares.
        PreferredConvertible = b'F', "F";

        /// Limited partnership units.
        LimitedPartnership = b'L', "L";

        /// CIVs.
        Civ = b'K', "K";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Error;

    #[yare::parameterized(
        currency = {b"TCNXXX", Referential::is_currency},
        commodity = {b"TTHXXX", Referential::is_commodity},
        interest_rate = {b"TRVDXX", Referential::is_interest_rate},
        index = {b"TIECNX", Referential::is_index},
        basket = {b"TBIXXX", Referential::is_basket},
        stock_dividend = {b"TDSXXX", Referential::is_stock_dividend},
        other = {b"TMXXXX", Referential::is_other},
    )]
    fn parse_group(src: &[u8; 6], func: fn(&Referential) -> bool) {
        let referential = Referential::from_bytes(src).expect("valid referential instrument");
        assert!(func(&referential));
    }

    #[yare::parameterized(
        bad_group = {b"TZXXXX", Error::InvalidGroup('Z')},
        undefined_currency = {b"TCXXXX", Error::InvalidAttribute(2, 'X')},
        bad_attr2 = {b"TCNAXX", Error::InvalidAttribute(3, 'A')},
        undefined_frequency = {b"TRVXXX", Error::InvalidAttribute(3, 'X')},
        bad_frequency = {b"TRVZXX", Error::InvalidAttribute(3, 'Z')},
        undefined_return = {b"TIECXX", Error::InvalidAttribute(4, 'X')},
        bad_attr4 = {b"TIECNA", Error::InvalidAttribute(5, 'A')},
        basket_only_composition = {b"TIICNX", Error::InvalidAttribute(2, 'I')},
        index_only_class = {b"TBRXXX", Error::InvalidAttribute(2, 'R')},
        bad_other = {b"TMAXXX", Error::InvalidAttribute(2, 'A')},
    )]
    fn parse_error(src: &[u8; 6], expected: Error) {
        assert_eq!(Referential::from_bytes(src), Err(expected));
    }

    #[test]
    fn parse_fields() {
        let Ok(Referential::Index(index)) = Referential::from_bytes(b"TIDFGX") else {
            panic!("expected an index");
        };
        assert_eq!(index.asset_class(), IndexAssetClass::Debt);
        assert_eq!(index.weighting(), Weighting::ModifiedCapitalization);
        assert_eq!(index.return_type(), ReturnType::GrossTotal);
        assert_eq!(index.attr4(), NotApplicable::Undefined);
    }
}
