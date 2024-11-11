use itertools::Itertools;

pub trait Indices {
    fn indices(&self) -> Vec<usize>;
}

impl<T> Indices for Vec<T> {
    fn indices(&self) -> Vec<usize> {
        (0..self.len()).collect_vec()
    }
}

impl<T, const L: usize> Indices for [T; L] {
    fn indices(&self) -> Vec<usize> {
        (0..self.len()).collect_vec()
    }
}

impl<T> Indices for &[T] {
    fn indices(&self) -> Vec<usize> {
        (0..self.len()).collect_vec()
    }
}
