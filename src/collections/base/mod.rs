mod collection;
pub use collection::Collection;
pub(crate) use collection::{impl_collection, impl_collection_of_time_span};

mod span;
pub use span::Span;

mod span_set;
pub(crate) use span_set::impl_iterator;
pub use span_set::SpanSet;
