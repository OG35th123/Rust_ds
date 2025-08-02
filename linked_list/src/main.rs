use std::cell::RefCell;
use std::rc::Rc;

type Link<T> = Option<Rc<RefCell<Node<T>>>>;

struct Node<T> {
    value: T,
    next: Link<T>,
}

impl<T> Node<T> {
    fn new(value: T) -> Self {
        Self { value, next: None }
    }
}

struct LinkedList<T> {
    head: Link<T>,
    tail: Link<T>,
}

impl<T: Clone> LinkedList<T> {
    fn new() -> Self {
        Self {
            head: None,
            tail: None,
        }
    }

    fn insert(&mut self, value: T) {
        let node = Rc::new(RefCell::new(Node::new(value)));
        if self.head.is_none() {
            self.head = Some(Rc::clone(&node));
            self.tail = Some(Rc::clone(&node));
            return;
        }

        node.borrow_mut().next = self.head.take();
        self.head = Some(node);
    }

    fn tail_insert(&mut self, value: T) {
        let node = Rc::new(RefCell::new(Node::new(value)));
        if self.head.is_none() {
            self.head = Some(Rc::clone(&node));
            self.tail = Some(Rc::clone(&node));
            return;
        }

        self.tail.as_mut().unwrap().borrow_mut().next = Some(Rc::clone(&node));
        self.tail = Some(node);
    }

    fn remove(&mut self) -> T {
        if self.head.is_none() {
            panic!("cant remove from an empty list");
        }
        let binding = self.head.clone().unwrap();
        let node = binding.borrow();
        let retval = node.value.clone();

        if node.next.is_none() {
            self.head = None;
            return retval;
        }

        self.head = node.next.clone();
        drop(node);

        retval
    }
}

impl<T: std::fmt::Debug> LinkedList<T> {
    fn print(&self) {
        let mut cur = self.head.clone();

        while let Some(node_rc) = cur {
            let node = node_rc.borrow();

            if node.next.is_some() {
                print!("{:?}->", node.value);
            } else {
                print!("{:?}", node.value);
            }

            cur = node.next.clone();
        }
        println!();
    }
}

fn main() {
    let mut list = LinkedList::<i32>::new();
    list.insert(5);
    list.insert(3);
    list.tail_insert(7);
    list.tail_insert(3);
    list.print();

    let mut string_list = LinkedList::<&str>::new();
    string_list.insert("owo");
    string_list.insert("uwu");
    string_list.insert(":3");
    let rm_val = string_list.remove();
    println!("rmed value: {rm_val}");
    string_list.print();
}
