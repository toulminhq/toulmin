use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::types::Context;

/// `HashMap` 기반 기본 `Context` 구현.
#[derive(Default)]
pub struct MapContext {
    data: RefCell<HashMap<String, Rc<dyn Any>>>,
}

impl MapContext {
    /// 빈 컨텍스트를 만든다.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Context for MapContext {
    fn get(&self, key: &str) -> Option<Rc<dyn Any>> {
        self.data.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: Rc<dyn Any>) {
        self.data.borrow_mut().insert(key.to_string(), value);
    }
}
