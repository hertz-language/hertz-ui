//! Platform renderer contract.
use crate::component::Node;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    UnsupportedNode(String),
    Backend(String),
}
pub trait RenderBackend {
    /// Render a platform-neutral tree.
    ///
    /// # Errors
    /// Returns an error when the backend cannot render the node or platform fails.
    fn render(&mut self, root: &Node) -> Result<(), RenderError>;
}
