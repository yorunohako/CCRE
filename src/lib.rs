pub mod analysis;
pub mod cache;
pub mod color;
pub mod decode;
mod dolby;
pub mod lut;
pub mod media;
pub mod model;
#[cfg(test)]
mod paper;
pub mod photo;
pub mod project;
mod response;
pub mod tones;

pub type Res<T> = Result<T, String>;
