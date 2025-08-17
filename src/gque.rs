/// General Purpose Gueue

const DEFAULT_CAPACITY: usize = 8;

pub struct GQue<T> {
    begin: usize,
    end: usize,
    head: usize,
    tail: usize,
    data: Vec<T>,
}

impl<T> GQue<T> {
    /// Create empty circular queue
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            begin: 0,
            end: capacity,
            head: 0,
            tail: 0,
            data: Vec::with_capacity(capacity + 1),
        }
    }

    pub fn clear(&mut self) {
        let cap = self.capacity();
        self.begin = 0;
        self.end = cap;
        self.head = 0;
        self.tail = 0;
        self.data.clear();
    }

    /// Get the current capacity of the queue
    pub fn capacity(&self) -> usize {
        self.end - self.begin
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn should_create_with_default_capacity() {
        let q = GQue::<i32>::new();
        assert_eq!(q.capacity(), DEFAULT_CAPACITY);
    }

    #[test]
    fn should_create_with_capacity() {
        let q = GQue::<i32>::with_capacity(10);
        assert_eq!(q.capacity(), 10);
    }
}
