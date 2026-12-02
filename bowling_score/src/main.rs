
use bowling_score::*;

fn main() -> Result<(), Error> {
    let mut game = BowlingGame::new();

    game.roll(0)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(5)?;
    game.roll(5)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(10)?;
    game.roll(2)?;
    game.roll(8)?;

    println!("{:?}", game.score());

    let mut perfect_game = BowlingGame::new();

    for _ in 0..12 {
        perfect_game.roll(10)?;
    }

    println!("{:?}", perfect_game.score());

    Ok(())
}


