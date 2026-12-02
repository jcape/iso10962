//! Attributes shared between categories.

use crate::{NotApplicable, macros};

macros::impl_attr! {
    /// Ownership/transfer/sales restrictions.
    ///
    /// The ownership or transfer of the security is subject to special conditions including
    /// country-specific restrictions.
    pub enum Ownership[3] {
        /// Restrictions.
        Restricted = b'T', "T";

        /// Free (unrestricted).
        Free = b'U', "U";
    }
}

macros::impl_group! {
    /// Others (miscellaneous).
    ///
    /// A group for instruments that do not fit into any of the other groups of their category,
    /// and which has no applicable attributes.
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
    use crate::{options::Listed, referential::Referential, rights::Right, strategies::Strategy};

    #[test]
    fn other_is_shared() {
        let Ok(Referential::Other(referential)) = Referential::from_bytes(b"TMXXXX") else {
            panic!("expected a referential other");
        };
        let Ok(Right::Other(right)) = Right::from_bytes(b"RMXXXX") else {
            panic!("expected a rights other");
        };
        let Ok(Strategy::Other(strategy)) = Strategy::from_bytes(b"KMXXXX") else {
            panic!("expected a strategies other");
        };
        let Ok(Listed::Other(listed)) = Listed::from_bytes(b"OMXXXX") else {
            panic!("expected a listed options other");
        };
        let expected = Other {
            attr1: NotApplicable::Undefined,
            attr2: NotApplicable::Undefined,
            attr3: NotApplicable::Undefined,
            attr4: NotApplicable::Undefined,
        };
        assert_eq!(referential, expected);
        assert_eq!(right, expected);
        assert_eq!(strategy, expected);
        assert_eq!(listed, expected);
    }
}
