//! Answers "what if a million players..." questions about Minecraft worlds.
//!
//! [`estimate`] gives closed-form answers at full world scale. [`sim`] runs every
//! player tick by tick on a smaller region, which checks the closed form.

pub mod estimate;
pub mod mining;
pub mod sim;
pub mod world;
