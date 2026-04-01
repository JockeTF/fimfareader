//! Interner module.

use std::hash::Hash;
use std::sync::Arc;
use std::sync::LazyLock;

use dashmap::DashSet;

pub struct Interner<T>(DashSet<Arc<T>>);

impl<T> Interner<T>
where
    T: Eq + Hash,
{
    pub const fn r#static() -> LazyLock<Self> {
        LazyLock::new(Self::default)
    }

    fn get(&self, value: &T) -> Option<Arc<T>> {
        self.0.get(value).map(|v| v.key().clone())
    }

    fn set(&self, value: T) -> Arc<T> {
        let arc = Arc::new(value);
        self.0.insert(arc.clone());

        arc
    }

    pub fn clear(&self) {
        self.0.clear();
        self.0.shrink_to_fit();
    }

    pub fn intern(&self, value: T) -> Arc<T> {
        self.get(&value).unwrap_or_else(|| self.set(value))
    }
}

impl<T> Default for Interner<T>
where
    T: Eq + Hash,
{
    fn default() -> Self {
        Self(Default::default())
    }
}
