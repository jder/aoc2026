use anyhow::bail;

pub trait IterExtensions: Iterator {
    fn singleton(mut self) -> anyhow::Result<Self::Item>
    where
        Self::Item: std::fmt::Debug,
        Self: Sized,
    {
        let Some(next) = self.next() else {
            bail!("empty iterator")
        };
        if let Some(second) = self.next() {
            bail!(
                "extra items in singleton iterator: both {next:?} and {second:?} and possibly more"
            )
        }
        Ok(next)
    }
}

impl<T> IterExtensions for T where T: Iterator {}
