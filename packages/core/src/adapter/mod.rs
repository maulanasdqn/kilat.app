pub mod discord;
pub mod disk_mail;
pub mod disk_media;
mod fake_customer;
mod fake_late_bill;
pub mod fake_payment;
pub mod media_setup;
#[cfg(feature = "memory")]
pub mod memory;
pub mod phone;
pub mod s3_media;
pub mod smtp_mail;
pub mod stripe;
pub mod surreal;
pub mod web_picture;
pub mod wordpress;
