/// Defines a validated borrowed/owned pair: a borrowed, unsized newtype over
/// `str` and an owned newtype over `String`, both checked by one validator.
///
/// The validator is named once, so every owned value derefs to a borrowed
/// value that satisfies the borrowed type's invariant.
///
/// # Syntax
///
/// ```ignore
/// validated!($vis $Owned for $Borrowed, $validate => $Error);
/// ```
///
/// - `$vis`: visibility of both types and their constructors (e.g. `pub`, `pub(crate)`, or empty)
/// - `$Owned`: identifier for the generated owned type
/// - `$Borrowed`: identifier for the generated borrowed type
/// - `$validate`: expression of type `fn(&str) -> Result<T, $Error>`; the `Ok` value is discarded
/// - `$Error`: the error type returned on validation failure
///
/// # Generated API
///
/// - `$Borrowed`: as [`validated_str!`](crate::validated_str!)
/// - `$Owned`: as `validated_string!`, the owned half that only this macro calls
///
/// A borrowed type without an owned form uses
/// [`validated_str!`](crate::validated_str!) directly.
#[macro_export]
macro_rules! validated {
    ($vis:vis $Owned:ident for $Borrowed:ident, $validate:expr => $Error:ty) => {
        $crate::validated_str!($vis $Borrowed, $validate => $Error);
        $crate::validated_string!($vis $Owned for $Borrowed, $validate => $Error);
    };
}
