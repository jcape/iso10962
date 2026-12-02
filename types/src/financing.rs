//! Financing category support.

use crate::{NotApplicable, macros};

macros::impl_category! {
    /// Financing.
    ///
    /// Financing is a collateralized loan agreement entered into between two parties where one
    /// party, the lender, lends (temporarily) the underlying asset which is secured with cash or
    /// other acceptable collateral (securities or other assets) provided by the borrower.
    /// Depending on the exact type of financing transaction, a simultaneous agreement to reverse
    /// the agreement may be entered into at the same time with an agreed-upon future date for the
    /// reverse transaction to take place.
    pub enum Financing {
        /// Loan-lease.
        ///
        /// One party lends a commodity to a counterparty, in return for a fixed price or a premium
        /// (aka lease rate). At the end of the contract, the lender expects to receive the
        /// commodity back, and their return is linked to fluctuations in the market price of the
        /// commodity, or the premium, respectively.
        LoanLease(LoanLease) = b'L', "L";

        /// Repurchase agreements.
        ///
        /// A simultaneous sale and repurchase agreement entered into by two parties where one
        /// party agrees to sell securities or cash to the other party in exchange for collateral.
        /// The repurchase terms are generally for the repurchase of the same or equivalent
        /// securities at a specified price on an agreed future date. During the term of the
        /// agreement, the ownership rights of the securities are transferred.
        Repurchase(Repurchase) = b'R', "R";

        /// Securities lending.
        ///
        /// An agreement entered into by two parties where one party (lender) agrees to lend cash
        /// or securities to the other party (borrower) in exchange for collateral plus a lending
        /// fee. The lender retains the rights (i.e. title, dividend/interest payments and
        /// corporate actions that may arise during the term of the loan) to the securities on loan
        /// to the borrower.
        SecuritiesLending(SecuritiesLending) = b'S', "S";
    }
}

macros::impl_group! {
    /// Loan-lease.
    ///
    /// One party lends a commodity to a counterparty, in return for a fixed price or a premium
    /// (aka lease rate). At the end of the contract, the lender expects to receive the commodity
    /// back, and their return is linked to fluctuations in the market price of the commodity, or
    /// the premium, respectively.
    pub struct LoanLease {
        /// Underlying assets.
        pub underlying: LoanLeaseUnderlying, 1;

        /// Not applicable/undefined.
        pub attr2: NotApplicable, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Delivery.
        pub delivery: LoanLeaseDelivery, 4;
    }
}

macros::impl_group! {
    /// Repurchase agreements.
    ///
    /// A simultaneous sale and repurchase agreement entered into by two parties where one party
    /// agrees to sell securities or cash to the other party in exchange for collateral. The
    /// repurchase terms are generally for the repurchase of the same or equivalent securities at a
    /// specified price on an agreed future date. During the term of the agreement, the ownership
    /// rights of the securities are transferred.
    pub struct Repurchase {
        /// Underlying assets.
        ///
        /// Underlying collateral used to secure the repurchase agreement.
        pub underlying: RepurchaseUnderlying, 1;

        /// Termination.
        ///
        /// Termination terms of the agreement.
        pub termination: RepurchaseTermination, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Delivery.
        ///
        /// Delivery method for the collateral at the outset of the agreement.
        pub delivery: RepurchaseDelivery, 4;
    }
}

macros::impl_group! {
    /// Securities lending.
    ///
    /// An agreement entered into by two parties where one party (lender) agrees to lend cash or
    /// securities to the other party (borrower) in exchange for collateral plus a lending fee. The
    /// lender retains the rights (i.e. title, dividend/interest payments and corporate actions
    /// that may arise during the term of the loan) to the securities on loan to the borrower.
    pub struct SecuritiesLending {
        /// Underlying assets.
        ///
        /// Collateral that may be used, or substituted, to secure the lending agreement.
        pub underlying: LendingUnderlying, 1;

        /// Termination.
        pub termination: LendingTermination, 2;

        /// Not applicable/undefined.
        pub attr3: NotApplicable, 3;

        /// Delivery.
        pub delivery: LendingDelivery, 4;
    }
}

macros::impl_attr! {
    /// Underlying assets for loan-leases.
    pub enum LoanLeaseUnderlying[2] {
        /// Agriculture.
        Agriculture = b'A', "A";

        /// Baskets.
        Basket = b'B', "B";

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

macros::impl_attr! {
    /// Delivery for loan-leases.
    pub enum LoanLeaseDelivery[5] {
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
    /// Underlying assets for repurchase agreements.
    ///
    /// Underlying collateral used to secure the repurchase agreement.
    pub enum RepurchaseUnderlying[2] {
        /// General collateral.
        ///
        /// The repurchase agreement is secured by a range of acceptable high-quality and liquid
        /// assets, or a general collateral basket of acceptable general collateral securities as
        /// prescribed by a repo trading system or the central counterparty (CCP); the securities
        /// may be substituted with other acceptable securities, as determined by the seller.
        General = b'G', "G";

        /// Specific security collateral.
        ///
        /// The repurchase agreement is secured by a specific agreed-upon security, which may not
        /// be substituted.
        Specific = b'S', "S";

        /// Cash collateral.
        Cash = b'C', "C";
    }
}

macros::impl_attr! {
    /// Termination for repurchase agreements.
    ///
    /// Termination terms of the agreement.
    pub enum RepurchaseTermination[3] {
        /// Flexible.
        ///
        /// The agreement has flexible term duration of up to 120 days.
        Flexible = b'F', "F";

        /// Overnight.
        ///
        /// The term of the agreement is one day.
        Overnight = b'N', "N";

        /// Open.
        ///
        /// The agreement has no fixed termination date.
        Open = b'O', "O";

        /// Term.
        ///
        /// The set number of days specified at the outset of the agreement.
        Term = b'T', "T";
    }
}

macros::impl_attr! {
    /// Delivery for repurchase agreements.
    ///
    /// Delivery method for the collateral at the outset of the agreement.
    pub enum RepurchaseDelivery[5] {
        /// Delivery versus payment.
        ///
        /// The borrower delivers the collateral to the lender against payment of funds within a
        /// securities settlement system.
        DeliveryVersusPayment = b'D', "D";

        /// Hold-in-custody.
        ///
        /// The borrower holds the collateral in a segregated customer account, in custody, for
        /// the lender.
        HoldInCustody = b'H', "H";

        /// Tri-party.
        ///
        /// The borrower delivers the collateral to the lender's account at the lender's clearing
        /// bank or custodian.
        TriParty = b'T', "T";
    }
}

macros::impl_attr! {
    /// Underlying assets for securities lending.
    ///
    /// Collateral that may be used, or substituted, to secure the lending agreement.
    pub enum LendingUnderlying[2] {
        /// Cash collateral.
        Cash = b'C', "C";

        /// Government bonds.
        GovernmentBonds = b'G', "G";

        /// Corporate bonds.
        CorporateBonds = b'P', "P";

        /// Convertible bonds.
        ConvertibleBonds = b'T', "T";

        /// Equity.
        Equity = b'E', "E";

        /// Letter of credit.
        LetterOfCredit = b'L', "L";

        /// Certificate of deposit.
        CertificateOfDeposit = b'D', "D";

        /// Warrants.
        Warrants = b'W', "W";

        /// Money market instruments.
        MoneyMarket = b'K', "K";

        /// Others (miscellaneous).
        Other = b'M', "M";
    }
}

macros::impl_attr! {
    /// Termination for securities lending.
    pub enum LendingTermination[3] {
        /// Overnight.
        Overnight = b'N', "N";

        /// Open.
        Open = b'O', "O";

        /// Term.
        Term = b'T', "T";
    }
}

macros::impl_attr! {
    /// Delivery for securities lending.
    pub enum LendingDelivery[5] {
        /// Delivery versus payment.
        DeliveryVersusPayment = b'D', "D";

        /// Free of payment.
        ///
        /// The borrower delivers the collateral with no corresponding payment of funds.
        FreeOfPayment = b'F', "F";

        /// Hold-in-custody.
        HoldInCustody = b'H', "H";

        /// Tri-party.
        TriParty = b'T', "T";
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Error;

    #[yare::parameterized(
        loan_lease = {b"LLAXXC", Financing::is_loan_lease},
        repurchase = {b"LRGFXD", Financing::is_repurchase},
        securities_lending = {b"LSCNXF", Financing::is_securities_lending},
    )]
    fn parse_group(src: &[u8; 6], func: fn(&Financing) -> bool) {
        let financing = Financing::from_bytes(src).expect("valid financing");
        assert!(func(&financing));
    }

    #[yare::parameterized(
        bad_group = {b"LZAXXC", Error::InvalidGroup('Z')},
        undefined_underlying = {b"LLXXXC", Error::InvalidAttribute(2, 'X')},
        bad_attr2 = {b"LLAAXC", Error::InvalidAttribute(3, 'A')},
        bad_attr3 = {b"LLAXAC", Error::InvalidAttribute(4, 'A')},
        undefined_delivery = {b"LLAXXX", Error::InvalidAttribute(5, 'X')},
        lending_only_underlying = {b"LRPFXD", Error::InvalidAttribute(2, 'P')},
        repo_only_termination = {b"LSCFXD", Error::InvalidAttribute(3, 'F')},
        undefined_termination = {b"LRGXXD", Error::InvalidAttribute(3, 'X')},
        lending_only_delivery = {b"LRGFXF", Error::InvalidAttribute(5, 'F')},
        loan_lease_only_delivery = {b"LSCNXP", Error::InvalidAttribute(5, 'P')},
    )]
    fn parse_error(src: &[u8; 6], expected: Error) {
        assert_eq!(Financing::from_bytes(src), Err(expected));
    }

    #[test]
    fn parse_fields() {
        let Ok(Financing::Repurchase(repo)) = Financing::from_bytes(b"LRSTXH") else {
            panic!("expected a repurchase agreement");
        };
        assert_eq!(repo.underlying(), RepurchaseUnderlying::Specific);
        assert_eq!(repo.termination(), RepurchaseTermination::Term);
        assert_eq!(repo.attr3(), NotApplicable::Undefined);
        assert_eq!(repo.delivery(), RepurchaseDelivery::HoldInCustody);
    }
}
