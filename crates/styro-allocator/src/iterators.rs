use std::alloc::Allocator;

/// Like [FromIterator] but with a custom allocator.
pub trait FromIteratorIn<T, A> {
    /// Like [from_iter](FromIterator::from_iter) but with a custom allocator.
    fn from_iter_in<I: IntoIterator<Item = T>>(iter: I, allocator: A) -> Self;
}

impl<T, A: Allocator> FromIteratorIn<T, A> for Vec<T, A> {
    fn from_iter_in<I: IntoIterator<Item = T>>(iter: I, allocator: A) -> Self {
        let mut vec = Vec::new_in(allocator);
        vec.extend(iter);
        vec
    }
}

/// Provides [Iterator::collect] but with a custom allocator.
pub trait CollectIn<T, A>
where
    A: Allocator,
{
    type Item;

    /// Like [Iterator::collect] but with a custom allocator.
    fn collect_in<B: FromIteratorIn<Self::Item, A>>(self, allocator: A) -> B;
}

impl<A: Allocator, U: Iterator> CollectIn<U::Item, A> for U {
    type Item = U::Item;

    fn collect_in<B: FromIteratorIn<Self::Item, A>>(self, allocator: A) -> B {
        B::from_iter_in(self, allocator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::System;

    #[test]
    fn test() {
        let allocator = System;

        let _: Vec<_, _> = (0..10).into_iter().collect_in(allocator.clone());
    }
}
