//! Day 19: generics without pain.

/// Largest value, any ordered copyable type. `None` when empty.
pub fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    let mut best: Option<T> = None;
    for &value in values {
        if best.is_none_or(|current| value > current) {
            best = Some(value);
        }
    }
    best
}

/// A pair of two values of one type.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair<T> {
    pub first: T,
    pub second: T,
}

impl<T: Clone> Pair<T> {
    /// Both slots holding the first value.
    pub fn duplicated(&self) -> Pair<T> {
        Pair {
            first: self.first.clone(),
            second: self.first.clone(),
        }
    }
}

/// A last-in-first-out stack of anything.
#[derive(Debug, Clone, PartialEq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day19 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: swap a pair, any type.
pub fn swap<T>(_pair: (T, T)) -> (T, T) {
    todo!("return the pair reversed")
}

impl<T> Stack<T> {
    /// Exercise 2: remove and return the top item, `None` when empty.
    pub fn pop(&mut self) -> Option<T> {
        todo!("delegate to the inner Vec")
    }
}

/// Exercise 3: how many values equal the target.
pub fn count_matching<T: PartialEq>(_values: &[T], _target: &T) -> usize {
    todo!("filter by equality, count")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_works_for_many_types() {
        assert_eq!(largest(&[3, 1, 2]), Some(3));
        assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn pair_duplicates_first() {
        let pair = Pair {
            first: "rust",
            second: "go",
        };
        assert_eq!(pair.duplicated().second, "rust");
    }

    #[test]
    fn stack_peeks() {
        let mut stack = Stack::new();
        assert!(stack.is_empty());
        stack.push(1);
        stack.push(2);
        assert_eq!(stack.peek(), Some(&2));
        assert_eq!(stack.len(), 2);
    }
}
