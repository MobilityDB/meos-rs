//! The errors a MEOS call reports, as the catalog's error contract
//! (`objectModel.errors`) names them: a base carrying the code and the message,
//! and one type per code.
//!
//! sys/allowlist.py writes this file from the MEOS-API catalog, as it writes
//! allowlist.txt, and sys/regenerate.sh runs it.

use std::fmt;

/// A MEOS call failed: the error code MEOS recorded and its message. Each code
/// has a type of its own holding it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosException {
    pub code: i32,
    pub message: String,
}

impl fmt::Display for MeosException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for MeosException {}

/// `MEOS_ERR_INTERNAL_ERROR`: Unspecified internal error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInternalErrorException(pub MeosException);

impl fmt::Display for MeosInternalErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInternalErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INTERNAL_TYPE_ERROR`: Internal type error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInternalTypeErrorException(pub MeosException);

impl fmt::Display for MeosInternalTypeErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInternalTypeErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_VALUE_OUT_OF_RANGE`: Numeric value out of range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosValueOutOfRangeException(pub MeosException);

impl fmt::Display for MeosValueOutOfRangeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosValueOutOfRangeException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_DIVISION_BY_ZERO`: Internal division by zero error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosDivisionByZeroException(pub MeosException);

impl fmt::Display for MeosDivisionByZeroException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosDivisionByZeroException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_MEMORY_ALLOC_ERROR`: Internal malloc error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosMemoryAllocErrorException(pub MeosException);

impl fmt::Display for MeosMemoryAllocErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosMemoryAllocErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_AGGREGATION_ERROR`: Internal aggregation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosAggregationErrorException(pub MeosException);

impl fmt::Display for MeosAggregationErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosAggregationErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_DIRECTORY_ERROR`: Internal directory error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosDirectoryErrorException(pub MeosException);

impl fmt::Display for MeosDirectoryErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosDirectoryErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_FILE_ERROR`: Internal file error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosFileErrorException(pub MeosException);

impl fmt::Display for MeosFileErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosFileErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_OUT_OF_MEMORY`: Out of memory error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosOutOfMemoryException(pub MeosException);

impl fmt::Display for MeosOutOfMemoryException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosOutOfMemoryException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_ARG`: Invalid argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidArgException(pub MeosException);

impl fmt::Display for MeosInvalidArgException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidArgException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_ARG_TYPE`: Invalid argument type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidArgTypeException(pub MeosException);

impl fmt::Display for MeosInvalidArgTypeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidArgTypeException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_ARG_VALUE`: Invalid argument value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidArgValueException(pub MeosException);

impl fmt::Display for MeosInvalidArgValueException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidArgValueException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_FEATURE_NOT_SUPPORTED`: Feature not currently supported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosFeatureNotSupportedException(pub MeosException);

impl fmt::Display for MeosFeatureNotSupportedException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosFeatureNotSupportedException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INDETERMINATE_COLLATION`: Indeterminate collation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosIndeterminateCollationException(pub MeosException);

impl fmt::Display for MeosIndeterminateCollationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosIndeterminateCollationException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SYNTAX_ERROR`: Syntax error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSyntaxErrorException(pub MeosException);

impl fmt::Display for MeosSyntaxErrorException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSyntaxErrorException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_NULL_RESULT`: Operation returned null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosNullResultException(pub MeosException);

impl fmt::Display for MeosNullResultException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosNullResultException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_MFJSON_INPUT`: MFJSON input error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosMFJSONInputException(pub MeosException);

impl fmt::Display for MeosMFJSONInputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosMFJSONInputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_MFJSON_OUTPUT`: MFJSON output error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosMFJSONOutputException(pub MeosException);

impl fmt::Display for MeosMFJSONOutputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosMFJSONOutputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_TEXT_INPUT`: Text input error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosTextInputException(pub MeosException);

impl fmt::Display for MeosTextInputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosTextInputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_TEXT_OUTPUT`: Text output error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosTextOutputException(pub MeosException);

impl fmt::Display for MeosTextOutputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosTextOutputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_WKB_INPUT`: WKB input error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosWKBInputException(pub MeosException);

impl fmt::Display for MeosWKBInputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosWKBInputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_WKB_OUTPUT`: WKB output error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosWKBOutputException(pub MeosException);

impl fmt::Display for MeosWKBOutputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosWKBOutputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_GEOJSON_INPUT`: GEOJSON input error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosGeoJSONInputException(pub MeosException);

impl fmt::Display for MeosGeoJSONInputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosGeoJSONInputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_GEOJSON_OUTPUT`: GEOJSON output error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosGeoJSONOutputException(pub MeosException);

impl fmt::Display for MeosGeoJSONOutputException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosGeoJSONOutputException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_REGULAR_EXPRESSION`: Regular expression error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidRegularExpressionException(pub MeosException);

impl fmt::Display for MeosInvalidRegularExpressionException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidRegularExpressionException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_DATETIME_OUT_OF_RANGE`: Date or time value out of range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosDatetimeOutOfRangeException(pub MeosException);

impl fmt::Display for MeosDatetimeOutOfRangeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosDatetimeOutOfRangeException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_NON_NUMERIC_SQL_JSON_ITEM`: Non-numeric SQL/JSON item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosNonNumericSQLJSONItemException(pub MeosException);

impl fmt::Display for MeosNonNumericSQLJSONItemException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosNonNumericSQLJSONItemException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_ARGUMENT_FOR_SQL_JSON_DATETIME_FUNCTION`: Invalid argument for an SQL/JSON datetime function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidArgumentForSQLJSONDatetimeFunctionException(pub MeosException);

impl fmt::Display for MeosInvalidArgumentForSQLJSONDatetimeFunctionException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidArgumentForSQLJSONDatetimeFunctionException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_MORE_THAN_ONE_SQL_JSON_ITEM`: More than one SQL/JSON item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosMoreThanOneSQLJSONItemException(pub MeosException);

impl fmt::Display for MeosMoreThanOneSQLJSONItemException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosMoreThanOneSQLJSONItemException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SINGLETON_SQL_JSON_ITEM_REQUIRED`: Singleton SQL/JSON item required.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSingletonSQLJSONItemRequiredException(pub MeosException);

impl fmt::Display for MeosSingletonSQLJSONItemRequiredException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSingletonSQLJSONItemRequiredException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SQL_JSON_ARRAY_NOT_FOUND`: SQL/JSON array not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSQLJSONArrayNotFoundException(pub MeosException);

impl fmt::Display for MeosSQLJSONArrayNotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSQLJSONArrayNotFoundException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_INVALID_SQL_JSON_SUBSCRIPT`: Invalid SQL/JSON subscript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosInvalidSQLJSONSubscriptException(pub MeosException);

impl fmt::Display for MeosInvalidSQLJSONSubscriptException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosInvalidSQLJSONSubscriptException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SQL_JSON_OBJECT_NOT_FOUND`: SQL/JSON object not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSQLJSONObjectNotFoundException(pub MeosException);

impl fmt::Display for MeosSQLJSONObjectNotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSQLJSONObjectNotFoundException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SQL_JSON_MEMBER_NOT_FOUND`: SQL/JSON member not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSQLJSONMemberNotFoundException(pub MeosException);

impl fmt::Display for MeosSQLJSONMemberNotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSQLJSONMemberNotFoundException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_SQL_JSON_NUMBER_NOT_FOUND`: SQL/JSON number not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosSQLJSONNumberNotFoundException(pub MeosException);

impl fmt::Display for MeosSQLJSONNumberNotFoundException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosSQLJSONNumberNotFoundException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_DUPLICATE_JSON_OBJECT_KEY_VALUE`: Duplicate JSON object key value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosDuplicateJSONObjectKeyValueException(pub MeosException);

impl fmt::Display for MeosDuplicateJSONObjectKeyValueException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosDuplicateJSONObjectKeyValueException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// `MEOS_ERR_UNDEFINED_OBJECT`: Undefined object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeosUndefinedObjectException(pub MeosException);

impl fmt::Display for MeosUndefinedObjectException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MeosUndefinedObjectException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// Panic with the error of the type of `code`, carrying `message`; a code the
/// contract does not state panics with the base.
pub fn raise(code: i32, message: String) -> ! {
    let error = MeosException { code, message };
    match code {
        1 => std::panic::panic_any(MeosInternalErrorException(error)),
        2 => std::panic::panic_any(MeosInternalTypeErrorException(error)),
        3 => std::panic::panic_any(MeosValueOutOfRangeException(error)),
        4 => std::panic::panic_any(MeosDivisionByZeroException(error)),
        5 => std::panic::panic_any(MeosMemoryAllocErrorException(error)),
        6 => std::panic::panic_any(MeosAggregationErrorException(error)),
        7 => std::panic::panic_any(MeosDirectoryErrorException(error)),
        8 => std::panic::panic_any(MeosFileErrorException(error)),
        9 => std::panic::panic_any(MeosOutOfMemoryException(error)),
        10 => std::panic::panic_any(MeosInvalidArgException(error)),
        11 => std::panic::panic_any(MeosInvalidArgTypeException(error)),
        12 => std::panic::panic_any(MeosInvalidArgValueException(error)),
        13 => std::panic::panic_any(MeosFeatureNotSupportedException(error)),
        14 => std::panic::panic_any(MeosIndeterminateCollationException(error)),
        15 => std::panic::panic_any(MeosSyntaxErrorException(error)),
        16 => std::panic::panic_any(MeosNullResultException(error)),
        20 => std::panic::panic_any(MeosMFJSONInputException(error)),
        21 => std::panic::panic_any(MeosMFJSONOutputException(error)),
        22 => std::panic::panic_any(MeosTextInputException(error)),
        23 => std::panic::panic_any(MeosTextOutputException(error)),
        24 => std::panic::panic_any(MeosWKBInputException(error)),
        25 => std::panic::panic_any(MeosWKBOutputException(error)),
        26 => std::panic::panic_any(MeosGeoJSONInputException(error)),
        27 => std::panic::panic_any(MeosGeoJSONOutputException(error)),
        29 => std::panic::panic_any(MeosInvalidRegularExpressionException(error)),
        30 => std::panic::panic_any(MeosDatetimeOutOfRangeException(error)),
        31 => std::panic::panic_any(MeosNonNumericSQLJSONItemException(error)),
        32 => std::panic::panic_any(MeosInvalidArgumentForSQLJSONDatetimeFunctionException(error)),
        33 => std::panic::panic_any(MeosMoreThanOneSQLJSONItemException(error)),
        34 => std::panic::panic_any(MeosSingletonSQLJSONItemRequiredException(error)),
        35 => std::panic::panic_any(MeosSQLJSONArrayNotFoundException(error)),
        36 => std::panic::panic_any(MeosInvalidSQLJSONSubscriptException(error)),
        37 => std::panic::panic_any(MeosSQLJSONObjectNotFoundException(error)),
        38 => std::panic::panic_any(MeosSQLJSONMemberNotFoundException(error)),
        39 => std::panic::panic_any(MeosSQLJSONNumberNotFoundException(error)),
        40 => std::panic::panic_any(MeosDuplicateJSONObjectKeyValueException(error)),
        41 => std::panic::panic_any(MeosUndefinedObjectException(error)),
        _ => std::panic::panic_any(error),
    }
}
