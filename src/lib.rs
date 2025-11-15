use std::boxed::Box;

pub struct Node<T>{
    pub value: T,
    pub next: Option<Box<Node<T>>>,
    pub prev: Option<Box<Node<T>>>,
}

impl <T> Node<T>{
    pub fn new(val: T) -> Self{
        Self{
            value: val,
            next: None,
            prev: None
        }
    }
}

pub struct Deque<T>{
    pub begin: Option<Box<Node<T>>>,
    pub end: Option<Box<Node<T>>>,
}

impl <T> Deque<T>{
    pub fn new() -> Self{
        Self{
            begin: None,
            end: None
        }
    }

    pub fn push_front(&mut self, val: T){
        if let Some(node) = self.begin{
            self.begin = Some(new_node);
            new_node.next = Some(node);
            node.prev = Some(new_node);
        }else{
            let mut new_node = Box::new(Node::new(val));

            self.begin = Some(new_node);
            self.end = Some(new_node);
        }
    }

    pub fn push_back(&mut self, val: T){
        todo!()
    }
}


