use crate::TypeSize;

impl TypeSize for url_2::Url {
    fn extra_size(&self) -> usize {
        self.as_str().len()
    }
}
