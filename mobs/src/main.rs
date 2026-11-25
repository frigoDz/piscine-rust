
use mobs::Mob;
use mobs::mobs::boss::Boss;
use std::collections::{HashMap, HashSet};

fn main() {
    let mut mob1 = Mob {
        name: "Corleone".to_string(),
        boss: Boss::new("Vito", 60),
        members: HashMap::new(),
        cities: HashSet::new(),
        wealth: 1000,
    };

    let mut mob2 = Mob {
        name: "Barzini".to_string(),
        boss: Boss::new("Emilio", 55),
        members: HashMap::new(),
        cities: HashSet::new(),
        wealth: 500,
    };

    mob1.recruit(("Michael", 30));
    mob1.recruit(("Sonny", 35));
    mob2.recruit(("Bruno", 25));

    mob1.members.get_mut("Michael").unwrap().get_promotion();

    mob1.steal(&mut mob2, 200);

    mob1.conquer_city(&[&mob2], "New York".to_string());

    mob1.attack(&mut mob2);

    println!("=== MOB 1 ===\n{:#?}", mob1);
    println!("=== MOB 2 ===\n{:#?}", mob2);
}

