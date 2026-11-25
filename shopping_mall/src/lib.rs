pub mod mall;
pub use mall::*;
use std::collections::HashMap;

pub fn biggest_store(mall: &Mall) -> (String, Store) {
    mall.floors
        .values()
        .flat_map(|floor| floor.stores.iter())
        .max_by_key(|(_, store)| store.square_meters)
        .map(|(name, store)| (name.clone(), store.clone()))
        .unwrap()
}

pub fn highest_paid_employee(mall: &Mall) -> Vec<(String, Employee)> {
    let all: Vec<(&String, &Employee)> = mall
        .floors
        .values()
        .flat_map(|floor| floor.stores.values())
        .flat_map(|store| store.employees.iter())
        .collect();

    let mut highest = 0.0;
    for (_, employee) in &all {
        if employee.salary > highest {
            highest = employee.salary;
        }
    }

    all.into_iter()
        .filter(|(_, employee)| employee.salary == highest)
        .map(|(name, employee)| (name.clone(), *employee))
        .collect()
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
    let mut total = mall.guards.len();
    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            total += store.employees.len();
        }
    }
    total
}

pub fn check_for_securities(mall: &mut Mall, guards: HashMap<String, Guard>) {
    let total_size: u64 = mall.floors.values().map(|floor| floor.size_limit).sum();
    let needed = (total_size / 200) as usize;

    for (name, guard) in guards {
        if mall.guards.len() >= needed {
            break;
        }
        mall.hire_guard(name, guard);
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let hours = employee.working_hours.1 - employee.working_hours.0;
                let tenth = employee.salary * 0.1;
                if hours >= 10 {
                    employee.raise(tenth);
                } else {
                    employee.cut(tenth);
                }
            }
        }
    }
}
