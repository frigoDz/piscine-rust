
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u32>,
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame {
            rolls: Vec::new(),
        }
    }

    pub fn roll(&mut self, pins: u32) -> Result<(), Error> {
        if self.is_complete() {
            return Err(Error::GameComplete);
        }

        if pins > 10 {
            return Err(Error::NotEnoughPinsLeft);
        }

        let mut index = 0;

        for _ in 0..9 {
            if index >= self.rolls.len() {
                if pins > 10 {
                    return Err(Error::NotEnoughPinsLeft);
                }
                self.rolls.push(pins);
                return Ok(());
            }

            if self.rolls[index] == 10 {
                index += 1;
            } else if index + 1 >= self.rolls.len() {
                if pins + self.rolls[index] > 10 {
                    return Err(Error::NotEnoughPinsLeft);
                }
                self.rolls.push(pins);
                return Ok(());
            } else {
                index += 2;
            }
        }

        let last = &self.rolls[index..];

        if last.is_empty() {
            self.rolls.push(pins);
        } else if last.len() == 1 {
            let first = last[0];

            if first < 10 && first + pins > 10 {
                return Err(Error::NotEnoughPinsLeft);
            }

            self.rolls.push(pins);
        } else if last.len() == 2 {
            let first = last[0];
            let second = last[1];

            if first == 10 && second < 10 && second + pins > 10 {
                return Err(Error::NotEnoughPinsLeft);
            }

            if first + second < 10 {
                return Err(Error::GameComplete);
            }

            self.rolls.push(pins);
        }

        Ok(())
    }

    pub fn score(&self) -> Option<u32> {
        if !self.is_complete() {
            return None;
        }

        let mut total = 0;
        let mut index = 0;

        for _ in 0..10 {
            if self.rolls[index] == 10 {
                total += 10
                    + self.rolls[index + 1]
                    + self.rolls[index + 2];

                index += 1;
            } else if self.rolls[index] + self.rolls[index + 1] == 10 {
                total += 10 + self.rolls[index + 2];
                index += 2;
            } else {
                total += self.rolls[index] + self.rolls[index + 1];
                index += 2;
            }
        }

        Some(total)
    }

    fn is_complete(&self) -> bool {
        let mut index = 0;

        for _ in 0..9 {
            if index >= self.rolls.len() {
                return false;
            }

            if self.rolls[index] == 10 {
                index += 1;
            } else if index + 1 < self.rolls.len() {
                index += 2;
            } else {
                return false;
            }
        }

        let last = &self.rolls[index..];

        if last.is_empty() {
            return false;
        }

        if last[0] == 10 {
            last.len() == 3
        } else if last.len() < 2 {
            false
        } else if last[0] + last[1] == 10 {
            last.len() == 3
        } else {
            true
        }
    }
}

