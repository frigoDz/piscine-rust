pub mod boss;
pub mod member;

use boss::Boss;
use member::{Member, Role};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Clone)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, (name, age): (&str, u32)) {
        let member = Member {
            role: Role::Associate,
            age,
        };
        self.members.insert(name.to_string(), member);
    }

    fn power(&self) -> u32 {
        let mut total = 0;
        for member in self.members.values() {
            total += match member.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            };
        }
        total
    }

    fn remove_youngest(&mut self) {
        let youngest = self.members.values().map(|m| m.age).min();
        if let Some(age) = youngest {
            self.members.retain(|_, member| member.age != age);
        }
    }

    pub fn attack(&mut self, other: &mut Mob) {
        if self.power() > other.power() {
            other.remove_youngest();
            if other.members.is_empty() {
                self.wealth += other.wealth;
                other.wealth = 0;
                self.cities.extend(other.cities.drain());
            }
        } else {
            self.remove_youngest();
            if self.members.is_empty() {
                other.wealth += self.wealth;
                self.wealth = 0;
                other.cities.extend(self.cities.drain());
            }
        }
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let stolen = amount.min(target.wealth);
        target.wealth -= stolen;
        self.wealth += stolen;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        for mob in mobs {
            if mob.cities.contains(&city) {
                return;
            }
        }
        self.cities.insert(city);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mob(name: &str, wealth: u64) -> Mob {
        Mob {
            name: name.to_string(),
            boss: Boss::new("Boss", 50),
            members: HashMap::new(),
            cities: HashSet::new(),
            wealth,
        }
    }

    #[test]
    fn recruit_starts_as_associate_and_promotes() {
        let mut mob = mob("A", 0);
        mob.recruit(("Member", 30));
        let member = mob.members.get_mut("Member").unwrap();
        assert_eq!(member.role, Role::Associate);
        member.get_promotion();
        assert_eq!(member.role, Role::Soldier);
        member.get_promotion();
        member.get_promotion();
        assert_eq!(member.role, Role::Underboss);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| member.get_promotion()))
                .is_err()
        );
    }

    #[test]
    fn weaker_mob_loses_youngest_and_is_transferred_when_empty() {
        let mut winner = mob("Winner", 10);
        winner.recruit(("W1", 30));
        winner.recruit(("W2", 31));
        for member in winner.members.values_mut() {
            member.role = Role::Underboss;
        }
        let mut loser = mob("Loser", 40);
        loser.recruit(("L1", 20));
        loser.recruit(("L2", 25));
        loser.cities.insert("Town".into());

        winner.attack(&mut loser);
        assert!(!loser.members.contains_key("L1"));
        assert_eq!(loser.wealth, 40);
        winner.attack(&mut loser);
        assert!(loser.members.is_empty());
        assert_eq!(winner.wealth, 50);
        assert_eq!(loser.wealth, 0);
        assert!(winner.cities.contains("Town"));
    }

    #[test]
    fn attacker_loses_on_a_power_draw() {
        let mut attacker = mob("Attacker", 0);
        let mut defender = mob("Defender", 0);
        attacker.recruit(("A", 20));
        defender.recruit(("D", 30));
        attacker.attack(&mut defender);
        assert!(attacker.members.is_empty());
        assert_eq!(defender.members.len(), 1);
    }

    #[test]
    fn steal_is_limited_to_target_wealth() {
        let mut thief = mob("Thief", 5);
        let mut target = mob("Target", 8);
        thief.steal(&mut target, 20);
        assert_eq!(thief.wealth, 13);
        assert_eq!(target.wealth, 0);
    }

    #[test]
    fn conquer_city_only_adds_unclaimed_cities() {
        let mut first = mob("First", 0);
        first.cities.insert("Claimed".into());
        let mut second = mob("Second", 0);
        second.conquer_city(&[&first], "Claimed".into());
        second.conquer_city(&[&first], "Open".into());
        assert!(!second.cities.contains("Claimed"));
        assert!(second.cities.contains("Open"));
    }
}
