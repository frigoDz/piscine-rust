use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (antigen_text, rh_factor) = if let Some(text) = s.strip_suffix('+') {
            (text, RhFactor::Positive)
        } else if let Some(text) = s.strip_suffix('-') {
            (text, RhFactor::Negative)
        } else {
            return Err(());
        };

        let antigen = match antigen_text {
            "A" => Antigen::A,
            "B" => Antigen::B,
            "AB" => Antigen::AB,
            "O" => Antigen::O,
            _ => return Err(()),
        };

        Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::A => "A",
            Antigen::AB => "AB",
            Antigen::B => "B",
            Antigen::O => "O",
        };
        let rh_factor = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen, rh_factor)
    }
}

fn all_types() -> Vec<BloodType> {
    let mut types = Vec::new();
    for antigen in [Antigen::AB, Antigen::O, Antigen::A, Antigen::B] {
        for rh_factor in [RhFactor::Positive, RhFactor::Negative] {
            types.push(BloodType { antigen, rh_factor });
        }
    }
    types
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_ok = match self.antigen {
            Antigen::AB => true,
            Antigen::A => other.antigen == Antigen::A || other.antigen == Antigen::O,
            Antigen::B => other.antigen == Antigen::B || other.antigen == Antigen::O,
            Antigen::O => other.antigen == Antigen::O,
        };
        let rh_ok = self.rh_factor == RhFactor::Positive || other.rh_factor == RhFactor::Negative;

        antigen_ok && rh_ok
    }

    pub fn donors(self) -> Vec<Self> {
        let mut result = Vec::new();
        for other in all_types() {
            if self.can_receive_from(other) {
                result.push(other);
            }
        }
        result
    }

    pub fn recipients(self) -> Vec<Self> {
        let mut result = Vec::new();
        for other in all_types() {
            if other.can_receive_from(self) {
                result.push(other);
            }
        }
        result
    }
}
