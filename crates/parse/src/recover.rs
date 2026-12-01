use crate::error::raw;

pub trait Recover {
    fn recover(&mut self, error: raw::Error) -> raw::Result<()>;
}

#[derive(Debug, Clone, Copy)]
pub struct Strict;

impl Recover for Strict {
    #[inline]
    fn recover(&mut self, error: raw::Error) -> raw::Result<()> {
        Err(error)
    }
}

impl<Sink: Recover> Recover for &mut Sink {
    #[inline]
    fn recover(&mut self, error: raw::Error) -> raw::Result<()> {
        (**self).recover(error)
    }
}

impl Recover for Vec<raw::Error> {
    #[inline]
    fn recover(&mut self, error: raw::Error) -> raw::Result<()> {
        self.push(error);
        Ok(())
    }
}
