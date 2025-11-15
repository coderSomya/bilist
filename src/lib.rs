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