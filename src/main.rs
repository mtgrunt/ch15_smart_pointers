// Ch. 15 — Smart Pointers

use std::{rc::Rc, cell::RefCell};

// Recursive type using Box (wouldn't compile without it)
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn build_list() -> List {
    Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))))
}

// Interior mutability: shared mutable state via Rc + RefCell
#[derive(Debug)]
struct Node {
    value: i32,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    // Box<T> — heap allocation
    let b = Box::new(5);
    println!("b = {b}");

    let list = build_list();
    println!("list = {:?}", list);

    // Rc<T> — shared ownership (reference counting)
    let a = Rc::new(String::from("shared string"));
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    println!("ref count after cloning: {}", Rc::strong_count(&a));
    println!("a={a}, b={b}, c={c}");

    drop(c);
    println!("ref count after drop: {}", Rc::strong_count(&a));

    // RefCell<T> — runtime borrow checking
    let data = RefCell::new(vec![1, 2, 3]);
    data.borrow_mut().push(4);
    println!("data = {:?}", data.borrow());

    // Rc + RefCell = shared mutable state
    let shared = Rc::new(RefCell::new(0));
    let clone1 = Rc::clone(&shared);
    let clone2 = Rc::clone(&shared);

    *clone1.borrow_mut() += 10;
    *clone2.borrow_mut() += 5;
    println!("shared value = {}", shared.borrow());
}
