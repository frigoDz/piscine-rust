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
