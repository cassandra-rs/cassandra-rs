//! Assorted helper functions used throughout the code.

use crate::Session;

/// `ProtectedInner` is a trait for types that hold an inner value `T` and
/// provide a method to access it.
pub(crate) trait ProtectedInner<T> {
    fn inner(&self) -> T;
}

/// Interconvert between external and internal representation.
/// We can freely do this within this crate, but must not allow
/// our clients to do this.
pub(crate) trait Protected<T>: ProtectedInner<T> {
    fn build(inner: T) -> Self;
}

/// `ProtectedWithSession` is a trait for types that wrap an inner value `T` and provide additional protection via a `Session`.
/// Types that implement this trait must also implement the `ProtectedInner` trait.
/// Build a slice from a pointer and length returned by the driver.
///
/// The driver leaves an out-parameter pointer NULL (with length 0) in some cases,
/// for example for a null custom payload value or a missing metadata string.
/// `slice::from_raw_parts` is undefined behaviour for a null pointer, even for
/// length 0, so this returns an empty slice instead.
///
/// # Safety
///
/// If `data` is not null, it must be valid for reads of `len` elements for the
/// lifetime `'a`, as for `slice::from_raw_parts`.
pub(crate) unsafe fn raw_slice<'a, T>(data: *const T, len: usize) -> &'a [T] {
    if data.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(data, len)
    }
}

pub(crate) trait ProtectedWithSession<T>: ProtectedInner<T> {
    fn build(inner: T, session: Session) -> Self;
    fn session(&self) -> &Session;
}

/// Enhance an enum that mirrors a driver enum, as follows:
///
/// * `Display` / `to_string`
/// * `FromStr` / `parse` (with just a simple `String` as error type)
/// * Interconvert with the driver type (via `Protected`).
/// * `variants` yields an array of all nullary variants.
///
/// The driver types are newtype structs with associated constants, so a value
/// from the driver can be one that the header does not list. By default,
/// `Protected::build` panics for such a value; use this only for types that are
/// never read from the driver. Otherwise give one of:
///
/// * `unknown => Variant`: map any unlisted value to the existing nullary `Variant`.
/// * `unrecognized => Variant`: the enum has a `Variant(u32)` variant, which keeps
///   the raw value. It is printed as `Variant(0x...)`, and converts back to the same
///   raw value. It is not included in `variants` and cannot be parsed.
///
/// # Syntax
///
/// ```ignore
/// enhance_nullary_enum!(ThisEnum, ThatEnum, {
///     (ThisVariant1, ThatVariant1, "StringName1"),
///     (ThisVariant2, ThatVariant2, "StringName2"),
///     ...
/// }, omit { ThatVariantOmit1, ThatVariantOmit2 }, unrecognized => Other);
/// ```
/// where
///
/// * `ThisEnum` is the name of the type being enhanced.
/// * `ThatEnum` is the name of the driver type wrapped by `ThisEnum`.
/// * Then all nullary variants of `ThisEnum` are listed:
///   * `ThisVariant`i is the name of the variant.
///   * `ThatVariant`i is the name of the corresponding constant of `ThatEnum`.
///   * `StringName`i is the desired string representation of the enum for parsing and printing.
/// * The `omit` section is optional; any constants of `ThatEnum` listed here
///   cause `Protected::build` to panic, because they are never valid for `ThisEnum`.
/// * At most one of `unknown` and `unrecognized` is given, as above.

// We attempted to use the `macro-attr` crate to achieve this more naturally, but sadly
// identifier-concatenation functionality is not yet available in stable Rust
// per https://github.com/rust-lang/rust/issues/29599. We really don't want to use the verbose
// identifiers (e.g., `CASS_CONSISTENCY_ANY`), so without concatenation we are forced to
// provide an explicit list of identifiers. However with `macro-attr` there's nowhere to
// hang them; we can't add them in a custom attribute because custom attributes are unstable.
// In the end the best approach is just the direct one, as exemplified here.

macro_rules! enhance_nullary_enum {
    ( $this_name:ident, $that_name: ident, {
        $( ($this:ident, $that:ident, $name:expr), )*
        }
        $( , omit { $( $not_that:ident ),* } )?
        $( , unknown => $unknown:ident )?
        $( , unrecognized => $unrecognized:ident )?
    ) => {
        impl ::std::fmt::Display for $this_name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::result::Result<(), ::std::fmt::Error> {
                match *self {
                    $( $this_name::$this => f.write_str($name), )*
                    $( $this_name::$unrecognized(raw) => {
                        write!(f, "{}({:#x})", stringify!($unrecognized), raw)
                    } )?
                }
            }
        }

        impl ::std::str::FromStr for $this_name {
            type Err = String;

            fn from_str(s: &str) -> ::std::result::Result<Self, Self::Err> {
                match s {
                    $( $name => Ok($this_name::$this), )*
                    _ => Err(format!("Unrecognized {}: {}", stringify!($this_name), s)),
                }
            }
        }

        impl $crate::cassandra::util::ProtectedInner<$that_name> for $this_name {
            fn inner(&self) -> $that_name {
                match *self {
                    $( $this_name::$this => $that_name::$that, )*
                    $( $this_name::$unrecognized(raw) => $that_name(raw as _), )?
                }
            }
        }

        impl $crate::cassandra::util::Protected<$that_name> for $this_name {
            #[allow(unreachable_code)] // The panic is unreachable with a fallback.
            fn build(inner: $that_name) -> Self {
                match inner {
                    $( $that_name::$that => $this_name::$this, )*
                    $($( $that_name::$not_that => panic!(stringify!(Unexpected variant $that_name::$not_that)), )*)?
                    _ => {
                        $( return $this_name::$unknown; )?
                        $( return $this_name::$unrecognized(inner.0 as u32); )?
                        panic!("Unexpected value {} for {}", inner.0, stringify!($this_name))
                    }
                }
            }
        }

        impl $this_name {
            /// List all the possible values of this enumeration.
            pub fn variants() -> &'static [$this_name] {
                // Nasty trick to calculate the length of the iteration - we must mention
                // a variable inside the layer, even though we never actually use it.
                static VARIANTS: [ $this_name; 0 $( + ($this_name::$this, 1).1 )* ] =
                  [ $( $this_name::$this ),* ];
                &VARIANTS
            }
        }
    };
}
