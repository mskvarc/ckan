//! The key to the hooks of the crate's sealed traits.
//!
//! Even if nobody outside can name a trait, its methods can still be called through any public trait that has it as a
//! supertrait. So every such method takes a [`Seal`]: a type that's public in a private module and that only the crate
//! can build. Nobody else can call the method, and we stay free to change its signature.

/// Proof that a call comes from inside the crate, taken by every method of a sealed trait.
#[derive(Debug, Clone, Copy)]
pub struct Seal(());

impl Seal {
    /// The seal, which only the crate can build.
    pub(crate) const fn new() -> Seal {
        Seal(())
    }
}
