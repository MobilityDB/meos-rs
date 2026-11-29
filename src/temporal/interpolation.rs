use std::ffi::CString;

/// The MEOS `interpType` of an interpolation written as SQL writes it ('linear'), read by
/// MEOS `interptype_from_string`; a text MEOS does not name raises the MEOS error, as every
/// call into MEOS does (`#check_meos_error`). An interpolation crosses the crate as its text,
/// as the MEOS-API catalog states it for every binding (`enums[].text` of `interpType`).
pub(crate) fn interp_of(text: impl AsRef<str>) -> meos_sys::interpType {
    let c = CString::new(text.as_ref()).expect("an interpolation text holds no NUL byte");
    unsafe { meos_call!(meos_sys::interptype_from_string(c.as_ptr())) }
}
