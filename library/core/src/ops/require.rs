//! What CRust's `require` opens: an `Option`, a `Result`, or a reference to either, all the same way.
//!
//! `require auto x = v else { … }` is read before the types are known, so it cannot tell an `Option`
//! from a `Result`. It is lowered to `Require::open(v)`, and the type checker picks the impl, as it
//! picks `Try` for `?`. Unlike `Try`, a reference opens too: `&Option<T>` gives `Option<&T>`.
//!
//! CRust 의 `require` 가 여는 것: `Option`, `Result`, 그 참조를 모두 같은 길로 연다.
//! `require` 는 타입을 알기 전에 읽히니 `Option` 과 `Result` 를 가를 수 없다. 그래서 `Require::open(v)` 로
//! 내리고, 어느 impl 인지는 타입 검사기가 고른다(`?` 의 `Try` 처럼). `Try` 와 달리 참조도 연다.

use crate::marker::Destruct;

/// What CRust's `require` opens. Not for use by hand.
/// CRust 의 `require` 가 여는 것. 손으로 쓰지 않는다.
#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
#[diagnostic::on_unimplemented(
    message = "`require` opens an `Option` or a `Result` (or a reference to one), not `{Self}`",
    label = "`require` cannot open `{Self}`"
)]
#[doc(hidden)]
pub const trait Require {
    /// What is inside when there is something.
    #[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
    type Output;

    /// `Some` with what is inside, or `None` when there is nothing (`None`, `Err`).
    #[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
    fn open(self) -> Option<Self::Output>;
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<T> Require for Option<T> {
    type Output = T;

    #[inline]
    fn open(self) -> Option<T> {
        self
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<T: [const] Destruct, E: [const] Destruct> Require for Result<T, E> {
    type Output = T;

    #[inline]
    fn open(self) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(_) => None,
        }
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, T> Require for &'a Option<T> {
    type Output = &'a T;

    #[inline]
    fn open(self) -> Option<&'a T> {
        self.as_ref()
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, T, E> Require for &'a Result<T, E> {
    type Output = &'a T;

    #[inline]
    fn open(self) -> Option<&'a T> {
        match self {
            Ok(v) => Some(v),
            Err(_) => None,
        }
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, T> Require for &'a mut Option<T> {
    type Output = &'a mut T;

    #[inline]
    fn open(self) -> Option<&'a mut T> {
        self.as_mut()
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, T, E> Require for &'a mut Result<T, E> {
    type Output = &'a mut T;

    #[inline]
    fn open(self) -> Option<&'a mut T> {
        match self {
            Ok(v) => Some(v),
            Err(_) => None,
        }
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, 'b, T> Require for &'a &'b Option<T> {
    type Output = &'a T;

    #[inline]
    fn open(self) -> Option<&'a T> {
        (*self).as_ref()
    }
}

#[stable(feature = "crust_require", since = "CURRENT_RUSTC_VERSION")]
#[rustc_const_unstable(feature = "const_try", issue = "74935")]
const impl<'a, 'b, T, E> Require for &'a &'b Result<T, E> {
    type Output = &'a T;

    #[inline]
    fn open(self) -> Option<&'a T> {
        match *self {
            Ok(v) => Some(v),
            Err(_) => None,
        }
    }
}
