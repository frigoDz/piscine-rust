use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(value: u32) -> Self {
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        let table: [(u32, &[RomanDigit]); 13] = [
            (1000, &[M]),
            (900, &[C, M]),
            (500, &[D]),
            (400, &[C, D]),
            (100, &[C]),
            (90, &[X, C]),
            (50, &[L]),
            (40, &[X, L]),
            (10, &[X]),
            (9, &[I, X]),
            (5, &[V]),
            (4, &[I, V]),
            (1, &[I]),
        ];

        let mut remaining = value;
        let mut digits = Vec::new();

        for (amount, symbols) in table {
            while remaining >= amount {
                digits.extend_from_slice(symbols);
                remaining -= amount;
            }
        }

        RomanNumber(digits)
    }
}

fn digit_value(digit: RomanDigit) -> u32 {
    match digit {
        Nulla => 0,
        I => 1,
        V => 5,
        X => 10,
        L => 50,
        C => 100,
        D => 500,
        M => 1000,
    }
}

impl RomanNumber {
    fn to_u32(&self) -> u32 {
        let mut total = 0;
        for i in 0..self.0.len() {
            let value = digit_value(self.0[i]);
            let next_is_bigger = i + 1 < self.0.len() && digit_value(self.0[i + 1]) > value;
            if next_is_bigger {
                total -= value as i32;
            } else {
                total += value as i32;
            }
        }
        total as u32
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        *self = RomanNumber::from(self.to_u32() + 1);
        Some(self.clone())
    }
}
