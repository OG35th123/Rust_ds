type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    value: T,
    left: Link<T>,
    right: Link<T>,
}


#[allow(dead_code)]
impl<T: PartialOrd + PartialEq + std::fmt::Debug + Copy> Node<T> {
    fn new(value: T) -> Self {
        Self {
            value,
            left: None,
            right: None,
        }
    }

    fn insert(&mut self, value: T) {
        if self.value >= value {
            if self.left.is_none() {
                self.left = Some(Box::new(Node::new(value)));
                return;
            }
            self.left.as_mut().unwrap().insert(value);
        } else {
            if self.right.is_none() {
                self.right = Some(Box::new(Node::new(value)));
                return;
            }
            self.right.as_mut().unwrap().insert(value);
        }
    }

    fn print_pre_order(&self) {
        print!(" {:?} ", self.value);
        if self.left.is_some() {
            self.left.as_ref().unwrap().print_pre_order();
        }
        if self.right.is_some() {
            self.right.as_ref().unwrap().print_pre_order();
        }
    }

    fn print_post_order(&self) {
        if self.left.is_some() {
            self.left.as_ref().unwrap().print_post_order();
        }
        if self.right.is_some() {
            self.right.as_ref().unwrap().print_post_order();
        }
        print!(" {:?} ", self.value);
    }

    fn print_in_order(&self) {
        if self.left.is_some() {
            self.left.as_ref().unwrap().print_in_order();
        }
        print!(" {:?} ", self.value);
        if self.right.is_some() {
            self.right.as_ref().unwrap().print_in_order();
        }
    }

    fn in_order_pred(link: &mut Link<T>) -> Link<T> {
        if link.as_ref().unwrap().right.is_none() {
            return link.take();
        }
        Node::in_order_pred(&mut link.as_mut().unwrap().right)
    }
}

struct Bst<T> {
    root: Link<T>,
}

#[allow(dead_code)]
impl<T: PartialOrd + PartialEq + std::fmt::Debug + Copy> Bst<T> {
    fn new() -> Self {
        Self { root: None }
    }

    fn inset(&mut self, value: T) {
        if self.root.is_none() {
            self.root = Some(Box::new(Node::new(value)));
            return;
        }
        self.root.as_mut().unwrap().insert(value);
    }

    fn print_pre_order(&self) {
        if self.root.is_none() {
            println!("()");
            return;
        }
        self.root.as_ref().unwrap().print_pre_order();
        println!();
    }

    fn print_post_order(&self) {
        if self.root.is_none() {
            println!("()");
            return;
        }
        self.root.as_ref().unwrap().print_post_order();
        println!();
    }

    fn print_in_order(&self) {
        if self.root.is_none() {
            println!("()");
            return;
        }
        self.root.as_ref().unwrap().print_in_order();
        println!();
    }

    fn get_root(&self) -> T {
        self.root.as_ref().unwrap().value
    }

    fn rec_remove(link: &mut Link<T>, value: T) -> T {
        let node = link.as_mut().unwrap();
        if node.value == value {
            if node.left.is_none() && node.right.is_none() {
                let retval = link.take();
                return retval.unwrap().value;
            }

            if node.left.is_some() && node.right.is_some() {
                let pred = Node::in_order_pred(&mut node.left);
                let pred_value = pred.as_ref().unwrap().value;
                node.value = pred_value;
                return pred_value;            }

            if node.left.is_some() {
                let left = node.left.take();
                let retval = std::mem::replace(link, left);
                return retval.unwrap().value;
            }

            let right = node.right.take();
            let retval = std::mem::replace(link, right);
            return retval.unwrap().value;
        }
        if node.left.is_some() {
            return Bst::rec_remove(&mut node.left, value);
        }
        Bst::rec_remove(&mut node.right, value)
    }

    fn remove(&mut self, value: T) -> T {
        let root = &mut self.root;
        Bst::rec_remove(root, value)
    }
}

fn main() {
    let mut tree = Bst::new();
    tree.inset(20);
    tree.inset(15);
    tree.inset(30);
    tree.inset(25);
    tree.inset(40);

    println!("{}", tree.get_root());
    tree.remove(20);
    println!("{}", tree.get_root());
    tree.remove(30);
    tree.print_pre_order();
}
