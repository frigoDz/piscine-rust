use lalgebra_scalar::Scalar;
use std::ops::Add;

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar<Item = T>> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result = self.0
            .into_iter()
            .zip(rhs.0)
            .map(|(a, b)| a + b)
            .collect();

        Some(Vector(result))
    }
}

impl<T: Scalar<Item = T>> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let mut result = T::zero();

        for (a, b) in self.0.into_iter().zip(rhs.0) {
            result = result + a * b;
        }

        Some(result)
    }
}
