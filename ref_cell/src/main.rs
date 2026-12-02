
use std::rc::Rc;
use ref_cell::Tracker;

fn main() {
    let value = Rc::new(42);

    let tracker = Tracker::new(5);

    let a = Rc::clone(&value);
    let b = Rc::clone(&value);

    tracker.peek(&value);

    tracker.set_value(&value);

    let c = Rc::clone(&value);
    let d = Rc::clone(&value);

    tracker.set_value(&value);

    let e = Rc::clone(&value);

    tracker.peek(&value);
    tracker.set_value(&value);

    for message in tracker.messages.borrow().iter() {
        println!("{}", message);
    }
}

