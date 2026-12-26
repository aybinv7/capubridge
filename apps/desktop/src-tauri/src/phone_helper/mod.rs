//! What this computer tells Capubridge's Android helper over ADB. While debugging is on, both get
//! to know each other, so that they still do once it is off. The helper's side is its `cable`
//! package, which only the ADB shell may call.

pub mod commands;
mod download;
mod meeting;

#[cfg(test)]
mod tests;
