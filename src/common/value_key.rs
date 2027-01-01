/// Identifies one of the choices a widget offers, such as an option of a select or an item of a grid.
pub trait ValueKey: Clone + PartialEq + Send + Sync + 'static {}
impl<T: Clone + PartialEq + Send + Sync + 'static> ValueKey for T {}
