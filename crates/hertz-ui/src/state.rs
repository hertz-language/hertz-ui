//! Opaque state identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateId(pub u64);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateChange<T> {
    pub id: StateId,
    pub value: T,
}
