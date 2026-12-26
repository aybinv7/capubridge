//! Sends to phones on the same network, with USB and wireless debugging off. The phone's side is
//! Capubridge's Android helper, which only listens to computers its owner allowed.

mod clipboard;
pub mod commands;
mod link;
mod meter;
mod reach;
mod send;
mod trouble;

#[cfg(test)]
mod tests;
