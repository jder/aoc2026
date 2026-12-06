pub trait IterExtensions: Iterator {
    fn singleton(&mut self) -> Self::Item
    where
        Self::Item: std::fmt::Debug,
    {
        let next = self.next().expect("No item found in singleton iterator");
        let second = self.next();
        if let Some(second) = second {
            panic!(
                "Found more than one item in singleton iterator; got both {next:?} and {second:?}"
            )
        }
        next
    }
}

impl<T> IterExtensions for T where T: Iterator {}
