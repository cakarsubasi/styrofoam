/// A Vector backed by a free list
pub struct FreeList<T> {
    elements: Vec<Option<T>>,
    free_list: Vec<usize>,
}

impl<T> FreeList<T> {
    pub fn new() -> Self {
        Self {
            elements: vec![],
            free_list: vec![],
        }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.elements.get(index).and_then(|opt| opt.as_ref())
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.elements.get_mut(index).and_then(|opt| opt.as_mut())
    }

    pub fn insert(&mut self, elem: T) -> usize {
        if let Some(index) = self.free_list.pop() {
            assert!(self.elements[index].is_none());
            self.elements[index] = Some(elem);
            index
        } else {
            let index = self.elements.len();
            self.elements.push(Some(elem));
            index
        }
    }

    pub fn remove(&mut self, index: usize) -> T {
        if let Some(elem) = self.elements.get_mut(index) {
            let element = elem.take();
            if let Some(element) = element {
                self.free_list.push(index);
                element
            } else {
                panic!("No element exists at index")
            }
        } else {
            panic!("Index is out of bounds")
        }
    }
}
