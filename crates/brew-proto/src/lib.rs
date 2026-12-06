//! Messages MQTT, topics, `PROTOCOL_VERSION` et golden files.
//!
//! `no_std` par défaut : partagé entre le serveur et les firmwares (ADR-0004).

#![cfg_attr(not(feature = "std"), no_std)]
