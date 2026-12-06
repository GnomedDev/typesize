use smol_str_0_3::SmolStr;

use crate::TypeSize;

impl TypeSize for SmolStr {
    fn extra_size(&self) -> usize {
        if self.is_heap_allocated() {
            size_of::<u8>() * self.as_str().len()
        } else {
            0
        }
    }
}
