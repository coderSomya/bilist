use std::marker::PhantomData;

#[derive(Clone, Copy)]
struct Ptr<T>{
    index: usize,
    phantom: PhantomData<T>
}

impl <T> Ptr<T>{
    fn from_index(index: usize)->Self{
        Self{
            index: index,
            phantom: PhantomData::<T>::default()
        }
    }

    fn to_index(&self)-> usize{
        self.index
    }
}

struct Memory<T> {
    buffer: Vec<T>
}

impl<T> Memory<T>{
    pub fn new() -> Self{
        Self {
            buffer: Vec::<T>::new()
        }
    }

    pub fn alloc(&mut self, value: T)-> Ptr<T>{
        self.buffer.push(value);
        Ptr::<T>::from_index(self.buffer.len()-1)
    }

    pub fn deref(&self, index: Ptr<T>) -> &T{
        &self.buffer[index.to_index()]
    }

    pub fn deref_mut(&mut self, index: Ptr<T>) ->&mut T{
        &mut self.buffer[index.to_index()]
    }
}


pub struct Node<T>{
    value: T,
    next: Option<Ptr<T>>,
    prev: Option<Ptr<T>>
}

impl<T> Node<T>{
    pub fn new(value: T)-> Self{
        Self{
            value,
            next: None,
            prev: None
        }
    }
}


pub struct Deque<T>{
    begin: Option<usize>,
    end: Option<usize>,
    phantom: PhantomData<T>,
}

impl<T: Clone> Deque<T>{
    fn new() -> Self {
        Self {
            begin: None,
            end: None,
            phantom: Default::default(),
        }
    }

    fn push_front(&mut self, memory: &mut Memory<Node<T>>, value: T) {
        let new_node = memory.alloc(Node::new(value));
        if let Some(begin_node) = self.begin {
            memory.deref_mut(new_node).next = Some(begin_node);
            memory.deref_mut(begin_node).prev = Some(new_node);
            self.begin = Some(new_node);
        } else {
            assert!(self.end.is_none());
            self.begin = Some(new_node);
            self.end = Some(new_node);
        }
    }

    fn push_back(&mut self, memory: &mut Memory<Node<T>>, value: T) {
        let new_node = memory.alloc(Node::new(value));
        if let Some(end_node) = self.end {
            memory.deref_mut(new_node).prev = Some(end_node);
            memory.deref_mut(end_node).next = Some(new_node);
            self.end = Some(new_node);
        } else {
            assert!(self.begin.is_none());
            self.begin = Some(new_node);
            self.end = Some(new_node);
        }
    }

    fn pop_back(&mut self, memory: &mut Memory<Node<T>>) {
        if let Some(end_ref) = self.end {
            self.end = memory.deref(end_ref).prev;
            memory.dealloc(end_ref);

            if self.end.is_none() {
                self.begin = None;
            }
        }
    }

    fn pop_front(&mut self, memory: &mut Memory<Node<T>>) {
        if let Some(begin_ref) = self.begin {
            self.begin = memory.deref(begin_ref).next;
            memory.dealloc(begin_ref);

            if self.begin.is_none() {
                self.end = None;
            }
        }
    }
}