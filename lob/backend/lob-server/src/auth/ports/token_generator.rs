// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Port for opaque Bearer token value generation.

/// Produces unpredictable token values; randomness stays outside the domain
/// so services remain deterministic in tests (stub generator).
pub trait TokenGenerator {
    fn generate(&self) -> String;
}
