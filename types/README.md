# ISO 10962 Types for Classification of Financial Instruments

[![Crates.io][crate-image]][crate-link]<!--
-->[![Docs.rs][docs-image]][docs-link]<!--
-->![MSRV 1.87.0][msrv-image]

This crate provides `no-std`, `no-alloc` compatible data structures for use when handling ISO 10962 Classifications of Financial Instruments. CFI codes themselves are 6 consecutive ASCII characters in a row. In this crate, they are built as a series of nested Rust enumerations.

For example, the code for a standard equity (e.g. `AAPL`) would use a code `ESVUFR` to identify the characteristics of the stock:

<!-- markdownlint-disable MD033 -->
<pre>╔════════════════════╗
║ <span style="background-color: #4b0; color: #130;"> E </span><span style="background-color: #4ab0f0; color: #012;"> S </span><span style="color: #aaa; background: #444;"> V  U  F  R </span> ║
╚══╤══╤══╤══╤══╤══╤══╝
   │  │  │  │  │  └──<span style="color: #aaa; background: #444;"> Attribute 4 (form): Registered </span>
   │  │  │  │  └─────<span style="color: #aaa; background: #444;"> Attribute 3 (payment status): Fully paid  </span>
   │  │  │  └────────<span style="color: #aaa; background: #444;"> Attribute 2 (ownership/transfer restrictions): Free  </span>
   │  │  └───────────<span style="color: #aaa; background: #444;"> Attribute 1 (voting right): Voting  </span>
   │  └──────────────<span style="background-color: #4ab0f0; color: #012;"> Group: Common/ordinary shares </span>
   └─────────────────<span style="background-color: #4b0; color: #130;"> Category: Equities </span>
</pre>

This means the full <tt><span style="background-color: #4b0; color: #130;">&nbsp;E&nbsp;</span><span style="background-color: #4ab0f0; color: #012;">&nbsp;S&nbsp;</span><span style="color: #aaa; background: #444;">&nbsp;V&nbsp;&nbsp;U&nbsp;&nbsp;F&nbsp;&nbsp;R&nbsp;</span></tt> string can be safely parsed into type-safe Rust, can be passed around, making "CFI codes are valid" into an invariant:
<!-- markdownlint-enable MD033 -->

```rust
use core::mem;
use iso10962_types::{
    Code, Form,
    equities::{Equity, Common, VotingRight, PaymentStatus},
    shared::Ownership
};

let aapl_code = Code::Equity(
    Equity::Common(
        Common {
            voting_right: VotingRight::Voting,
            ownership: Ownership::Free,
            payment_status: PaymentStatus::Fully,
            form: Form::Registered,
        }
    )
);

assert_eq!(6, mem::size_of::<Code>());
assert_eq!(1, mem::align_of::<Code>());

let expected = "ESVUFR";
let actual = aapl_code.as_str();

assert_eq!(expected, actual);
```

The primary type used to represent this data is the top-level [`Code`] enum, which provides a nested enumeration with a compact representation of the code (i.e. the in-memory size and alignment of a `Code` enum is 6 bytes, and the bytes map to the ASCII characters):

<!-- markdownlint-disable MD033 -->
| Char | Pos | Rust Type |
| - | - | - |
| <span style="background-color: #4b0; color: #130;"><tt>&nbsp;E&nbsp;</tt></span> | Category | [`Code::Equity`](crate::Code::Equity) |
| <span style="background-color: #4ab0f0; color: #012;"><tt>&nbsp;S&nbsp;</tt></span> | Group | [`Equity::Common`](crate::equities::Equity::Common) |
| <span style="color: #aaa; background: #444;"><tt>&nbsp;V&nbsp;</tt></span> | Attr 1 | [`VotingRight::Voting`](crate::equities::VotingRight) |
| <span style="color: #aaa; background: #444;"><tt>&nbsp;U&nbsp;</tt></span> | Attr 2 | [`Ownership::Free`](crate::shared::Ownership) |
| <span style="color: #aaa; background: #444;"><tt>&nbsp;F&nbsp;</tt></span> | Attr 3 | [`PaymentStatus::Fully`](crate::equities::PaymentStatus) |
| <span style="color: #aaa; background: #444;"><tt>&nbsp;R&nbsp;</tt></span> | Attr 4 | [`Form::Registered`](crate::Form::Registered) |
<!-- markdownlint-enable MD033 -->

## Strings

Obviously, this can be built from strings as well:

```rust
use iso10962_types::{
    Code, Form,
    equities::{Equity, Common, VotingRight, PaymentStatus},
    shared::Ownership
};

const SRC: &str = "ESVUFR";

let expected = Code::Equity(
    Equity::Common(
        Common {
            voting_right: VotingRight::Voting,
            ownership: Ownership::Free,
            payment_status: PaymentStatus::Fully,
            form: Form::Registered,
        }
    )
);

let actual = Code::from_str_slice(SRC).expect("valid code");
let dst = actual.as_str();

assert_eq!(expected, actual);
assert_eq!(SRC, dst);
```

## Masks

This crate also provides the [`Mask`] type, which is useful for bulk filtering of valid [`Code`] instances. For example, this mask will match on either voting or non-voting shares:

```rust
use iso10962_types::{
    Category, Code, Form, Group, MaskBuilder,
    equities::{PaymentStatus, VotingRight},
    shared::Ownership,
};

let mask = MaskBuilder::new()
    .category(Some(Category::Equity))
    .group(Some(Group::S))
    .attr::<2, VotingRight>(None)
    .attr(Some(Ownership::Free))
    .attr(Some(PaymentStatus::Fully))
    .attr(Some(Form::Registered))
    .build();

assert_eq!(mask.as_bytes(), b"ESXUFR");
assert_eq!(mask, Code::from_bytes(b"ESVUFR").expect("valid code"));
assert_eq!(mask, Code::from_bytes(b"ESNUFR").expect("valid code"));
assert_ne!(mask, Code::from_bytes(b"ESVUFB").expect("valid code"));
```

[crate-image]: https://img.shields.io/crates/v/iso10962-types.svg?style=for-the-badge
[crate-link]: https://crates.io/crates/iso10962-types/0.0.2
[docs-image]: https://img.shields.io/docsrs/iso10962-types?style=for-the-badge
[docs-link]: https://docs.rs/crate/iso10962-types/0.0.2
[msrv-image]: https://img.shields.io/crates/msrv/iso10962-types/0.0.2?style=for-the-badge
